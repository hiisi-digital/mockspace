//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the immutability lint says of a changelist whose deletion is staged.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::ChangelistImmutability;

const LOCK: &str = "design_rounds/202612120900_changelist.doc.lock.md";
const DEPRECATED: &str = "design_rounds/202612120900_changelist.src.deprecated.md";
const STRAY: &str = "design_rounds/202612120901_changelist.doc.md";

fn must(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(status.success(), "git {args:?} failed");
}

/// What the lint says over a repository that holds the changelists of the round, committed, and
/// has `deleted` removed from it, the removal staged.
fn the_lint_says_after_deleting(deleted: &str) -> Vec<String> {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    must(root, &["init", "-q", "-b", "trunk"]);
    must(root, &["config", "user.email", "t@example.com"]);
    must(root, &["config", "user.name", "t"]);
    must(root, &["config", "commit.gpgsign", "false"]);
    std::fs::create_dir_all(root.join("design_rounds")).unwrap();
    std::fs::write(root.join("mockspace.toml"), "").unwrap();
    for file in [LOCK, DEPRECATED, STRAY] {
        std::fs::write(root.join(file), "# a changelist: x\n\nwhat it says\n").unwrap();
    }
    must(root, &["add", "-A"]);
    must(root, &["commit", "-q", "-m", "seed"]);
    must(root, &["rm", "-q", deleted]);

    let crates = BTreeSet::new();
    crate::testkit::check_repo(&ChangelistImmutability, crate::RepoInput {
        mock_dir:    root,
        repo_root:   root,
        all_crates:  &crates,
        src_dirs:    &[],
        invocation:  None,
        canon_paths: &[],
        open_panels: &[],
        ref_files:   &crate::src_layout::NO_REF_FILES,
        registry:    &Default::default(),
    })
    .into_iter()
    .map(|finding| finding.message)
    .collect()
}

/// A locked changelist and a deprecated one are frozen forever, so deleting either is refused; the
/// removal of an active changelist that sits beside the lock of its kind is the way out the
/// refusal at the lock advises, and is not.
#[test]
#[ignore = "catalogue: a staged deletion of a locked or a deprecated changelist is not refused, \
            since the lint walks only the changelists still in the directory"]
fn a_staged_deletion_of_a_locked_or_a_deprecated_changelist_is_refused() {
    let mut wrong = Vec::new();
    for (deleted, refused) in [(LOCK, true), (DEPRECATED, true), (STRAY, false)] {
        let said = the_lint_says_after_deleting(deleted);
        if refused && said.is_empty() {
            wrong.push(format!("deleting {deleted} was not refused"));
        }
        if !refused && !said.is_empty() {
            wrong.push(format!("deleting {deleted} was refused: {said:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
