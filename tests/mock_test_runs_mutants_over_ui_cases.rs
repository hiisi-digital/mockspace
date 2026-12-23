//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The ui cases of a member are built with the mutant's cfg, a proc macro's among them, and with
//! that of no other crate, wherever cargo keeps what it builds.

#[path = "common/ambient.rs"]
mod ambient;
mod common;
#[path = "common/mutant_project.rs"]
mod mutant_project;

use std::fs;
use std::path::{Path, PathBuf};

use mutant_project::{
    Member,
    Project,
    nextest_here,
    placed_nowhere,
    runners,
    text,
    verdict,
    write,
};

const LIB: &str = r#"
#[cfg_attr(
    probe_mutant = "worded",
    diagnostic::on_unimplemented(message = "in other words")
)]
pub trait Small {}
impl Small for u8 {}

#[cfg(not(probe_mutant = "bound"))]
pub fn takes<T: Small>(_: T) {}
#[cfg(probe_mutant = "bound")]
pub fn takes<T>(_: T) {}

pub fn sum(a: u32, b: u32) -> u32 {
    if cfg!(probe_mutant = "sum") { a } else { a + b }
}

pub fn zero() -> u32 {
    if cfg!(probe_mutant = "silent") { 1 } else { 0 }
}
"#;

const SUM: &str = "#[test]\nfn a_sum_adds() { assert_eq!(probe::sum(1, 2), 3); }\n";

/// The version of a package in this repository's own lockfile, which its build has fetched.
fn locked(package: &str) -> String {
    let lock =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock")).unwrap();
    let at = lock.find(&format!("name = \"{package}\"\n")).unwrap();
    lock[at ..]
        .lines()
        .nth(1)
        .and_then(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.strip_suffix('"'))
        .unwrap()
        .to_string()
}

/// Writes the expected text of a crate's ui cases, by the one run that is asked to.
fn expect_ui(p: &Project, package: &str) {
    let mut cargo = std::process::Command::new("cargo");
    cargo
        .args(["test", "-p", package, "--test", "ui"])
        .current_dir(p.root.join("mock"))
        .env("TRYBUILD", "overwrite");
    placed_nowhere(&mut cargo);
    let written = cargo.output().unwrap();
    let cases = p.root.join("mock/crates").join(package).join("tests/ui");
    let texts = fs::read_dir(&cases)
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "stderr"))
        .count();
    assert_eq!(texts, 1, "{}", text(&written));
}

const UI: &str = "#[test]\nfn a_case_is_refused() {\n    \
                  trybuild::TestCases::new().compile_fail(\"tests/ui/*.rs\");\n}\n";

fn with_trybuild() -> String {
    format!(
        "\n[dev-dependencies]\ntrybuild = \"={}\"\n",
        locked("trybuild")
    )
}

/// What the first trial of a mutant built, from the records of its build.
fn first_trial(p: &Project, mutant: &str) -> String {
    let dir = p
        .root
        .join("mock/target/mockspace-test-state/mutants/probe")
        .join(mutant);
    let mut logs: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|f| f.extension().is_some_and(|x| x == "json"))
        .collect();
    logs.sort();
    fs::read_to_string(&logs[0]).unwrap()
}

/// One mutant an ordinary test shows, two only a ui case shows, by what it lets by and by its
/// words, and one no test shows.
#[test]
fn a_mutant_is_shown_by_a_test_or_a_ui_case_and_one_that_is_not_fails_the_run() {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(probe_mutant, values(\"sum\", \"bound\", \"worded\", \"silent\"))', 'cfg(loom)'",
        rest:  &with_trybuild(),
        lib:   LIB,
        tests: SUM,
    }]);
    let dir = p.root.join("mock/crates/probe");
    write(&dir.join("tests/ui.rs"), UI);
    write(
        &dir.join("tests/ui/large.rs"),
        "fn main() {\n    probe::takes(1u64);\n}\n",
    );
    expect_ui(&p, "probe");
    let expected = dir.join("tests/ui/large.stderr");
    let before = fs::read(&expected).unwrap();

    for runner in runners() {
        let _ = fs::remove_file(
            p.root
                .join("mock/target/mockspace-test-state/mutants-shown.json"),
        );
        // the second time under one of them is enough
        for asked_first in if runner.len() == 1 || !nextest_here() {
            vec![false, true]
        } else {
            vec![false]
        } {
            let o = p.test_with(runner, &[("TRYBUILD", "overwrite")]);
            let t = text(&o);
            assert_eq!(o.status.code(), Some(1), "{runner:?}:\n{t}");
            assert_eq!(
                verdict(&t, "probe_mutant=\"sum\""),
                "shown  probe  probe_mutant=\"sum\"  by a_sum_adds in tests/it",
                "{runner:?}"
            );
            assert_eq!(
                verdict(&t, "probe_mutant=\"bound\""),
                "shown  probe  probe_mutant=\"bound\"  by a_case_is_refused in tests/ui",
                "{runner:?}"
            );
            // with `overwrite` left to it this one would rewrite the text and pass
            assert_eq!(
                verdict(&t, "probe_mutant=\"worded\""),
                "shown  probe  probe_mutant=\"worded\"  by a_case_is_refused in tests/ui",
                "{runner:?}"
            );
            let silent = verdict(&t, "probe_mutant=\"silent\"");
            assert!(silent.starts_with("NOT SHOWN"), "{runner:?}: {silent}");
            assert!(
                t.contains("3 shown, 1 not shown, 0 not judged"),
                "{runner:?}:\n{t}"
            );
            assert!(!t.contains("loom"), "a cfg that is no mutant is run:\n{t}");
            // The log a verdict points at says what happened, and the builds are gone.
            let log = silent.rsplit('(').next().unwrap().trim_end_matches(')');
            let log = fs::read_to_string(log).unwrap();
            assert!(log.contains("a_sum_adds"), "{log}");
            assert!(!p.root.join("mock/target/mockspace-mutants").exists());
            // The next time the test that showed one is asked first, and its binary alone is built.
            let first = first_trial(&p, "probe_mutant-sum");
            assert!(first.contains("tests/it.rs"), "{first}");
            assert_eq!(first.contains("tests/ui.rs"), !asked_first, "{first}");
        }
    }
    assert_eq!(fs::read(&expected).unwrap(), before, "no run rewrote it");
    assert!(!dir.join("wip").exists());
}

/// What a cargo the tests start built under one mutant is not taken for fresh under the next,
/// wherever a configuration has cargo keep it; a proc macro's cases are built with the cfg; and
/// a mutant two members name is judged in each by what it does there.
#[test]
fn a_ui_case_sees_the_cfg_of_its_own_crate_and_of_no_other() {
    let macro_lib = r#"
use proc_macro::TokenStream;

#[proc_macro]
pub fn refuse(_: TokenStream) -> TokenStream {
    if cfg!(mutant_open) { "()" } else { "compile_error!(\"refused\")" }.parse().unwrap()
}
"#;
    let rest = with_trybuild();
    let p = Project::of(&[
        Member {
            name:  "makes",
            cfgs:  "'cfg(mutant_open)'",
            rest:  &format!("\n[lib]\nproc-macro = true\n{rest}"),
            lib:   macro_lib,
            tests: "",
        },
        Member {
            name:  "under",
            cfgs:  "'cfg(shared_mutant)'",
            rest:  "",
            lib:   "pub trait Small {}\nimpl Small for u8 {}\n\
                    #[cfg(not(shared_mutant))]\npub fn takes<T: Small>(_: T) {}\n\
                    #[cfg(shared_mutant)]\npub fn takes<T>(_: T) {}\n",
            tests: "",
        },
        Member {
            name:  "over",
            cfgs:  "'cfg(shared_mutant)'",
            rest:  &format!("\n[dependencies]\nunder = {{ path = \"../under\" }}\n{rest}"),
            lib:   "pub use under::takes;\npub fn f() -> bool { cfg!(shared_mutant) }\n",
            tests: "",
        },
    ]);
    for (name, case) in [("makes", "makes::refuse!();"), ("over", "over::takes(1u64);")] {
        let dir = p.root.join("mock/crates").join(name);
        write(&dir.join("tests/ui.rs"), UI);
        write(
            &dir.join("tests/ui/case.rs"),
            &format!("fn main() {{\n    {case}\n}}\n"),
        );
        expect_ui(&p, name);
    }
    // one runner as cargo keeps things by itself, and one with a place of the configuration's
    for (kept_apart, runner) in [false, true].into_iter().zip(runners().into_iter().cycle()) {
        if kept_apart {
            write(
                &p.root.join("mock/.cargo/config.toml"),
                "[build]\nbuild-dir = \"kept\"\n",
            );
        }
        let t = text(&p.test(runner));
        assert!(
            t.contains("shown  makes  mutant_open  by a_case_is_refused in tests/ui"),
            "{runner:?}:\n{t}"
        );
        // what it breaks in the crate below is not this one's to show
        assert!(
            t.contains("NOT SHOWN  over  shared_mutant  "),
            "{runner:?}:\n{t}"
        );
        // and no test of the crate below sees it
        assert!(
            t.contains("NOT SHOWN  under  shared_mutant  "),
            "{runner:?}:\n{t}"
        );
    }
}
