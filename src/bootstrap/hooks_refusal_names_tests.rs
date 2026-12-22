//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A generated gate script that refuses prints its own name, so the person reading the refusal
//! knows which hook it came from without knowing which tool wrote the hook.
//!
//! Each test runs the generated script for real, with a stub standing in for the program the hook
//! asks, and reads what the script printed.

use std::fs;
use std::process::Command;

use super::{HookLayout, gen_commit_msg, gen_pre_commit};

/// What the generated commit-msg hook did with `stub` as the only `mock` on its `PATH`, or with
/// none: its exit code and everything it printed.
fn commit_msg_run(stub: Option<&str>) -> (Option<i32>, String) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = tmp.path();
    let msg = dir.join("COMMIT_EDITMSG");
    fs::write(&msg, "feat: x").unwrap();
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    if let Some(body) = stub {
        crate::test_exec::write_executable(&bin.join("mock"), body);
    }
    let hook = dir.join("hook.sh");
    crate::test_exec::write_executable(&hook, gen_commit_msg(&dir.join("no-user-hook")));
    let out = Command::new(&hook)
        .arg(&msg)
        .current_dir(dir)
        // only the stub directory and the system's, so a launcher installed on this machine cannot leak in
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_commit_message_the_lints_refuse_is_refused_by_name() {
    let (code, said) = commit_msg_run(Some(
        "#!/usr/bin/env bash\necho 'a lint said no' >&2\nexit 1\n",
    ));
    assert_eq!(code, Some(1), "{said}");
    assert!(
        said.contains("a lint said no"),
        "the lint's own words stay: {said}"
    );
    assert!(
        said.contains("blocked: commit-msg"),
        "and the hook says which refused: {said}"
    );
}

#[test]
fn a_commit_message_hook_with_no_launcher_says_which_hook_cannot_run() {
    let (code, said) = commit_msg_run(None);
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("blocked: commit-msg"), "{said}");
    assert!(
        said.contains("cargo install cargo-mock"),
        "and how to mend it: {said}"
    );
}

#[test]
fn a_commit_message_that_passes_prints_nothing() {
    let (code, said) = commit_msg_run(Some("#!/usr/bin/env bash\nexit 0\n"));
    assert_eq!(code, Some(0), "{said}");
    assert!(
        said.is_empty(),
        "a hook with nothing to report prints nothing: {said}"
    );
}

// Mutation: drop the `blocked: pre-push` line from the refusal of the message scan.
#[test]
fn a_push_with_no_launcher_says_which_hook_cannot_run() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = tmp.path();
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let scan = dir.join("scan.sh");
    fs::write(
        &scan,
        format!("PREPUSH_STDIN=''\n{}", super::message_prepush_scan_body()),
    )
    .unwrap();

    let out = Command::new("bash")
        .arg(&scan)
        .current_dir(dir)
        // only an empty directory and the system's, so a launcher installed on this machine cannot leak in
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();

    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("blocked: pre-push"), "{said}");
    assert!(
        said.contains("cargo install cargo-mock"),
        "and how to mend it: {said}"
    );
    assert!(
        out.stdout.is_empty(),
        "nothing goes to stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_test_history_commit_the_check_refuses_is_refused_by_name() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    fs::create_dir_all(root.join("mock/test-history")).unwrap();
    fs::write(root.join("mock/test-history/a.json"), "{}").unwrap();
    git(&["add", "mock/test-history/a.json"]);
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    crate::test_exec::write_executable(
        &bin.join("cargo"),
        "#!/bin/sh\necho 'member m lost its green'\nexit 1\n",
    );
    let hook = root.join("hook.sh");
    crate::test_exec::write_executable(
        &hook,
        gen_pre_commit(
            "mock",
            &HookLayout::of(&["crates"]),
            &root.join("no-user-hook"),
        ),
    );

    let out = Command::new("bash")
        .arg(&hook)
        .current_dir(root)
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .env("HOME", root)
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .expect("bash runs");

    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(
        said.contains("member m lost its green"),
        "the check's own words stay: {said}"
    );
    assert!(
        said.contains("blocked: pre-commit"),
        "and the hook says which refused: {said}"
    );
}
