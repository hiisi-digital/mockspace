//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock test` runs a member's tests once more under each mutant it declares, the ui cases with
//! it, and fails naming the ones no test turned red for.
//!
//! Every run is the real engine over a small workspace. The members run under nextest where it is
//! installed and under `cargo test` with `--plain`, and both are asked for the same verdicts.

#[path = "common/ambient.rs"]
mod ambient;
mod common;

#[path = "common/mutant_project.rs"]
mod mutant_project;

use std::fs;

use mutant_project::{Member, Project, nextest_here, runners, text, verdict, write};

/// A member with one mutant in `lib` and `tests` as given, run under each runner.
fn one(lib: &str, tests: &str) -> Vec<(i32, String)> {
    let p = Project::of(&[Member {
        name: "probe",
        cfgs: "'cfg(mutant_x)'",
        rest: "",
        lib,
        tests,
    }]);
    runners()
        .into_iter()
        .map(|r| {
            let _ = fs::remove_file(p.root.join("mock/crates/probe/once"));
            let o = p.test(r);
            (o.status.code().unwrap(), text(&o))
        })
        .collect()
}

#[test]
fn a_run_whose_every_mutant_is_shown_ends_green() {
    let lib = "pub fn f() -> bool { !cfg!(mutant_x) }\n\
               #[cfg(test)]\nmod tests {\n    #[test]\n    fn holds() { assert!(super::f()); }\n}\n";
    for (code, t) in one(lib, "") {
        assert_eq!(code, 0, "{t}");
        assert_eq!(
            verdict(&t, "mutant_x"),
            "shown  probe  mutant_x  by tests::holds in the library"
        );
        assert!(t.contains("1 shown, 0 not shown, 0 not judged"), "{t}");
    }
}

/// Only a test that turns red shows a mutant, and each of the rest fails the run by its name.
#[test]
fn what_is_no_red_test_shows_no_mutant() {
    let sees = "pub fn f() -> bool { !cfg!(mutant_x) }";
    for (what, lib, tests, says) in [
        (
            "a test that does not build",
            "#[cfg(not(mutant_x))]\npub struct Held;",
            "#[test]\nfn holds() { let _ = probe::Held; }\n",
            "DOES NOT BUILD  probe  mutant_x  ",
        ),
        (
            "a crate that does not build",
            "pub fn f() {}\n#[cfg(mutant_x)]\ncompile_error!(\"rotten\");",
            "#[test]\nfn holds() { probe::f(); }\n",
            "DOES NOT BUILD  probe  mutant_x  ",
        ),
        (
            "a test that passes the second time",
            sees,
            "#[test]\nfn holds() {\n    let once = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/once\");\n    \
             if !probe::f() && !std::path::Path::new(once).exists() {\n        \
             std::fs::write(once, \"\").unwrap();\n        panic!(\"once\");\n    }\n}\n",
            "UNSTEADY  probe  mutant_x  holds in tests/it failed and then passed",
        ),
        (
            "a test that is red for the way it is run",
            sees,
            "#[test]\nfn holds() { assert!(std::env::var_os(\"CARGO_BUILD_BUILD_DIR\").is_none()); }\n",
            "NOT JUDGED  probe  mutant_x  holds in tests/it fails with no mutant set",
        ),
        (
            "no test",
            sees,
            "",
            "NOT SHOWN  probe  mutant_x  every test passes",
        ),
    ] {
        for (code, t) in one(lib, tests) {
            assert_eq!(code, 1, "{what}:\n{t}");
            assert!(t.contains(says), "{what} says `{says}`:\n{t}");
            assert!(!t.contains("shown  probe"), "{what}:\n{t}");
        }
    }
}

/// A run that leaves the mutants out says where it cannot tell whether there are any.
#[test]
fn a_declaration_that_cannot_be_read_is_said_by_every_run() {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "",
        rest:  "",
        lib:   "",
        tests: "#[test]\nfn holds() {}\n",
    }]);
    // the compiler reads this one, and this engine does not
    let manifest = p.root.join("mock/crates/probe/Cargo.toml");
    let text_of = fs::read_to_string(&manifest).unwrap();
    write(
        &manifest,
        &text_of.replace(
            "check-cfg = []",
            "check-cfg = ['cfg(mutant, values(\"\\x41\"))']",
        ),
    );
    for (args, code, says) in [
        (&[][..], 0, "mutants : not known ("),
        (&["--mutants"], 4, "so the mutants are not known"),
    ] {
        let o = p.test(args);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(code), "{args:?}:\n{t}");
        assert!(t.contains(says), "{args:?} says `{says}`:\n{t}");
    }
}

/// A mutant that never ends is shown by the test that ran past its time, which is not made to
/// do so again. `cargo test` has no such limit.
#[test]
fn a_test_that_hangs_under_a_mutant_shows_it() {
    if !nextest_here() {
        eprintln!("cargo-nextest is not installed, so nothing was tried");
        return;
    }
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant_x)'",
        rest:  "",
        lib:   "pub fn f() { while cfg!(mutant_x) { std::thread::yield_now() } }",
        tests: "#[test]\nfn ends() { probe::f(); }\n",
    }]);
    write(
        &p.root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n\n[test]\ntimeout_secs = 3\n",
    );
    let o = p.test(&["--mutants"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(
        t.contains("shown  probe  mutant_x  by ends in tests/it"),
        "{t}"
    );
    let logs = fs::read_dir(
        p.root
            .join("mock/target/mockspace-test-state/mutants/probe/mutant_x"),
    )
    .unwrap()
    .flatten()
    .filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
    .count();
    assert_eq!(logs, 1, "it was run once under the mutant");
}

#[test]
fn a_mutant_behind_a_feature_runs_under_the_sets_the_configuration_names() {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant_x)'",
        rest:  "\n[features]\nmore = []\neven = []\n",
        lib:   "#[cfg(feature = \"more\")]\npub fn f() -> bool { !cfg!(mutant_x) }",
        tests: "#[cfg(feature = \"more\")]\n#[test]\nfn holds() { assert!(probe::f()); }\n",
    }]);
    let with = |sets: &str| {
        write(
            &p.root.join("mockspace.toml"),
            &format!("[project]\nname = \"fixture\"\n{sets}"),
        );
    };
    for runner in runners() {
        with("");
        let o = p.test(runner);
        assert_eq!(o.status.code(), Some(1), "{}", text(&o));
        assert!(
            text(&o).contains("NOT SHOWN  probe  mutant_x"),
            "{}",
            text(&o)
        );
        with("\n[test.mutant_features]\nprobe = [\"even\", \"more,even\"]\nnobody = [\"x\"]\n");
        // and again, where the test that showed it is asked with the features it needs
        for _ in 0 .. 2 {
            let o = p.test(runner);
            let t = text(&o);
            assert_eq!(o.status.code(), Some(0), "{runner:?}:\n{t}");
            assert!(
                t.contains("shown  probe  mutant_x  by holds in tests/it, with more,even"),
                "{t}"
            );
            assert!(t.contains("`nobody`, which is not a member"), "{t}");
        }
        fs::remove_file(
            p.root
                .join("mock/target/mockspace-test-state/mutants-shown.json"),
        )
        .unwrap();
    }
}

/// The record says where to look first. A test that no longer shows the mutant is not believed,
/// and one that shows it now is found.
#[test]
fn the_test_that_showed_one_last_is_never_taken_for_the_verdict() {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant_x)'",
        rest:  "",
        lib:   "pub fn f() -> bool { !cfg!(mutant_x) }",
        tests: "#[test]\nfn holds() { assert!(probe::f()); }\n",
    }]);
    let tests = p.root.join("mock/crates/probe/tests");
    let record = p
        .root
        .join("mock/target/mockspace-test-state/mutants-shown.json");
    // a read-only run reads the record and leaves none
    let t = text(&p.test(&["--mutants", "--read-only"]));
    assert!(t.contains("by holds in tests/it"), "{t}");
    assert!(!record.exists());
    p.test(&["--mutants"]);
    assert!(fs::read_to_string(&record).unwrap().contains("holds"));
    // it says nothing any more
    write(
        &tests.join("it.rs"),
        "#[test]\nfn holds() { probe::f(); }\n",
    );
    let o = p.test(&["--mutants"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(
        text(&o).contains("NOT SHOWN  probe  mutant_x"),
        "{}",
        text(&o)
    );
    // its file is gone and another shows it
    fs::remove_file(tests.join("it.rs")).unwrap();
    write(
        &tests.join("other.rs"),
        "#[test]\nfn holds() { assert!(probe::f()); }\n",
    );
    let o = p.test(&["--mutants"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("by holds in tests/other"), "{}", text(&o));
}

#[test]
fn a_mutant_of_the_workspace_that_no_member_names_fails_the_run() {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "",
        rest:  "",
        lib:   "pub fn f() -> bool { !cfg!(mutant_x) }",
        tests: "#[test]\nfn holds() { assert!(probe::f()); }\n",
    }]);
    write(
        &p.root.join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/probe\"]\n\n[workspace.lints.rust]\n\
         unexpected_cfgs = { level = \"warn\", check-cfg = ['cfg(mutant_x)', 'cfg(mutant_lost)'] }\n",
    );
    write(
        &p.root.join("mock/crates/probe/Cargo.toml"),
        "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[lints]\nworkspace = true\n",
    );
    // a run without the mutants counts it, and one of a member alone is not failed by it
    let t = text(&p.test(&[]));
    assert!(
        t.contains("mutants : 2 not run (--full or --mutants runs them)"),
        "{t}"
    );
    let o = p.test(&["--mutants"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("NAMED BY NO CRATE  mutant_lost"), "{t}");
    assert!(t.contains("shown  probe  mutant_x  by holds"), "{t}");
}

#[test]
fn the_mutants_run_with_the_whole_run_and_a_run_without_them_says_so() {
    let p = Project::of(&[
        Member {
            name:  "probe",
            cfgs:  "'cfg(mutant_x)'",
            rest:  "",
            lib:   "pub fn f() {}",
            tests: "#[test]\nfn holds() { probe::f(); }\n",
        },
        Member {
            name:  "other",
            cfgs:  "'cfg(loom)'",
            rest:  "",
            lib:   "pub fn f() {}",
            tests: "#[test]\nfn holds() { other::f(); }\n",
        },
    ]);
    const LEFT: &str = "mutants : 1 not run (--full or --mutants runs them)";
    const PART: &str = "mutants : 1 not run (the run is narrowed to some of the tests)";
    const TARGETS: &str = "mutants : 1 not run (the run names which targets are built)";
    const RUN: &str = "NOT SHOWN  probe  mutant_x";
    for (args, code, says) in [
        // left out, and said
        (&[][..], 0, LEFT),
        (&["--full", "--cheap"], 0, LEFT),
        (&["--debug", "-p", "probe"], 0, LEFT),
        (&["--full", "holds"], 0, PART),
        (&["--full", "--lib"], 0, TARGETS),
        // run
        (&["--full"], 1, RUN),
        (&["--full", "-p", "probe"], 1, RUN),
        (&["--mutants"], 1, RUN),
        // none to run
        (
            &["--mutants", "-p", "other"],
            0,
            "mutants : no crate asked about declares one",
        ),
        // refused, since a part of the tests can say of no mutant that no test shows it
        (&["--mutants", "holds"], 4, "so nothing was run"),
        (&["--mutants", "--lib"], 4, "so nothing was run"),
        (&["--mutants", "--no-run"], 4, "so nothing was run"),
    ] {
        let o = p.test(args);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(code), "{args:?}:\n{t}");
        assert!(t.contains(says), "{args:?} says `{says}`:\n{t}");
        assert_eq!(t.contains(RUN), says == RUN, "{args:?}:\n{t}");
    }
    // A member that declares none is not spoken of.
    let t = text(&p.test(&["-p", "other"]));
    assert!(!t.contains("mutant"), "{t}");
    // Where the members failed, the mutants are left out and the run says so.
    write(
        &p.root.join("mock/crates/probe/tests/it.rs"),
        "#[test]\nfn holds() { panic!(\"on purpose\"); }\n",
    );
    let o = p.test(&["--mutants"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(
        t.contains("mutants : 1 not run (the members failed)"),
        "{t}"
    );
}
