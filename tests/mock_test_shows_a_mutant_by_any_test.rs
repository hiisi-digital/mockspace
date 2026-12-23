//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A mutant is shown by whichever test of its crate turns red: in a binary, an example or a file
//! at a path of its own, one with no harness, one that aborts and one that is to panic. Each
//! runner names the same place, a test that says nothing of the mutant is not taken for one that
//! shows it, and nothing a mutant broke is left where the caller builds or keeps a record.

#[path = "common/ambient.rs"]
mod ambient;
mod common;
#[path = "common/mutant_project.rs"]
mod mutant_project;

use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use mutant_project::{Member, Project, nextest_here, runners, text, verdict, write};

const REST: &str = r#"
[lib]
path = "code/lib.rs"
crate-type = ["cdylib", "rlib"]

[[test]]
name = "odd"
path = "checks/odd.rs"

[[test]]
name = "bare"
path = "checks/bare.rs"
harness = false

[[test]]
name = "mute"
path = "checks/mute.rs"
harness = false

[[bench]]
name = "quick"
test = true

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
            println!("whole (one): test");
        }
        return;
    }
    assert!(!cfg!(mutant = "bare"));
}
"#;

/// One that cannot be asked, and runs whatever it is called with.
const MUTE: &str = "fn main() { assert!(!cfg!(mutant = \"mute\")); }\n";

/// A test that lets through what a cargo it started printed, some of it no text, and then fails or
/// ends the binary.
const LOUD: &str = r#"
#[test]
fn outer() {
    use std::io::Write;
    if cfg!(any(mutant = "loud", mutant = "deep")) {
        std::io::stdout().write_all(b"\xff\xfe\n     Running tests/inner.rs (/x/inner-1a)\n\
            test inner ... FAILED\n\nfailures:\n    inner\n\n\
            test result: FAILED. 0 passed; 1 failed\n").unwrap();
        if cfg!(mutant = "deep") {
            std::process::abort();
        }
        panic!();
    }
}
"#;

fn project() -> Project {
    let p = Project::of(&[Member {
        name:  "probe",
        cfgs:  "'cfg(mutant, values(\"aborts\", \"bare\", \"deep\", \"library\", \"loud\", \"mute\", \"odd\", \
                \"panics\", \"quick\", \"sample\", \"the \\\"tool\\\"\", \"undone\", \"untold\"))'",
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
        ("checks/mute.rs", MUTE.to_string()),
        (
            "benches/quick.rs",
            asserts("quick").replace("fn main() {}", ""),
        ),
        ("examples/sample.rs", asserts("sample")),
        ("tests/loud.rs", LOUD.to_string()),
        (
            "tests/aborts.rs",
            "#[test]\nfn ends() { if cfg!(mutant = \"aborts\") { std::process::abort() } }\n"
                .to_string(),
        ),
        (
            "tests/untold.rs",
            "#[cfg(mutant = \"untold\")]\n#[test]\nfn only() { panic!() }\n\
             #[cfg(mutant = \"undone\")]\n#[test]\nfn ends() { std::process::abort() }\n\
             #[test]\nfn is_there() {}\n"
                .to_string(),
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
        // what the other runner found is not where this one looks first
        let _ = fs::remove_file(
            p.root
                .join("mock/target/mockspace-test-state/mutants-shown.json"),
        );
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
            ("deep", "outer in tests/loud"),
            ("aborts", "ends in tests/aborts"),
            ("quick", "holds in the bench quick"),
            ("mute", "tests/mute"),
            // only nextest asks what it has
            (
                "bare",
                if plain { "tests/bare" } else { "whole (one) in tests/bare" },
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
        for (value, test) in [("untold", "only"), ("undone", "ends")] {
            let mutant = format!("mutant=\"{value}\"");
            let says = format!(
                "NOT JUDGED  probe  {mutant}  {test} in tests/untold does not run with no mutant set"
            );
            assert!(verdict(&t, &mutant).starts_with(&says), "{runner:?}:\n{t}");
        }
        assert!(t.contains("11 shown, 0 not shown, 2 not judged"), "{t}");
        assert_eq!(o.status.code(), Some(1), "{t}");
        // Asked first the next time, each is found again and its binary alone is built.
        let t = text(&p.test(runner));
        assert!(t.contains("11 shown, 0 not shown, 2 not judged"), "{t}");
        for (value, name) in [
            ("odd", "odd"),
            ("sample", "sample"),
            ("quick", "quick"),
            ("mute", "mute"),
            ("the%20%22tool%22", "tool"),
        ] {
            let tests = first_built(&p, &format!("mutant-{value}"));
            assert_eq!(tests.len(), 1, "{value}: {tests:?}");
            assert!(
                tests[0].contains(&format!("\"name\":\"{name}\"")),
                "{tests:?}"
            );
        }
    }
}

/// The records of the test binaries the first trial of a mutant built.
fn first_built(p: &Project, mutant: &str) -> Vec<String> {
    let dir = p
        .root
        .join("mock/target/mockspace-test-state/mutants/probe")
        .join(mutant);
    let first = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|f| f.extension().is_some_and(|x| x == "json"))
        .min()
        .unwrap();
    fs::read_to_string(first)
        .unwrap()
        .lines()
        .filter(|l| l.contains("\"test\":true},\"features\""))
        .map(str::to_string)
        .collect()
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
        // Nor is what a trial builds kept where a configuration on the line has it built between.
        let between = p.root.join("between");
        let config = format!("build.build-dir={:?}", between.to_str().unwrap());
        let o = p.test(&[runner, &["--config", &config]].concat());
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let tests = fs::read_dir(between.join("debug/deps"))
            .unwrap()
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("it-") && !name.contains('.')
            })
            .count();
        assert_eq!(tests, 1, "{runner:?}: the members' own");
    }
}

/// A test that fails for the way it is run, or now and then, hides none that sees the mutant.
#[test]
fn a_test_that_says_nothing_hides_none_after_it() {
    let p = small();
    let tests = p.root.join("mock/crates/probe/tests");
    write(
        &tests.join("always.rs"),
        "#[test]\nfn is_run_as_ever() { assert!(std::env::var_os(\"CARGO_BUILD_BUILD_DIR\").is_none()); }\n",
    );
    for runner in runners() {
        let o = p.test(runner);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(0), "{runner:?}:\n{t}");
        assert_eq!(
            verdict(&t, "mutant_x"),
            "shown  probe  mutant_x  by holds in tests/it"
        );
    }
}

/// A crate with a program, whose test starts it by a cargo of its own, `told` something first.
fn that_runs_itself(told: &str) -> Project {
    let p = small();
    write(
        &p.root.join("mock/crates/probe/src/main.rs"),
        "fn main() { print!(\"{}\", probe::f()) }\n",
    );
    write(
        &p.root.join("mock/crates/probe/tests/it.rs"),
        &format!(
            "#[test]\nfn holds() {{\n    let out = std::process::Command::new(env!(\"CARGO\"))\n        \
             .args([\"run\", \"-q\", \"-p\", \"probe\"]){told}.output().unwrap();\n    \
             assert_eq!(out.stdout, b\"true\", \"{{out:?}}\");\n}}\n"
        ),
    );
    p
}

/// A configuration may force where every process cargo starts has cargo build, in a file or on the
/// line. What is built there is the crate as it is written.
#[test]
fn a_mutant_is_left_nowhere_a_configuration_has_a_test_build() {
    for on_the_line in [false, true] {
        let p = that_runs_itself("");
        let mine = p.root.join("mine");
        let forced = format!(
            "[env]\nCARGO_TARGET_DIR = {{ value = {:?}, force = true }}\n",
            mine.to_str().unwrap()
        );
        // A name that only the line gives, or the one every cargo of the directory reads.
        let named = p.root.join("forced.toml");
        let (at, line) = if on_the_line {
            (named.clone(), vec!["--config", named.to_str().unwrap()])
        } else {
            (p.root.join("mock/.cargo/config.toml"), vec![])
        };
        write(&at, &forced);
        for runner in runners() {
            let o = p.test(&[runner, &line].concat());
            let t = text(&o);
            assert_eq!(o.status.code(), Some(0), "{runner:?} {line:?}:\n{t}");
            assert_eq!(
                verdict(&t, "mutant_x"),
                "shown  probe  mutant_x  by holds in tests/it"
            );
            let built = Command::new(mine.join("debug/probe")).output().unwrap();
            assert_eq!(
                String::from_utf8_lossy(&built.stdout),
                "true",
                "{runner:?} {line:?}"
            );
        }
    }
}

/// A cargo a test starts without the place it is told builds where the caller does, and the
/// repository's nextest may keep a report of its own.
#[test]
fn a_mutant_is_left_in_nothing_of_the_callers() {
    let p = that_runs_itself(".env_remove(\"CARGO_TARGET_DIR\")");
    write(
        &p.root.join("mock/.config/nextest.toml"),
        "[profile.default.junit]\npath = \"kept.xml\"\n",
    );
    for runner in runners() {
        let o = p.test(runner);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(0), "{runner:?}:\n{t}");
        assert_eq!(
            verdict(&t, "mutant_x"),
            "shown  probe  mutant_x  by holds in tests/it"
        );
        let built = Command::new(p.root.join("mock/target/debug/probe"))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&built.stdout), "true", "{runner:?}");
    }
    let kept = p.root.join("mock/target/nextest/default/kept.xml");
    assert_eq!(kept.is_file(), nextest_here());
    if kept.is_file() {
        assert!(!fs::read_to_string(kept).unwrap().contains("<failure"));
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
    let mut run = p
        .asked(&["--mutants"])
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
            // It has begun nothing, and goes on once the first is done.
            std::thread::sleep(std::time::Duration::from_millis(500));
            assert!(!state.join("mutants").exists(), "it went on");
            drop(held.take());
        }
    }
    assert!(run.wait().unwrap().success());
    assert!(waited, "it did not wait");
}
