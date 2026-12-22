//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A conflict confined to generated files is not a conflict where git-shook holds the hooks either.
//!
//! git then runs git-shook's dispatcher, which carries no word of the engine and runs the hook as
//! one entry of several. The merge driver keeps a side only where that hook is certain to follow, so
//! it has to find it there. The files beside this one hold the same without git-shook.

mod common;

use common::Repo;

/// The hooks of `r` are git-shook's, and the regenerating ones are entries of it.
fn held_by_git_shook(r: &Repo) {
    let hook = r.git(&["rev-parse", "--git-path", "hooks/post-merge"]);
    assert!(
        hook.trim().ends_with("shook/hooks/post-merge"),
        "the control: {hook}"
    );
    for event in ["post-merge", "post-rewrite"] {
        assert!(
            r.root
                .join(".git/shook/entries")
                .join(event)
                .join("00-mockspace")
                .is_file(),
            "{event}"
        );
    }
}

/// The merged document holds both edits, and is what generation gives.
fn holds_both_edits(r: &Repo) {
    let doc = r.doc();
    assert!(
        doc.contains("one, edited on a") && doc.contains("five, edited on dev"),
        "{doc}"
    );
    r.generate();
    assert_eq!(r.doc(), doc, "regenerating changes nothing");
    assert_eq!(r.status(), "");
}

#[test]
fn a_merge_finishes_regenerated() {
    let r = Repo::under_git_shook();
    held_by_git_shook(&r);
    r.two_sides();
    let merged = r.git_out(&["merge", "a", "-m", "chore: merge a"]);
    assert!(merged.status.success(), "{}", Repo::failure(&merged));
    holds_both_edits(&r);
}

#[test]
fn a_rebase_finishes_regenerated() {
    let r = Repo::under_git_shook();
    held_by_git_shook(&r);
    r.two_sides();
    r.git(&["switch", "-q", "a"]);
    let rebased = r.git_out(&["rebase", "dev"]);
    assert!(rebased.status.success(), "{}", Repo::failure(&rebased));
    holds_both_edits(&r);
}

#[test]
fn a_merge_in_a_linked_worktree_finishes_regenerated() {
    let r = Repo::under_git_shook();
    held_by_git_shook(&r);
    r.two_sides();
    r.git(&["branch", "side", "dev"]);
    let wt = r.worktree("side");
    r.generate_in(&wt);
    let merged = r.git_in(&wt, &["merge", "a", "-m", "chore: merge a"]);
    assert!(merged.status.success(), "{}", Repo::failure(&merged));
    let doc = std::fs::read_to_string(wt.join("docs/ALPHA.md")).unwrap();
    assert!(
        doc.contains("one, edited on a") && doc.contains("five, edited on dev"),
        "{doc}"
    );
}

#[test]
fn a_document_no_registered_hook_would_regenerate_still_conflicts() {
    // git-shook holds the hooks and runs nothing of the engine's after a merge, so a side kept
    // would stay stale with nothing said
    let r = Repo::under_git_shook();
    held_by_git_shook(&r);
    r.two_sides();
    std::fs::remove_file(r.root.join(".git/shook/entries/post-merge/00-mockspace")).unwrap();
    let merged = r.git_out(&["merge", "a", "-m", "chore: merge a"]);
    assert!(!merged.status.success(), "{}", Repo::failure(&merged));
    assert_eq!(r.unmerged(), ["docs/ALPHA.md"]);
}

#[test]
fn a_document_a_failing_entry_ahead_of_the_hook_would_leave_stale_still_conflicts() {
    // git-shook stops at the first entry that fails, and one it kept sorts before the engine's
    // `00-Zed` sorts before it to the dispatcher, and after it in most other orders
    for kept in ["00-existing", "00-Zed"] {
        let r = Repo::under_git_shook();
        held_by_git_shook(&r);
        r.two_sides();
        let own = r.root.parent().unwrap().join("own-hook");
        common::write_executable(&own, "#!/bin/sh\nexit 1\n");
        let entries = r.root.join(".git/shook/entries/post-merge");
        std::fs::write(entries.join(kept), format!("\n{}\n", own.display())).unwrap();
        let merged = r.git_out(&["merge", "a", "-m", "chore: merge a"]);
        assert!(!merged.status.success(), "{}", Repo::failure(&merged));
        assert_eq!(r.unmerged(), ["docs/ALPHA.md"], "{kept}");
    }
}

#[test]
fn a_squash_and_a_stopped_merge_commit_the_regenerated_document() {
    let r = Repo::under_git_shook();
    held_by_git_shook(&r);
    r.two_sides();
    r.git(&["branch", "stopped", "dev"]);
    let squashed = r.git_out(&["-c", "merge.ff=true", "merge", "--squash", "a"]);
    assert!(squashed.status.success(), "{}", Repo::failure(&squashed));
    r.git(&["commit", "-q", "-m", "chore: squash a"]);
    holds_both_edits(&r);
    r.git(&["switch", "-q", "stopped"]);
    let stopped = r.git_out(&["merge", "--no-commit", "a"]);
    assert!(stopped.status.success(), "{}", Repo::failure(&stopped));
    r.git(&["commit", "-q", "-m", "chore: merge a by hand"]);
    holds_both_edits(&r);
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
