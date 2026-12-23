//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[test]
fn the_hook_delegates_before_it_blocks() {
    let h = durable_hook("pre-commit", 3);
    let delegate = h.find("$generated\" \"$@\"").expect("a delegation");
    let block = h.find("BLOCKED:").expect("a block");
    assert!(
        delegate < block,
        "delegation must be attempted before blocking, or an initialised repo would be blocked"
    );
}

#[test]
fn the_hook_carries_no_policy() {
    // Machine-global: one body serves every repo, so it cannot hold per-repo
    // policy. Any attribution or lint rule here would contradict the
    // configured one.
    for name in HOOK_NAMES {
        let h = durable_hook(name, 3);
        assert!(!h.to_lowercase().contains("co-authored-by"), "{name}");
        assert!(!h.contains("--lint-only"), "{name}");
    }
}

#[test]
#[ignore = "catalogue: a clean merge runs pre-merge-commit, which is not \
            installed, so its staged source and doc templates reach a commit \
            in any phase. Closing it needs a reader that does not depend on \
            MERGE_HEAD, which is unset at that point."]
fn a_clean_merge_is_gated_too() {
    // Measured on git 2.55: a merge that resolves without conflict never
    // runs `pre-commit`. It runs `pre-merge-commit`, which nothing here
    // writes, so every phase gate is silent for that commit. A conflicted
    // merge finished with `git commit` does run `pre-commit`, which is why
    // the hole shows up only sometimes and why it was not noticed while
    // the merge filter was being built for the conflicted case.
    //
    // The assertion is what closing it looks like, not what today does.
    assert!(
        HOOK_NAMES.contains(&"pre-merge-commit"),
        "a clean merge reaches a commit with no gate run against it"
    );
}

#[test]
fn a_non_project_hands_over_to_the_repositorys_own_hook() {
    // Every pass ends in the repository's own hook rather than a bare exit:
    // the two passes the gate takes itself, and never the block. The
    // delegation to the generated hook is not a chain site, since that hook
    // chains at its own tail and a second run would be a double.
    for name in HOOK_NAMES {
        let h = durable_hook(name, 3);
        assert!(
            h.contains(r#"[ -z "$cfg" ] && ms_chain "$@""#),
            "{name}: a non-project chains"
        );
        assert!(
            h.contains(r#"[ -z "$surface" ] && ms_chain "$@""#),
            "{name}: outside the surface chains"
        );
        assert!(
            !h.contains(r#"[ -z "$cfg" ] && exit 0"#),
            "{name}: the bare exit is gone"
        );
        assert!(
            h.contains(&format!(r#"own="$gitdir/hooks/{name}""#)),
            "{name}: its own event"
        );
        let define = h.find("ms_chain() {").expect("the chain is defined");
        let first_use = h.find(r#"ms_chain "$@""#).expect("the chain is used");
        assert!(
            define < first_use,
            "{name}: defined before the discovery that calls it"
        );
        // every block ends in its exit before anything could chain
        let mut blocks = 0;
        for (at, _) in h.match_indices("BLOCKED:") {
            blocks += 1;
            let rest = &h[at ..];
            let exit = rest.find("exit 1").expect("a block exits");
            assert!(
                rest[.. exit].find("ms_chain").is_none(),
                "{name}: a block never chains"
            );
        }
        assert!(blocks >= 1, "{name}: it blocks somewhere");
        // the common git dir: never the hooks path, which would point back
        // here, and never the worktree's own git dir, which has no hooks
        assert!(h.contains("rev-parse --git-common-dir"), "{name}");
        assert!(!h.contains("--git-path hooks"), "{name}");
        assert!(!h.contains("rev-parse --git-dir"), "{name}");
        // and a git that cannot answer fails the hook closed, out loud
        assert!(
            h.contains("cannot find the repository's git directory"),
            "{name}"
        );
        assert!(
            !h.contains("--git-common-dir 2>/dev/null"),
            "{name}: stderr is kept"
        );
    }
}

#[test]
fn only_pre_push_captures_and_replays_stdin() {
    // git hands pre-push its refs on stdin; the others get none, and reading
    // stdin they will never receive would hang the hook. Both the delegate
    // and the repository's own hook get the refs back.
    let pp = durable_hook("pre-push", 3);
    assert!(pp.contains("PREPUSH_STDIN=$(cat)"));
    assert!(pp.contains(r#"printf '%s\n' "$PREPUSH_STDIN" | "$generated""#));
    assert!(pp.contains(r#"printf '%s\n' "$PREPUSH_STDIN" | "$own" "$@""#));
    for other in ["pre-commit", "commit-msg"] {
        let h = durable_hook(other, 3);
        assert!(!h.contains("$(cat)"), "{other}");
        assert!(
            h.contains(r#"    "$own" "$@""#),
            "{other}: the chain takes no stdin"
        );
    }
}

#[test]
fn every_hook_is_valid_bash() {
    // A syntax error fails open: the hook errors, git proceeds, nothing is
    // gated, and it still looks installed.
    for name in HOOK_NAMES {
        let h = durable_hook(name, 3);
        let f = crate::scratch::held().join("hook.sh");
        std::fs::write(&f, &h).unwrap();
        let out = std::process::Command::new("bash")
            .arg("-n")
            .arg(&f)
            .output()
            .unwrap();
        let _ = std::fs::remove_file(&f);
        assert!(
            out.status.success(),
            "bash -n rejected the durable {name}:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn the_version_keys_the_directory() {
    let a = durable_hooks_dir_from(None, Some("/h".into()), 2).unwrap();
    let b = durable_hooks_dir_from(None, Some("/h".into()), 3).unwrap();
    assert_ne!(a, b, "versions must not share a directory");
    assert!(b.ends_with("hooks-v3"));
}

#[test]
fn xdg_wins_over_home_but_only_when_set() {
    assert_eq!(
        durable_hooks_dir_from(Some("/x".into()), Some("/h".into()), 3).unwrap(),
        PathBuf::from("/x/mockspace/hooks-v3")
    );
    // an empty XDG value is not a setting
    assert_eq!(
        durable_hooks_dir_from(Some("".into()), Some("/h".into()), 3).unwrap(),
        PathBuf::from("/h/.config/mockspace/hooks-v3")
    );
    assert_eq!(durable_hooks_dir_from(None, None, 3), None);
}

#[test]
fn installing_twice_writes_once() {
    let dir = crate::scratch::held();
    let _ = std::fs::remove_dir_all(&dir);
    let first = install_durable_hooks(&dir, 3);
    let second = install_durable_hooks(&dir, 3);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        first.len(),
        HOOK_NAMES.len() + FOLLOW_UP_HOOKS.len() + CHAIN_HOOKS.len(),
        "first run writes every hook"
    );
    assert!(second.is_empty(), "second run rewrites nothing: {second:?}");
}

#[test]
fn install_durable_hooks_leaves_a_file_it_did_not_write() {
    let dir = crate::scratch::tempdir().unwrap();
    let own = dir.path().join("pre-commit");
    std::fs::write(&own, "#!/bin/sh\necho somebody else's\n").unwrap();

    let actions = install_durable_hooks(dir.path(), 3);

    assert_eq!(
        std::fs::read_to_string(&own).unwrap(),
        "#!/bin/sh\necho somebody else's\n",
        "a file with no marker is not ours to write over"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.contains("pre-commit") && a.contains("left as it is")),
        "and it is said: {actions:?}"
    );
    // control: the hooks around it are written, and a file of ours is rewritten
    assert!(dir.path().join("pre-push").is_file());
    let stale = dir.path().join("pre-push");
    std::fs::write(
        &stale,
        format!("#!/bin/sh\n{MANAGED_MARKER} v2 fp:0000000000000000\n"),
    )
    .unwrap();
    install_durable_hooks(dir.path(), 3);
    assert!(
        std::fs::read_to_string(&stale)
            .unwrap()
            .contains("durable gate (pre-push)")
    );
}

/// Runs the discovery text over `root` and prints what it resolved, or `chained` where the
/// repository governed nothing and `ms_chain` ran, or what it refused with.
fn discovered(root: &std::path::Path) -> String {
    let script = format!(
        "ms_blocked() {{ :; }}\nms_chain() {{ echo chained; exit 0; }}\n{DISCOVERY}\necho \"cfg=${{cfg#\"$root\"/}}\"\n"
    );
    let file = root.join("discover.sh");
    std::fs::write(&file, script).unwrap();
    let out = std::process::Command::new("bash")
        .arg(&file)
        .env("MOCK_ROOT", root)
        .current_dir(root)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&file);
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string()
}

// Mutation: drop the line that passes over a subdirectory holding a `.git`; a repository's own
// policy then governs the repository around it.
#[test]
fn discovery_stops_at_a_nested_repository() {
    let tmp = crate::scratch::tempdir().unwrap();
    let root = tmp.path();
    let nested = root.join("member");
    std::fs::create_dir_all(nested.join(".git")).unwrap();
    std::fs::write(nested.join("mockspace.toml"), "").unwrap();
    assert_eq!(
        discovered(root),
        "chained",
        "a repository below the root governs nothing here"
    );

    // and beside the root's own config it is not a second one
    std::fs::write(root.join("mockspace.toml"), "").unwrap();
    assert_eq!(discovered(root), "cfg=mockspace.toml");

    // control: a plain subdirectory with a config is still found where the root has none
    std::fs::remove_file(root.join("mockspace.toml")).unwrap();
    std::fs::remove_dir_all(nested.join(".git")).unwrap();
    assert_eq!(discovered(root), "cfg=member/mockspace.toml");
}

// Mutation: drop the line that passes over a subdirectory holding a `.git`, in the form a submodule
// and a linked worktree have, a file.
#[test]
fn discovery_stops_at_a_nested_repository_whose_git_is_a_file() {
    let tmp = crate::scratch::tempdir().unwrap();
    let root = tmp.path();
    let nested = root.join("linked");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join(".git"), "gitdir: ../elsewhere\n").unwrap();
    std::fs::write(nested.join("mockspace.toml"), "").unwrap();
    assert_eq!(
        discovered(root),
        "chained",
        "a repository below the root governs nothing here"
    );

    // control: the same directory without the file is a plain subdirectory, and its config is found
    std::fs::remove_file(nested.join(".git")).unwrap();
    assert_eq!(discovered(root), "cfg=linked/mockspace.toml");
}

#[test]
fn install_durable_hooks_says_a_file_it_could_not_read() {
    let dir = crate::scratch::tempdir().unwrap();
    // a directory where a hook's file belongs cannot be read as one
    std::fs::create_dir_all(dir.path().join("pre-commit")).unwrap();

    let actions = install_durable_hooks(dir.path(), 3);

    assert!(
        actions.iter().any(|a| {
            a.contains("could not read") && a.contains("pre-commit") && a.contains("left as it is")
        }),
        "it is said: {actions:?}"
    );
    assert!(dir.path().join("pre-commit").is_dir(), "and left as it is");
    // control: the hooks beside it are written
    assert!(dir.path().join("pre-push").is_file());
}

#[test]
fn the_fingerprint_changes_with_the_content() {
    assert_ne!(fingerprint("a"), fingerprint("b"));
    assert_eq!(fingerprint("same"), fingerprint("same"));
}
