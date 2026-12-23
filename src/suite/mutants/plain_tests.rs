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

fn red(target: Target, test: Option<&str>) -> Came {
    Came::Red {
        test: Witness {
            target,
            test: test.map(str::to_string),
        },
        hung: false,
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

#[test]
fn the_binary_that_ended_the_run_is_named_with_the_first_test_it_lists() {
    let built = built(&records());
    let odd = || Target::Test("odd".to_string());
    for (what, log, want) in [
        (
            "a test in a file of a path of its own",
            "     Running unittests src/lib.rs (target/debug/deps/probe-1a)\ntest one ... ok\n\
             test result: ok. 1 passed\n     Running checks/x.rs (/t/debug/deps/odd-1d)\n\
             test two ... FAILED\ntest three - should panic ... FAILED\n\nfailures:\n\n\
             ---- two stdout ----\nwords\n\nfailures:\n    three\n    two\n\n\
             test result: FAILED. 0 passed; 2 failed\n",
            red(odd(), Some("three")),
        ),
        (
            "one whose test let through what a cargo of its own said",
            "     Running checks/x.rs (/t/debug/deps/odd-1d)\n\
             \x20    Running tests/inner.rs (/elsewhere/inner-9f)\ntest inner ... FAILED\n\n\
             failures:\n    inner\n\ntest result: FAILED. 0 passed; 1 failed\n\
             test outer ... FAILED\n\nfailures:\n    outer\n\ntest result: FAILED. 0 passed\n",
            red(odd(), Some("outer")),
        ),
        (
            "one that ended before it said what failed",
            "     Running checks/x.rs (/t/debug/deps/odd-1d)\nrunning 1 test\n\
             error: test failed\nprocess didn't exit successfully (signal: 6)\n",
            red(odd(), None),
        ),
    ] {
        assert_eq!(red_of(log, &built), want, "{what}");
    }
    let none = red_of("error: no such thing\n", &built);
    assert!(matches!(none, Came::NotRun(_)), "{none:?}");
}

#[test]
fn a_binary_ran_a_test_where_its_own_count_says_so() {
    let none = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 1 ignored\n";
    let one = "running 1 test\ntest holds ... ok\n\ntest result: ok. 1 passed; 0 failed\n";
    for (log, want) in [(none, false), (one, true), ("", false)] {
        assert_eq!(ran(log), want, "{log}");
    }
    // what a test let through of a cargo of its own is before the count of the binary
    assert!(ran(&format!("{none}{one}")));
    assert!(!ran(&format!("{one}{none}")));
}
