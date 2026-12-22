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

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
