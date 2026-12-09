//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock test` over test names leaves the tree as the run without them left it.
//!
//! A word of the line that is no flag names tests, and the history flavour used to be built from
//! it: a run naming two tests wrote `test-history/<the two names>/`, an untracked directory next
//! to the one of the run that was committed, and a name past the length of a file name could not
//! be kept at all.
//!
//! Needs cargo-nextest, and says so and passes without it, as `mock_test_selects_what_changed`
//! does: the names are read by nextest, and a machine without it runs the members under `cargo
//! test`.

mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// A test whose name is longer than a file name may be, so a directory made from it cannot exist.
const LONG: &str = "a_test_with_a_name_that_runs_on_until_no_file_name_could_hold_it_as_a_directory_\
     and_so_it_goes_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_\
     and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on_and_on";

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

/// `base` holds two tests the runs name and one they do not, and `solo` one, with the long name.
/// A run naming every test of a member took the member for a whole pass and wrote its record
/// under the names.
fn fixture(root: &Path) {
    common::git_init(root);
    write(
        &root.join("mockspace.toml"),
        "project_name = \"fixture\"\nmock_dir = \"mock\"\n",
    );
    write(&root.join(".gitignore"), "target/\n");
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/base\", \"crates/solo\"]\n",
    );
    let pkg = |name: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n"
        )
    };
    write(&root.join("mock/crates/base/Cargo.toml"), &pkg("base"));
    write(
        &root.join("mock/crates/base/src/lib.rs"),
        &format!(
            "pub fn four() -> u32 {{ 4 }}\n#[test]\nfn quick_base() {{ assert_eq!(four(), 4); }}\n\
             #[test]\nfn quick_two() {{}}\n#[test]\nfn quick_unnamed() {{}}\n"
        ),
    );
    write(&root.join("mock/crates/solo/Cargo.toml"), &pkg("solo"));
    write(
        &root.join("mock/crates/solo/src/lib.rs"),
        &format!("#[test]\nfn {LONG}() {{}}\n"),
    );
}

fn mock(root: &Path, args: &[&str]) -> (bool, String) {
    let o: Output = Command::new(env!("CARGO_BIN_EXE_mockspace"))
        .args(["--dir", "mock", "test"])
        .args(args)
        .current_dir(root)
        // The fixture's own `target/`, whatever the caller shares.
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR")
        // The run sets no gate up in the fixture, so a commit of it runs no hook.
        .env("MOCKSPACE_NO_AUTO_ACTIVATE", "1")
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    (o.status.success(), text)
}

fn nextest_here() -> bool {
    Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The directories under the history, by name.
fn flavours(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(root.join("mock/test-history"))
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

#[test]
fn a_run_naming_tests_leaves_nothing_in_the_tree() {
    if !nextest_here() {
        eprintln!("cargo-nextest is not installed; the names are not exercised here");
        return;
    }
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);

    // The run that is committed: every member, the record of it kept under `default`.
    let (ok, text) = mock(root, &[]);
    assert!(ok, "the first run:\n{text}");
    common::git_in_dir(root, &["add", "-A"]);
    common::git_in_dir(root, &["commit", "-q", "-m", "chore: start"]);
    assert_eq!(
        flavours(root),
        ["default"],
        "the control: one record, the run's own"
    );
    assert_eq!(
        common::git_in_dir(root, &["status", "--porcelain"]),
        "",
        "starts clean"
    );

    // Names after a pass that stands: the member is the record's, as it is for a filter after
    // `--`, and nothing runs. The names were a flavour of their own before, with no record, so
    // the member ran again and a directory was written for it.
    let (ok, text) = mock(root, &["-p", "base", "quick_base", "quick_two"]);
    assert!(ok, "the run naming two tests:\n{text}");
    assert!(
        text.contains("nothing to run"),
        "the member ran for a flavour of the names:\n{text}"
    );
    assert_eq!(
        flavours(root),
        ["default"],
        "a directory was made for the names"
    );
    assert_eq!(
        common::git_in_dir(root, &["status", "--porcelain"]),
        "",
        "the run left something in the tree"
    );

    // The same names, asked to run: the record of the run stays where it was.
    let (ok, text) = mock(root, &["--full", "-p", "base", "quick_base", "quick_two"]);
    assert!(ok, "the run naming two tests:\n{text}");
    assert!(
        text.contains("quick_base") && text.contains("quick_two"),
        "the control: both named tests ran, so the names reached the runner:\n{text}"
    );
    // A run that dropped the names would run the member whole, and this test with it.
    // Mutation: pass no names to the runner.
    assert!(
        !text.contains("quick_unnamed"),
        "a test no name asked for ran, so the names did not reach the runner:\n{text}"
    );
    assert_eq!(
        flavours(root),
        ["default"],
        "a directory was made for the names"
    );
    assert_eq!(common::git_in_dir(root, &["status", "--porcelain"]), "");

    // A name no file name could hold as a directory: nothing is lost for it.
    let (ok, text) = mock(root, &["--full", "-p", "solo", LONG]);
    assert!(ok, "the run naming the long test:\n{text}");
    assert!(
        text.contains(LONG),
        "the control: the long test ran:\n{text}"
    );
    assert!(
        !text.contains("could not keep this run's history"),
        "the run could not keep its record:\n{text}"
    );
    assert_eq!(
        flavours(root),
        ["default"],
        "a directory was made for the long name"
    );
    assert_eq!(common::git_in_dir(root, &["status", "--porcelain"]), "");
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
