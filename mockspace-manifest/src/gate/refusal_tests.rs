//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A durable gating hook that refuses says which hook it is, as the generated hooks do: a
//! `blocked: <hook>` line first, and the refusal's own words after it. A follow-up hook refuses
//! in the same places with the same words and no `blocked:` line, since nothing it does blocks.
//!
//! Each test runs the durable script over a directory it makes, with the ceiling of git's search
//! for a repository set at that directory's parent, so a repository around the temporary directory
//! is never found.

use std::path::Path;
use std::process::Output;

use super::*;

/// Every hook whose script runs the discovery text and can refuse in it.
fn hooks_that_discover() -> impl Iterator<Item = &'static str> {
    HOOK_NAMES.iter().chain(FOLLOW_UP_HOOKS).copied()
}

fn git_in(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The durable `name` run with `dir` as its working directory, and `root` as `MOCK_ROOT` where given.
fn run(name: &str, dir: &Path, root: Option<&Path>) -> Output {
    let script = dir.parent().unwrap().join(format!("durable-{name}"));
    std::fs::write(&script, durable_hook(name, HOOK_VERSION)).unwrap();
    let mut cmd = std::process::Command::new("bash");
    cmd.arg(&script)
        .current_dir(dir)
        .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
        .env_remove("MOCK_ROOT")
        .env_remove("MOCKSPACE_PROBE");
    if let Some(root) = root {
        cmd.env("MOCK_ROOT", root);
    }
    let out = cmd.output().unwrap();
    let _ = std::fs::remove_file(&script);
    out
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

/// A scratch directory holding a `work` directory to run in, so the script beside it is not in it.
fn work() -> (tempfile::TempDir, std::path::PathBuf) {
    let tmp = crate::scratch::tempdir().unwrap();
    let work = tmp.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    (tmp, work)
}

/// The hook refused with the refusal's `words`. A gating hook has a `blocked: <hook>` line of its
/// own ahead of them; a follow-up hook, which git never lets block anything, prints no such line.
fn refused_by_name(name: &str, out: &Output, words: &str) {
    assert_eq!(out.status.code(), Some(1), "{name} refuses: {}", said(out));
    let err = said(out);
    let lines: Vec<&str> = err.lines().collect();
    let refusal = lines
        .iter()
        .position(|l| l.contains(words))
        .unwrap_or(usize::MAX);
    assert!(refusal != usize::MAX, "its own words stay: {err}");
    if FOLLOW_UP_HOOKS.contains(&name) {
        assert!(
            !lines
                .iter()
                .any(|l| l.to_lowercase().starts_with("blocked:")),
            "{name} blocks nothing and says no `blocked:` line: {err}"
        );
        return;
    }
    let blocked = lines
        .iter()
        .position(|l| *l == format!("blocked: {name}"))
        .unwrap_or(usize::MAX);
    assert!(blocked != usize::MAX, "{name} names itself: {err}");
    assert!(
        blocked < refusal,
        "{name} names itself before it says why: {err}"
    );
}

// Mutation: drop the `blocked:` line before the uninitialised block.
#[test]
fn an_uninitialised_block_names_its_hook() {
    for name in HOOK_NAMES {
        let (_tmp, work) = work();
        git_in(&work, &["init", "-q"]);
        std::fs::write(
            work.join("mockspace.toml"),
            "uninitialised_blocks = \"all\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(work.join("mock")).unwrap();
        std::fs::write(work.join("mock/design.md"), "one\n").unwrap();
        git_in(&work, &["add", "mock/design.md"]);

        let out = run(name, &work, None);

        refused_by_name(name, &out, "BLOCKED: mockspace is not initialised");
    }
}

// Mutation: drop the `blocked:` line before the refusal outside a repository.
#[test]
fn a_discovery_refusal_outside_a_repository_names_its_hook() {
    for name in hooks_that_discover() {
        let (_tmp, work) = work();

        let out = run(name, &work, None);

        refused_by_name(name, &out, "not inside a git repository");
    }
}

// Mutation: drop the `blocked:` line before the refusal over two configs.
#[test]
fn a_discovery_refusal_over_two_configs_names_its_hook() {
    for name in hooks_that_discover() {
        let (_tmp, work) = work();
        git_in(&work, &["init", "-q"]);
        std::fs::write(work.join("mockspace.toml"), "").unwrap();
        std::fs::create_dir_all(work.join("member")).unwrap();
        std::fs::write(work.join("member/mockspace.toml"), "").unwrap();

        let out = run(name, &work, Some(&work));

        refused_by_name(name, &out, "more than one mockspace.toml");
    }
}

// Mutation: drop the `blocked:` line before the refusal of the chain tail.
#[test]
fn a_chain_that_cannot_find_the_git_directory_names_its_hook() {
    for name in hooks_that_discover() {
        let (_tmp, work) = work();

        // a root that is no repository and holds no config: the pass that hands over cannot find
        // the repository's own hooks
        let out = run(name, &work, Some(&work));

        refused_by_name(name, &out, "cannot find the repository's git directory");
    }
}

#[test]
fn a_pass_prints_no_blocked_line() {
    // control: a repository the gate governs nothing of passes, and says nothing
    for name in hooks_that_discover() {
        let (_tmp, work) = work();
        git_in(&work, &["init", "-q"]);

        let out = run(name, &work, None);

        assert_eq!(out.status.code(), Some(0), "{name} passes: {}", said(&out));
        assert!(
            !said(&out).to_lowercase().contains("blocked"),
            "{name} says nothing of a block: {}",
            said(&out)
        );
    }
}
