//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! One run of a member's tests, or of one of them, with a mutant set or with none.
use super::*;

fn records() -> String {
    let one = |kind: &str, name: &str, test: bool, file: &str| {
        serde_json::json!({
            "reason": "compiler-artifact",
            "target": { "kind": [kind], "name": name },
            "profile": { "test": test },
            "executable": file,
        })
        .to_string()
    };
    [
        one("lib", "probe", true, "/t/debug/deps/probe-1a"),
        one("proc-macro", "makes", true, "/t/debug/deps/makes-1b"),
        one("bin", "tool", true, "/t/debug/deps/tool-1c"),
        one("test", "odd", true, "/t/debug/deps/odd-1d"),
        one("example", "shown", true, "/t/debug/examples/shown-1e"),
        // built and not a test, and what is no artifact
        one("bin", "tool", false, "/t/debug/tool"),
        "{\"reason\":\"build-finished\",\"success\":true}".to_string(),
        "no json".to_string(),
    ]
    .join("\n")
}

fn witness(target: Target, test: Option<&str>) -> Witness {
    Witness {
        target,
        test: test.map(str::to_string),
    }
}

#[test]
fn each_test_executable_has_the_target_it_is_built_from() {
    let built = built(&records());
    let targets: Vec<Target> = built.iter().map(|(_, t)| t.clone()).collect();
    assert_eq!(targets, [
        Target::Lib,
        Target::Lib,
        Target::Bin("tool".to_string()),
        Target::Test("odd".to_string()),
        Target::Example("shown".to_string()),
    ]);
}

const ODD: &str = "     Running checks/x.rs (/t/debug/deps/odd-1d)\n";
const RERUN: &str = "error: test failed, to rerun pass `-p probe --test odd`\n";
const ENDED: &str =
    "\nCaused by:\n  process didn't exit successfully: `/t/debug/deps/odd-1d` (signal: 6)\n";
/// What a cargo a test started says of its own.
const INNER: &str = "     Running tests/inner.rs (/elsewhere/inner-9f)\ntest inner ... FAILED\n\n\
                     failures:\n    inner\n\ntest result: FAILED. 0 passed; 1 failed\n\
                     error: test failed, to rerun pass `--test odd`\n";

#[test]
fn what_failed_is_named_by_the_binary_that_ran_it() {
    let built = built(&records());
    let odd = |test| witness(Target::Test("odd".to_string()), test);
    let two = "test two ... FAILED\ntest three - should panic ... FAILED\n\nfailures:\n\n\
               ---- two stdout ----\nwords\n\nfailures:\n    three\n    two\n\n\
               test result: FAILED. 0 passed; 2 failed\n\n";
    let lib = "     Running unittests src/lib.rs (target/debug/deps/probe-1a)\ntest one ... ok\n\
               test result: ok. 1 passed\n\n";
    for (what, log, want) in [
        (
            "a test in a file of a path of its own",
            format!("{lib}{ODD}{two}{RERUN}"),
            vec![odd(Some("three")), odd(Some("two"))],
        ),
        (
            "every binary that failed, where the run went on",
            format!(
                "     Running unittests src/lib.rs (target/debug/deps/probe-1a)\nfailures:\n    one\n\n\
                 test result: FAILED. 0 passed\n\nerror: test failed, to rerun pass `-p probe --lib`\n\
                 {ODD}{two}{RERUN}error: 2 targets failed:\n    `-p probe --lib`\n"
            ),
            vec![witness(Target::Lib, Some("one")), odd(Some("three")), odd(Some("two"))],
        ),
        (
            "one whose test let through what a cargo of its own said",
            format!("{ODD}{INNER}failures:\n    outer\n\ntest result: FAILED. 0 passed\n\n{RERUN}"),
            vec![odd(Some("outer"))],
        ),
        (
            "one that passed and let such a thing through",
            format!("{ODD}{INNER}test result: ok. 1 passed\n"),
            vec![],
        ),
        (
            "one that ended before it said what failed",
            format!("{ODD}running 1 test\n{RERUN}{ENDED}"),
            vec![odd(None)],
        ),
        (
            "one that let such a thing through and then ended",
            format!("{ODD}{INNER}{RERUN}{ENDED}"),
            vec![odd(None)],
        ),
        (
            "one with no tests of its own to name",
            format!("{ODD}thread 'main' panicked\n{RERUN}"),
            vec![odd(None)],
        ),
        ("no binary", "error: no such thing\n".to_string(), vec![]),
    ] {
        assert_eq!(failed(&log, &built), want, "{what}");
    }
}

#[test]
fn the_test_a_binary_ended_at_is_the_last_it_began() {
    for (log, want) in [
        (
            "test a ... ok\ntest b::c ... error: test failed\n",
            Some("b::c"),
        ),
        (
            "test a ... ok\ntest b - should panic ... words\nmore\n",
            Some("b"),
        ),
        (
            "test outer ... words\ntest inner ... FAILED\n",
            Some("outer"),
        ),
        ("no test here\n", None),
    ] {
        assert_eq!(was_at(log), want, "{log}");
    }
}

#[test]
fn a_binary_ran_a_test_where_its_own_count_says_so() {
    let none = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 1 ignored\n";
    let one = "running 1 test\ntest holds ... ok\n\ntest result: ok. 1 passed; 0 failed\n";
    for (log, want) in [(none, Some(false)), (one, Some(true)), ("words\n", None)] {
        assert_eq!(ran(log), want, "{log}");
    }
    // what a test let through of a cargo of its own is before the count of the binary
    assert_eq!(ran(&format!("{none}{one}")), Some(true));
    assert_eq!(ran(&format!("{one}{none}")), Some(false));
}
