//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::is_ours;

#[test]
fn the_paths_this_gate_writes_are_recognised() {
    // The positive control. Without it the predicate could be `false`
    // always, every assertion below would pass, and activate would refuse to
    // take over its own hooks path on the second run.
    assert!(is_ours("mock/target/hooks"));
    assert!(is_ours("/home/x/.config/mockspace/hooks"));
    assert!(is_ours("some/deep/mock/target/hooks"));
    assert!(
        is_ours("mock/target/hooks/"),
        "a trailing slash is the same path"
    );
}

#[test]
fn another_tools_hooks_path_is_left_alone() {
    for other in [".husky", ".githooks", "hooks", "/opt/lefthook/hooks", ".git/hooks"] {
        assert!(!is_ours(other), "{other} is not ours and must not be taken");
    }
}

#[test]
fn the_substring_alone_no_longer_claims_a_path() {
    // The defect this narrowing exists for. `contains("target/hooks")` took
    // every one of these, because the characters appear somewhere in each.
    for near in [
        "target/hooks-of-another-tool",
        "build/target/hooks/../elsewhere",
        "vendor/target/hooksmith",
        "/etc/target/hooks.d",
    ] {
        assert!(
            !is_ours(near),
            "{near} merely contains the substring and is not a path we write"
        );
    }
}

#[test]
fn a_shook_directory_under_a_clone_named_mockspace_is_not_the_gates() {
    // The word in the clone's own directory claimed the dispatcher's directory, and the
    // launcher then moved the key away from it on every call.
    assert!(!is_ours("/home/user/mockspace/.git/shook/hooks"));
    assert!(!is_ours("/srv/mockspace.git/shook/hooks/"));
}

#[test]
fn a_foreign_path_under_a_directory_named_mockspace_is_not_ours() {
    for other in [
        "/home/user/mockspace/.husky",
        "/home/user/mockspace/tools/githooks",
        "/home/user/mockspace-fork/.githooks",
    ] {
        assert!(!is_ours(other), "{other} only sits in a directory of that name");
    }
    // control: the durable directory itself, in either spelling of the config home
    assert!(is_ours("/home/user/.config/mockspace/hooks-v3"));
    assert!(is_ours("/x/mockspace/hooks"));
}

fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git").args(args).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn activating_where_git_shook_holds_the_key_changes_and_says_nothing() {
    let tmp = crate::scratch::tempdir().unwrap();
    let repo = tmp.path().join("mockspace");
    std::fs::create_dir_all(&repo).unwrap();
    git_in(&repo, &["init", "-q"]);
    let shook = repo.join(".git/shook/hooks");
    std::fs::create_dir_all(&shook).unwrap();
    git_in(&repo, &["config", "--local", "core.hooksPath", &shook.display().to_string()]);

    let durable = tmp.path().join("durable");
    let actions = super::activate(&repo, &durable);

    assert!(actions.is_empty(), "a run that changes nothing says nothing: {actions:?}");
    assert_eq!(
        git_in(&repo, &["config", "--local", "--get", "core.hooksPath"]),
        shook.display().to_string(),
        "the key stays where git-shook holds it"
    );
}

#[test]
fn the_heuristics_own_limit_is_pinned() {
    // Stated rather than left implicit: a foreign tool ending its path the
    // way we end ours is still claimed, and nothing in a git config value
    // can distinguish it. Written down so a later reader knows the gap was
    // measured rather than missed, and so removing it is a decision.
    assert!(
        is_ours("/opt/some-other-tool/target/hooks"),
        "documented limit: a foreign path ending like ours is indistinguishable"
    );
}
