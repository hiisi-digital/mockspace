//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// The fixtures are the text of cargo's one pipe as a probe wrote it, a binary
/// that aborts, exits midway or has no harness, and nothing else: no header or
/// footer is cut by the test.
const ONE_OF_THREE_ABORTS: &str = include_str!("bench_fixtures/one_of_three_aborts.txt");
const THREE_PASS: &str = include_str!("bench_fixtures/three_pass.txt");
const EXIT_ZERO: &str = include_str!("bench_fixtures/exit_with_code_zero.txt");
const EXIT_THREE: &str = include_str!("bench_fixtures/exit_with_code_three.txt");
const NO_HARNESS_PASSES: &str = include_str!("bench_fixtures/no_harness_passes.txt");
const NO_HARNESS_ABORTS: &str = include_str!("bench_fixtures/no_harness_aborts.txt");
const ALL_ONE_OF_THREE: &str = include_str!("bench_fixtures/all_targets_one_of_three_aborts.txt");
const ALL_EXIT_ZERO: &str = include_str!("bench_fixtures/all_targets_exit_with_code_zero.txt");
const ALL_EXIT_THREE: &str = include_str!("bench_fixtures/all_targets_exit_with_code_three.txt");
const ALL_NO_HARNESS_ABORTS: &str =
    include_str!("bench_fixtures/all_targets_no_harness_aborts.txt");

const SIGABRT: &str = "signal: 6, SIGABRT: process abort signal";

fn failed(target: &str, ended: &str, aborted: u64) -> FailedBinary {
    FailedBinary {
        target: target.to_string(),
        ended: ended.to_string(),
        aborted,
    }
}

fn reading(p: u64, f: u64, i: u64, a: u64, binaries: Vec<FailedBinary>) -> Reading {
    Reading {
        passed: p,
        failed: f,
        ignored: i,
        aborted: a,
        binaries,
    }
}

/// The abort of one test of three: one reported, two aborted, and the target and
/// the signal named. The count is the announced less the reported, never none.
#[test]
fn a_section_with_no_result_line_is_a_failed_binary_and_the_rest_are_counted() {
    assert_eq!(
        read(ONE_OF_THREE_ABORTS),
        reading(1, 0, 0, 2, vec![failed("tests/c_three.rs", SIGABRT, 2)])
    );
    // An exit of its own: cargo says the status and the binary announced one.
    assert_eq!(
        read(EXIT_THREE),
        reading(0, 0, 0, 1, vec![failed(
            "tests/d_exits.rs",
            "exit status: 3",
            1
        )])
    );
    // With code 0 cargo says nothing, and the missing result line is the trace.
    assert_eq!(
        read(EXIT_ZERO),
        reading(0, 0, 0, 1, vec![failed("tests/d_exits.rs", NO_RESULT, 1)])
    );
    // A target with no harness that passes prints no group and is no binary.
    assert_eq!(read(NO_HARNESS_PASSES), Reading::default());
    // One that aborts is a failed binary, named, carrying no tests of its own.
    let aborts = read(NO_HARNESS_ABORTS);
    assert_eq!(
        aborts,
        reading(0, 0, 0, 0, vec![failed("tests/e_noharness.rs", SIGABRT, 0)])
    );
    assert!(!aborts.carries_tests());
    // The same shapes among every target, where each section is told by its own
    // `Running` line and the binaries after a failed one are still counted.
    assert_eq!(
        read(ALL_ONE_OF_THREE),
        reading(2, 0, 0, 2, vec![failed("tests/c_three.rs", SIGABRT, 2)])
    );
    assert_eq!(
        read(ALL_EXIT_ZERO),
        reading(3, 0, 0, 1, vec![failed("tests/d_exits.rs", NO_RESULT, 1)])
    );
    assert_eq!(
        read(ALL_EXIT_THREE),
        reading(3, 0, 0, 1, vec![failed(
            "tests/d_exits.rs",
            "exit status: 3",
            1
        )])
    );
    assert_eq!(
        read(ALL_NO_HARNESS_ABORTS),
        reading(4, 0, 0, 0, vec![failed("tests/e_noharness.rs", SIGABRT, 0)])
    );
}

/// The control: output with no abort reads as the result lines say, with no
/// failed binary and nothing aborted.
#[test]
fn an_output_with_no_abort_reads_as_its_result_lines_say() {
    let r = read(THREE_PASS);
    assert_eq!(r, reading(3, 0, 0, 0, vec![]));
    assert!(r.carries_tests());
    assert_eq!(
        (r.passed, r.failed, r.ignored),
        crate::bench::parse_test_result_lines(THREE_PASS),
        "the sections count what the whole output's result lines do"
    );
}

/// A binary that announced 100 tests and overflowed at the 99th printed 98
/// results: 98 counted by their results and two aborted, not a hundred aborted.
#[test]
fn the_count_is_the_announced_less_the_reported() {
    let mut text = String::from(
        "   Compiling x v0.0.0\n     Running tests/big.rs (target/debug/deps/big-1)\n\nrunning 100 tests\n",
    );
    for n in 0 .. 96 {
        text.push_str(&format!("test t{n} ... ok\n"));
    }
    text.push_str("test t96 ... FAILED\ntest t97 ... ignored\n");
    text.push_str("error: test failed, to rerun pass `--test big`\n\nCaused by:\n  process didn't exit successfully: `target/debug/deps/big-1` (signal: 6, SIGABRT: process abort signal)\n");
    assert_eq!(
        read(&text),
        reading(96, 1, 1, 2, vec![failed("tests/big.rs", SIGABRT, 2)])
    );
}

/// A test that fails with a result line is counted from the line and is no
/// failed binary: its crate fails by cargo's exit, as it did.
#[test]
fn a_binary_that_finished_with_failing_tests_is_counted_by_its_result_line() {
    let text = "     Running tests/a.rs (target/debug/deps/a-1)\n\nrunning 2 tests\ntest a ... ok\ntest b ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\nerror: test failed, to rerun pass `--test a`\n\nCaused by:\n  process didn't exit successfully: `target/debug/deps/a-1` (exit status: 101)\n";
    assert_eq!(read(text), reading(1, 1, 0, 0, vec![]));
}

/// Text before the first section belongs to no binary, and a `Doc-tests`
/// section ends the one before it.
#[test]
fn text_before_the_first_section_is_no_binarys_and_doc_tests_is_a_section() {
    let text = "running 5 tests\nwarning: something before cargo ran anything\n     Running tests/a.rs (target/debug/deps/a-1)\n\nrunning 1 test\ntest a ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n   Doc-tests demo\n\nrunning 2 tests\ntest x ... ok\n";
    assert_eq!(
        read(text),
        reading(2, 0, 0, 1, vec![failed("Doc-tests demo", NO_RESULT, 1)])
    );
    assert_eq!(
        read("error[E0308]: mismatched types\nsome other text"),
        Reading::default()
    );
}

/// A custom harness that prints `running <n> tests` and no result line is read as
/// a libtest binary that did not finish: the text is what is read, and nothing
/// else is asked of the target.
#[test]
fn a_custom_harness_that_announces_and_reports_nothing_is_read_as_unfinished() {
    let text = "     Running tests/own.rs (target/debug/deps/own-1)\n\nrunning 4 tests\nown harness done\n";
    assert_eq!(
        read(text),
        reading(0, 0, 0, 4, vec![failed("tests/own.rs", NO_RESULT, 4)])
    );
}

/// A line of a test's own output that happens to start with the word is no
/// section: cargo indents its status lines.
#[test]
fn a_test_line_that_starts_with_running_is_not_a_section() {
    let text = "     Running tests/a.rs (target/debug/deps/a-1)\n\nrunning 1 test\nRunning my own thing\ntest a ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
    assert_eq!(read(text), reading(1, 0, 0, 0, vec![]));
}
