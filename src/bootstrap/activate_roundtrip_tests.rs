//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a deactivate of the engine's leaves behind: the path the clone had before the gate took
//! it, or none where it had none, whatever the gate did in between.
//!
//! Each test runs `activate` and then `deactivate` over a repository it makes, with a `git-shook`
//! that refuses in front of the `PATH`, so the gate takes the key itself.

use std::process::Command;

use super::*;

fn clone() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = guard.path().to_path_buf();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    let mock = root.join("mock");
    fs::create_dir_all(mock.join("target/hooks")).unwrap();
    (guard, root, mock)
}

fn key(root: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["config", "--local", "--get", "core.hooksPath"])
        .current_dir(root)
        .output()
        .unwrap();
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set(root: &Path, value: &str) {
    let out = Command::new("git")
        .args(["config", "--local", "core.hooksPath", value])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

fn activate_where_git_shook_refuses(root: &Path, mock: &Path) {
    let bin = root.join("no-shook-bin");
    fs::create_dir_all(&bin).unwrap();
    crate::test_exec::write_executable(&bin.join("git-shook"), "#!/bin/sh\nexit 1\n");
    activate_with(root, mock, Some(&bin), &mut |_| {}).unwrap();
}

// Mutation: have `deactivate` skip the saved path and unset the key.
#[test]
fn a_deactivate_after_the_gate_took_a_foreign_path_puts_it_back() {
    let (_g, root, mock) = clone();
    set(&root, ".husky");

    activate_where_git_shook_refuses(&root, &mock);
    let taken = key(&root).expect("the gate holds the key");
    assert_ne!(taken, ".husky", "control: the gate took the key");
    // a second run finds the key its own and must not save its own path over the saved one
    activate_where_git_shook_refuses(&root, &mock);
    assert_eq!(key(&root).as_deref(), Some(taken.as_str()));

    deactivate(&root).unwrap();

    assert_eq!(
        key(&root).as_deref(),
        Some(".husky"),
        "the path it found is the path it leaves"
    );
}

// Mutation: have `activate` save the path of the gate too.
#[test]
fn a_deactivate_after_the_gate_took_a_clone_with_no_path_leaves_none() {
    let (_g, root, mock) = clone();
    assert_eq!(key(&root), None, "control: the clone had none");

    activate_where_git_shook_refuses(&root, &mock);
    assert!(key(&root).is_some(), "control: the gate took the key");
    activate_where_git_shook_refuses(&root, &mock);

    deactivate(&root).unwrap();

    assert_eq!(key(&root), None, "none where there was none");
}
