//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock bench test` over test binaries that do not finish, and over a flag that
//! takes a value.
//!
//! The unit tests of `src/bench.rs` read recorded cargo output. These run the
//! verb end to end over a bench crate whose binaries abort, exit midway or have
//! no harness, which is where the counts are made from a real stream.

#[path = "common/ambient.rs"]
mod ambient;
mod common;

use std::fs;
use std::path::Path;
use std::process::Output;
use std::sync::Mutex;

/// One arm at a time: every arm builds into the target directory the machine
/// chose, with fixture crates at different paths.
static LOCK: Mutex<()> = Mutex::new(());

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

/// A mock directory with no member and one bench crate, its own cargo root,
/// named `name`, with the given files under `tests/` and a manifest tail.
fn fixture(root: &Path, name: &str, manifest_tail: &str, tests: &[(&str, &str)]) {
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = []\n",
    );
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
    fs::create_dir_all(root.join(".git")).unwrap();
    let dir = root.join("mock/benches").join(name);
    write(
        &dir.join("Cargo.toml"),
        &format!(
            "[workspace]\n\n[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n{manifest_tail}"
        ),
    );
    write(&dir.join("src/lib.rs"), "");
    for (file, body) in tests {
        write(&dir.join("tests").join(file), body);
    }
}

fn bench_test(root: &Path, args: &[&str]) -> Output {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    common::mockspace()
        .args(["--dir", "mock", "bench", "test"])
        .args(args)
        .current_dir(root)
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

const TWO_PASS: &str = "#[test]\nfn after_one() {}\n#[test]\nfn after_two() {}\n";

#[test]
fn an_aborting_binary_is_named_and_the_binary_after_it_runs() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "benchabort", "", &[
        (
            "a_aborts.rs",
            "#[test]\nfn aborts() { std::process::abort() }\n",
        ),
        ("b_after.rs", TWO_PASS),
    ]);
    let o = bench_test(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        !o.status.success(),
        "an aborted binary must fail the run:\n{t}"
    );
    assert!(
        t.contains("1 carrying tests, 2 passed, 0 failed, 0 ignored, 1 aborted"),
        "the second binary's two tests counted, the abort counted once:\n{t}"
    );
    assert!(
        t.contains("a_aborts") && t.contains("SIGABRT"),
        "the failed binary is named by its target and how it ended:\n{t}"
    );
}

/// The control: the same two binaries with the first passing end green, so a
/// run that is always red would not pass the test above for the right reason.
#[test]
fn the_same_binaries_with_no_abort_pass_and_count_none_aborted() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "benchnoabort", "", &[
        ("a_first.rs", "#[test]\nfn first() {}\n"),
        ("b_after.rs", TWO_PASS),
    ]);
    let o = bench_test(tmp.path(), &[]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("1 carrying tests, 3 passed, 0 failed, 0 ignored"),
        "{t}"
    );
    assert!(!t.contains("failed binary"), "{t}");
}

#[test]
fn a_binary_that_exits_with_code_zero_midway_is_a_failed_binary() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "benchexitzero", "", &[(
        "a_exits.rs",
        "#[test]\nfn exits() { std::process::exit(0) }\n",
    )]);
    let o = bench_test(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        !o.status.success(),
        "cargo ends 0 here and the run still fails:\n{t}"
    );
    assert!(t.contains("ended with no result line"), "{t}");
    assert!(t.contains("1 aborted"), "{t}");
}

#[test]
fn a_target_with_no_harness_is_named_where_it_aborts() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(
        tmp.path(),
        "benchnoharnessabort",
        "\n[[test]]\nname = \"plain\"\npath = \"tests/plain.rs\"\nharness = false\n",
        &[("plain.rs", "fn main() { std::process::abort() }\n"), ("b_after.rs", TWO_PASS)],
    );
    let o = bench_test(tmp.path(), &[]);
    let t = text(&o);
    assert!(!o.status.success(), "{t}");
    assert!(t.contains("plain") && t.contains("SIGABRT"), "{t}");
    assert!(
        t.contains("2 passed"),
        "the binary after it still ran:\n{t}"
    );
}

/// The control: a target with no harness that ends well is no failed binary and
/// carries no tests of its own.
#[test]
fn a_target_with_no_harness_that_passes_is_no_failed_binary() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(
        tmp.path(),
        "benchnoharnesspass",
        "\n[[test]]\nname = \"plain\"\npath = \"tests/plain.rs\"\nharness = false\n",
        &[("plain.rs", "fn main() {}\n"), ("b_after.rs", TWO_PASS)],
    );
    let o = bench_test(tmp.path(), &[]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("1 carrying tests, 2 passed, 0 failed, 0 ignored"),
        "{t}"
    );
    assert!(!t.contains("failed binary"), "{t}");
}

#[test]
fn a_flag_with_a_value_given_to_bench_test_reaches_cargo_whole() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "benchtestflag", "", &[
        (
            "a_aborts.rs",
            "#[test]\nfn aborts() { std::process::abort() }\n",
        ),
        ("b_after.rs", TWO_PASS),
    ]);
    let o = bench_test(tmp.path(), &["--test", "b_after"]);
    let t = text(&o);
    assert!(
        o.status.success(),
        "`--test b_after` runs that binary alone and selects no crate by its name:\n{t}"
    );
    assert!(
        t.contains("1 carrying tests, 2 passed, 0 failed, 0 ignored"),
        "{t}"
    );
}
