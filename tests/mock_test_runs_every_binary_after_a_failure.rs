//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock test` starts every `cargo test` with `--no-fail-fast`, so a test
//! binary that fails does not stop the binaries after it, and a caller's own
//! stop-at-failure words are not given a second time.
//!
//! The members run under `--plain` here, which is `cargo test`; the tool crate
//! runs under `cargo test` whichever runner the members have.

#[path = "common/ambient.rs"]
mod ambient;
mod common;

use std::fs;
use std::path::Path;
use std::process::Output;
use std::sync::Mutex;

/// One arm at a time, as the other arms that build fixtures into one target.
static LOCK: Mutex<()> = Mutex::new(());

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

const FAILS: &str = "#[test]\nfn fails() { assert!(false, \"on purpose\"); }\n";
const PASSES: &str = "#[test]\nfn passes() {}\n";

/// A member and a tool crate, each with two test binaries named by the crate,
/// `*_a_first.rs` before `*_b_second.rs`, the first with the body given.
fn fixture(root: &Path, tag: &str, first: &str) {
    write(
        &root.join("mock/Cargo.toml"),
        &format!("[workspace]\nresolver = \"2\"\nmembers = [\"crates/m{tag}\"]\n"),
    );
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
    fs::create_dir_all(root.join(".git")).unwrap();
    let member = root.join(format!("mock/crates/m{tag}"));
    write(
        &member.join("Cargo.toml"),
        &format!("[package]\nname = \"m{tag}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"),
    );
    write(&member.join("src/lib.rs"), "");
    write(&member.join("tests/m_a_first.rs"), first);
    write(&member.join("tests/m_b_second.rs"), PASSES);
    let tool = root.join(format!("mock/tools/t{tag}"));
    write(
        &tool.join("Cargo.toml"),
        &format!(
            "[workspace]\n\n[package]\nname = \"t{tag}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"
        ),
    );
    write(&tool.join("src/lib.rs"), "");
    write(&tool.join("tests/t_a_first.rs"), first);
    write(&tool.join("tests/t_b_second.rs"), PASSES);
}

fn mock_test(root: &Path, args: &[&str]) -> Output {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    common::mockspace()
        .args(["--dir", "mock", "test"])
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

fn nextest_here() -> bool {
    std::process::Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn a_failing_binary_does_not_stop_the_next_under_plain() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "stops", FAILS);
    let o = mock_test(tmp.path(), &["--plain"]);
    let t = text(&o);
    assert!(!o.status.success(), "the first binaries fail:\n{t}");
    for ran in [
        "tests/m_a_first.rs",
        "tests/m_b_second.rs",
        "tests/t_a_first.rs",
        "tests/t_b_second.rs",
    ] {
        assert!(
            t.contains(&format!("Running {ran}")),
            "{ran} did not run after a failure before it:\n{t}"
        );
    }
}

/// The control: the same binaries with the first passing run every one of them
/// and end green, so a run that always fails does not pass the test above.
#[test]
fn a_passing_first_binary_runs_every_binary_and_ends_green() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "control", PASSES);
    let o = mock_test(tmp.path(), &["--plain"]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    for ran in ["tests/m_b_second.rs", "tests/t_b_second.rs"] {
        assert!(t.contains(&format!("Running {ran}")), "{ran}:\n{t}");
    }
}

#[test]
fn a_flag_given_by_the_caller_is_not_given_twice() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), "twice", PASSES);
    // Cargo refuses `--no-fail-fast` twice, so the verb's own is left out.
    let o = mock_test(tmp.path(), &["--plain", "--no-fail-fast"]);
    let t = text(&o);
    assert!(
        o.status.success(),
        "plain, `--no-fail-fast` given by the caller:\n{t}"
    );
    assert!(!t.contains("cannot be used multiple times"), "{t}");
    // Cargo has no `--fail-fast`: the word is nextest's and goes to no `cargo test`, so
    // where no tree is under nextest it is refused, naming it, before anything runs.
    let o = mock_test(tmp.path(), &["--plain", "--fail-fast"]);
    let t = text(&o);
    assert!(
        !o.status.success(),
        "plain, `--fail-fast` has no tree to go to:\n{t}"
    );
    assert!(
        t.contains("--fail-fast") && !t.contains("Running"),
        "refused before anything ran:\n{t}"
    );
    if !nextest_here() {
        eprintln!("cargo-nextest is not installed; the nextest half is not exercised here");
        return;
    }
    // Under nextest the word reaches the members as written and the verb gives none of its
    // own beside it, which nextest would refuse (`--max-fail` beside `--no-fail-fast`) or settle
    // by the order; the tool tree, under cargo test, says it left the word out.
    for args in [&["--no-fail-fast"][..], &["--fail-fast"], &["--max-fail", "1"]] {
        let o = mock_test(tmp.path(), args);
        let t = text(&o);
        assert!(
            o.status.success(),
            "nextest, {args:?} given by the caller:\n{t}"
        );
        if args[0] != "--no-fail-fast" {
            assert!(
                t.contains("left out") && t.contains(args[0]),
                "the tool tree says so:\n{t}"
            );
        }
    }
}
