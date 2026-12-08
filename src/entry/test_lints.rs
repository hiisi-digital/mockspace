//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lints tree of `mock test`: the copy of the generated lint crate the run's own load wrote.
//!
//! The copy is a crate of the worktree (`custom_lints::copy`) and is tested with `cargo test
//! --locked`, so cargo never rewrites the lock the library was built against, and a lock that does
//! not suit the manifest is a failed lints tree rather than a different resolution. No lock is held
//! while it runs: nothing a peer writes reaches it.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The label of the lints tree in the run's output.
pub(crate) const WHAT: &str = "lints";

/// Why the lints tree is not reached by a plain `cargo test` in `mock/`.
pub(crate) const BECAUSE: &str =
    "a copy of the generated crate written by this run, its own workspace, never a member";

/// What the run says when its load wrote no copy.
pub(crate) fn no_copy_note() -> &'static str {
    "note: this run wrote no copy of the lint crate (no `mock/lints/*.rs`, or an engine started \
     without the launcher's dependency), so `mock/lints/*.rs` tests are not in this run."
}

/// The `cargo test` of the copy at `dir`, built into `target_dir` where one is given, and run with
/// `--locked`. The flag comes before `args`, so a `--` of the caller's still separates cargo's
/// words from the test binaries'.
pub(crate) fn lints_command(dir: &Path, target_dir: Option<&PathBuf>, args: &[&str]) -> Command {
    let before_separator = args.iter().take_while(|a| **a != "--");
    let given = before_separator.clone().any(|a| *a == "--locked");
    let mut all: Vec<&str> = Vec::new();
    if !given {
        all.push("--locked");
    }
    all.extend_from_slice(args);
    super::test::plain_command(dir, target_dir, None, &all)
}

/// Run the tests of the copy at `dir` and answer whether they passed. A copy with no `Cargo.lock`
/// is a failed tree that says so.
pub(crate) fn run_copy(dir: &Path, target_dir: Option<&PathBuf>, args: &[&str]) -> bool {
    if !dir.join("Cargo.lock").is_file() {
        eprintln!(
            "mock test: the lint crate copy at {} has no Cargo.lock, so it cannot be tested \
             with `--locked`. Run `mock check` here to write it again.",
            dir.display()
        );
        return false;
    }
    lints_command(dir, target_dir, args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
