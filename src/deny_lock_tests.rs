//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the dependency gate leaves beside a manifest.
//!
//! `cargo deny check` writes a `Cargo.lock` where a root has none, so a push left an untracked
//! file in the repository at every root whose lockfile is not committed. The stand-in for `cargo`
//! writes one into its working directory as cargo-deny does.

use std::path::{Path, PathBuf};
use std::process::Command;

use mockspace_manifest::scratch::tempdir;
use tempfile::TempDir;

use super::run_deny_with;

const WRITTEN: &str = "# written by the check\n";

pub(super) fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A repository with one committed manifest and the config, a root of the gate.
fn repository() -> TempDir {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    git(root, &["init", "-q", "-b", "dev"]);
    std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    std::fs::write(root.join("deny.toml"), "[licenses]\n").unwrap();
    git(root, &["add", "Cargo.toml", "deny.toml"]);
    git(root, &["commit", "-q", "-m", "chore: start"]);
    assert_eq!(
        git(root, &["status", "--porcelain"]),
        "",
        "the repository starts clean"
    );
    tmp
}

/// A `cargo` that writes the lockfile text into its working directory, as cargo-deny does where
/// there is none, says nothing and exits with `code`. It lives in a directory of its own, outside
/// the repository, which the returned guard keeps.
fn stand_in(code: i32) -> (TempDir, PathBuf) {
    let tools = tempdir().unwrap();
    let path = tools.path().join("stand-in-cargo");
    let script =
        format!("#!/usr/bin/env bash\nprintf '%s' '{WRITTEN}' > Cargo.lock\nexit {code}\n");
    crate::test_exec::write_executable(&path, script.as_bytes());
    (tools, path)
}

fn run(root: &Path, cargo: &Path) -> Result<(), String> {
    run_deny_with(cargo.as_os_str(), root, &root.join("deny.toml"))
}

#[test]
fn a_lockfile_the_check_created_is_removed() {
    let repo = repository();
    let (_tools, cargo) = stand_in(0);

    assert_eq!(run(repo.path(), &cargo), Ok(()));

    assert_eq!(
        git(repo.path(), &["status", "--porcelain"]),
        "",
        "the check left a file in the repository"
    );
}

#[test]
fn a_lockfile_a_failed_check_created_is_removed() {
    let repo = repository();
    let (_tools, cargo) = stand_in(4);

    let err = run(repo.path(), &cargo).expect_err("a non-zero exit is a failed check");

    assert!(
        err.contains("exited with status 4"),
        "the failure lost its words: {err}"
    );
    assert_eq!(
        git(repo.path(), &["status", "--porcelain"]),
        "",
        "the failed check left a file in the repository"
    );
}

#[test]
fn a_lockfile_that_stood_is_left_as_the_check_left_it() {
    let repo = repository();
    let root = repo.path();
    std::fs::write(root.join("Cargo.lock"), "# committed\n").unwrap();
    git(root, &["add", "Cargo.lock"]);
    git(root, &["commit", "-q", "-m", "chore: track the lockfile"]);
    let (_tools, cargo) = stand_in(0);

    assert_eq!(run(root, &cargo), Ok(()));

    assert_eq!(
        std::fs::read_to_string(root.join("Cargo.lock")).unwrap(),
        WRITTEN,
        "a lockfile that stood was removed or put back"
    );
}
