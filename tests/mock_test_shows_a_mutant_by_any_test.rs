//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A mutant is shown by whichever test of its crate turns red: in a binary, an example or a file
//! at a path of its own, one with no harness, one that aborts and one that is to panic. Each
//! runner names the same place, and a test that says nothing of the mutant is not taken for one
//! that shows it.

#[path = "common/ambient.rs"]
mod ambient;
mod common;
#[path = "common/mutant_project.rs"]
mod mutant_project;

use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use mutant_project::{Member, Project, runners, text, verdict, write};

const REST: &str = r#"
[lib]
path = "code/lib.rs"

[[test]]
name = "odd"
path = "checks/odd.rs"

[[test]]
name = "bare"
path = "checks/bare.rs"
harness = false

[[example]]
name = "sample"
test = true
"#;

/// A test program of its own making, which a runner can ask what tests it has.
const BARE: &str = r#"
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        if !args.iter().any(|a| a == "--ignored") {
            println!("whole: test");
        }
        return;
    }
    assert!(!cfg!(mutant = "bare"));
}
"#;

/// A test that lets through what a cargo it started printed, and then fails.
const LOUD: &str = r#"
#[test]
fn outer() {
    use std::io::Write;
    if cfg!(mutant = "loud") {
        std::io::stdout().write_all(b"     Running tests/inner.rs (/x/inner-1a)\n\
            test inner ... FAILED\n\nfailures:\n    inner\n\n\
            test result: FAILED. 0 passed; 1 failed\n").unwrap();
        panic!();
    }
}
"#;

fn project() -> Project {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant, values(\"aborts\", \"bare\", \"library\", \"loud\", \"odd\", \"panics\", \
                \"sample\", \"the \\\"tool\\\"\", \"untold\"))'",
        rest:  REST,
        lib:   "",
        tests: "#[test]\n#[should_panic]\nfn refuses() { assert!(cfg!(mutant = \"panics\")); }\n",
    }]);
    let dir = p.root.join("mock/crates/probe");
    let asserts = |name: &str| {
        format!("#[test]\nfn holds() {{ assert!(!cfg!(mutant = {name:?})); }}\nfn main() {{}}\n")
    };
    for (file, holds) in [
        (
            "code/lib.rs",
            asserts("library").replace("fn main() {}", ""),
        ),
        ("src/bin/tool.rs", asserts("the \"tool\"")),
        ("checks/odd.rs", asserts("odd").replace("fn main() {}", "")),
        ("checks/bare.rs", BARE.to_string()),
        ("examples/sample.rs", asserts("sample")),
        ("tests/loud.rs", LOUD.to_string()),
        (
            "tests/aborts.rs",
            "#[test]\nfn ends() { if cfg!(mutant = \"aborts\") { std::process::abort() } }\n"
                .to_string(),
        ),
        (
            "tests/untold.rs",
            "#[cfg(mutant = \"untold\")]\n#[test]\nfn only() { panic!() }\n".to_string(),
        ),
    ] {
        write(&dir.join(file), &holds);
    }
    // `write` gave it a library where one is by default, which this has at a path of its own.
    fs::remove_file(dir.join("src/lib.rs")).unwrap();
    p
}

#[test]
fn a_mutant_is_shown_by_a_test_wherever_it_is() {
    let p = project();
    for runner in runners() {
        let plain = runner.contains(&"--plain");
        let o = p.test(runner);
        let t = text(&o);
        for (value, by) in [
            ("library", "holds in the library"),
            ("the \\\"tool\\\"", "holds in the binary tool"),
            ("odd", "holds in tests/odd"),
            ("sample", "holds in the example sample"),
            ("panics", "refuses in tests/it"),
            ("loud", "outer in tests/loud"),
            // `cargo test` hears nothing of which test it was
            (
                "bare",
                if plain { "tests/bare" } else { "whole in tests/bare" },
            ),
            (
                "aborts",
                if plain { "tests/aborts" } else { "ends in tests/aborts" },
            ),
        ] {
            let mutant = format!("mutant=\"{value}\"");
            assert_eq!(
                verdict(&t, &mutant),
                format!("shown  probe  {mutant}  by {by}"),
                "{runner:?}:\n{t}"
            );
        }
        // A test there is only with the mutant set has no run without it, and shows nothing.
        let untold = verdict(&t, "mutant=\"untold\"");
        assert!(
            untold.starts_with(
                "NOT JUDGED  probe  mutant=\"untold\"  only in tests/untold does not run by its \
                 name with no mutant set"
            ),
            "{untold}"
        );
        assert!(t.contains("8 shown, 0 not shown, 1 not judged"), "{t}");
        assert_eq!(o.status.code(), Some(1), "{t}");
        // and asked first the next time, each of them is found again by its place alone
        assert!(text(&p.test(runner)).contains("8 shown, 0 not shown, 1 not judged"));
    }
}

fn small() -> Project {
    Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant_x)'",
        rest:  "",
        lib:   "pub fn f() -> bool { !cfg!(mutant_x) }",
        tests: "#[test]\nfn holds() { assert!(probe::f()); }\n",
    }])
}

/// The words of a line that say where builds go and what is printed are for the run of the
/// members. Under a mutant they would leave a broken binary where the caller builds, and a log
/// that cannot be read.
#[test]
fn a_mutant_is_built_apart_and_told_whatever_the_line_says() {
    let p = small();
    write(
        &p.root.join("mock/crates/probe/src/main.rs"),
        "fn main() { print!(\"{}\", probe::f()) }\n",
    );
    let mine = p.root.join("mine");
    for runner in runners() {
        for words in
            [&["--target-dir", mine.to_str().unwrap()][..], &["-q"], &["--color=always"], &[
                "--no-fail-fast",
                "-v",
            ]]
        {
            // nextest reads no `-q`
            if words == ["-q"] && !runner.contains(&"--plain") {
                continue;
            }
            let line = [runner, words].concat();
            let o = p.test(&line);
            let t = text(&o);
            assert_eq!(o.status.code(), Some(0), "{line:?}:\n{t}");
            assert_eq!(
                verdict(&t, "mutant_x"),
                "shown  probe  mutant_x  by holds in tests/it"
            );
        }
        // The binary the caller builds is the crate as it is written.
        p.test(&[runner, &["--target-dir", mine.to_str().unwrap()]].concat());
        let built = Command::new(mine.join("debug/probe")).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&built.stdout), "true", "{runner:?}");
    }
}

/// Two runs of one tree build in one place, so the second waits for the first.
#[test]
fn a_run_of_mutants_waits_for_another_of_the_same_tree() {
    let p = small();
    let state = p.root.join("mock/target/mockspace-test-state");
    let held = {
        fs::create_dir_all(&state).unwrap();
        let file = fs::File::create(state.join("mutants.lock")).unwrap();
        file.lock().unwrap();
        file
    };
    let mut run = common::mockspace()
        .args(["--dir", "mock", "test", "--mutants"])
        .current_dir(&p.root)
        .env("CARGO_BUILD_JOBS", "2")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut held = Some(held);
    let mut waited = false;
    for line in BufReader::new(run.stderr.take().unwrap()).lines() {
        if line
            .unwrap()
            .contains("waiting for another run of mutants of this tree")
        {
            waited = true;
            // It goes on once the first is done.
            drop(held.take());
        }
    }
    assert!(run.wait().unwrap().success());
    assert!(waited, "it did not wait");
}
