//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the immutability lint reads out of a diff, and what it refuses by status and phase.

use super::{Held, collect_non_additions};

#[test]
fn pure_addition_skipped() {
    let mut out = Vec::new();
    collect_non_additions(
        "A\tdesign_rounds/202605241200_changelist.doc.lock.md\n",
        Held::Staged,
        &mut out,
    );
    assert!(
        out.is_empty(),
        "added file should not appear in modified-list"
    );
}

#[test]
fn modification_included() {
    let mut out = Vec::new();
    collect_non_additions("M\tdesign_rounds/foo.doc.lock.md\n", Held::Staged, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].file, "design_rounds/foo.doc.lock.md");
}

#[test]
fn rename_uses_new_path() {
    // a rename that is NOT the lock/deprecate status-suffix transition is a
    // real modification of a frozen changelist, collected under its new path.
    let mut out = Vec::new();
    collect_non_additions(
        "R100\tdesign_rounds/foo.doc.md\tdesign_rounds/bar.doc.md\n",
        Held::Staged,
        &mut out,
    );
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].file, "design_rounds/bar.doc.md");
}

/// Every ordered pair of the three statuses, for both kinds of changelist, so no direction is
/// left unnamed. A transition the subcommands perform is allowed; every other
/// pair is a modification of a frozen changelist and is collected.
///
/// Reading the table: the four allowed rows are `lock`, `deprecate`,
/// `unlock`, and `unlock` composed with `deprecate` in one staged diff.
/// The three rows out of deprecated are the ones that matter, because a
/// deprecated changelist is frozen forever and resurrecting it must not
/// pass as a lifecycle move.
#[test]
fn every_status_transition_is_classified_for_both_kinds() {
    // The deprecated changelists are every number a name spells: the first, with none, and
    // two numbered ones. A transition into one is allowed whatever its number.
    const SUFFIXES: [&str; 5] = ["", ".lock", ".deprecated", ".deprecated.2", ".deprecated.17"];
    // (old_index, new_index) -> allowed
    const ALLOWED: [[bool; 5]; 5] = [
        //  ->active  ->lock  ->deprecated x3
        [false, true, true, true, true],     // from active
        [false, false, true, true, true],    // from locked
        [false, false, false, false, false], // from deprecated
        [false, false, false, false, false], // from deprecated.2
        [false, false, false, false, false], // from deprecated.17
    ];

    for kind in ["doc", "src"] {
        for (oi, old_suffix) in SUFFIXES.iter().enumerate() {
            for (ni, new_suffix) in SUFFIXES.iter().enumerate() {
                let old = format!("design_rounds/202603071430_changelist.{kind}{old_suffix}.md");
                let new = format!("design_rounds/202603071430_changelist.{kind}{new_suffix}.md");
                let mut out = Vec::new();
                collect_non_additions(&format!("R100\t{old}\t{new}\n"), Held::Staged, &mut out);
                if ALLOWED[oi][ni] {
                    assert!(
                        out.is_empty(),
                        "{old} -> {new} is a lifecycle transition and must not be \
                         reported as a modification",
                    );
                } else {
                    assert_eq!(
                        out.len(),
                        1,
                        "{old} -> {new} is not a lifecycle transition and must be \
                         reported",
                    );
                }
            }
        }
    }
}

/// A stem rename carrying a status suffix change at the same time is still
/// a rename of the changelist, not a transition of it.
#[test]
fn stem_rename_with_status_change_is_reported() {
    let mut out = Vec::new();
    collect_non_additions(
        "R100\tdesign_rounds/202603071430_changelist.doc.md\t\
         design_rounds/202603071431_changelist.doc.lock.md\n",
        Held::Staged,
        &mut out,
    );
    assert_eq!(out.len(), 1);
    assert_eq!(
        out[0].file,
        "design_rounds/202603071431_changelist.doc.lock.md"
    );
}

/// A rename that changes the kind, or moves the file to another directory, along with the
/// status is no transition either.
#[test]
fn kind_or_directory_rename_with_status_change_is_reported() {
    for (old, new) in [
        (
            "design_rounds/202603071430_changelist.doc.md",
            "design_rounds/202603071430_changelist.src.lock.md",
        ),
        (
            "design_rounds/202603071430_changelist.doc.md",
            "elsewhere/202603071430_changelist.doc.lock.md",
        ),
    ] {
        let mut out = Vec::new();
        collect_non_additions(&format!("R100\t{old}\t{new}\n"), Held::Staged, &mut out);
        assert_eq!(out.len(), 1, "{old} -> {new}");
    }
}

/// Below full similarity the content changed, so it is an edit wearing a
/// transition's filename.
#[test]
fn partial_similarity_rename_is_reported() {
    let mut out = Vec::new();
    collect_non_additions(
        "R087\tdesign_rounds/202603071430_changelist.doc.md\t\
         design_rounds/202603071430_changelist.doc.lock.md\n",
        Held::Staged,
        &mut out,
    );
    assert_eq!(out.len(), 1);
    assert_eq!(
        out[0].file,
        "design_rounds/202603071430_changelist.doc.lock.md"
    );
}

/// The whole table of `check_changelist_edit`: both kinds of changelist, the three statuses and
/// the five phases, each cell asked for its verdict and the sentence that says why. A locked or
/// deprecated changelist is refused in every phase; an active one is editable only in the one
/// phase that is its own, DOC for a doc changelist and IMPL for a src changelist.
#[test]
fn the_immutability_lint_refuses_each_edit_by_phase_and_status() {
    use super::{ChangelistName, ClKind, ClStatus, ParsedChangelist, Phase, check_changelist_edit};
    use crate::changelist_helpers::DeprecationNo;

    let phases = [Phase::Topic, Phase::Doc, Phase::SrcPlan, Phase::Src, Phase::Done];
    let numbered = ClStatus::Deprecated(DeprecationNo::new(3).unwrap());
    for kind in [ClKind::Doc, ClKind::Src] {
        for status in [ClStatus::Active, ClStatus::Locked, ClStatus::FIRST_DEPRECATED, numbered] {
            for phase in phases {
                let cl = ParsedChangelist::from(
                    ChangelistName::new("202612110755", kind, status).unwrap(),
                );
                let cell = format!("{kind:?} {status:?} in {}", phase.label());
                let verdict = check_changelist_edit(&cl, phase);
                match (status, kind) {
                    (ClStatus::Locked, _) => {
                        let said = verdict.unwrap_or_else(|| panic!("{cell} is allowed"));
                        assert!(
                            said.contains("it is locked and frozen forever"),
                            "{cell}: {said}"
                        );
                    },
                    (ClStatus::Deprecated(_), _) => {
                        let said = verdict.unwrap_or_else(|| panic!("{cell} is allowed"));
                        assert!(
                            said.contains("it is deprecated and frozen forever"),
                            "{cell}: {said}"
                        );
                    },
                    (ClStatus::Active, ClKind::Doc) if phase == Phase::Doc => {
                        assert_eq!(verdict, None, "{cell}");
                    },
                    (ClStatus::Active, ClKind::Src) if phase == Phase::Src => {
                        assert_eq!(verdict, None, "{cell}");
                    },
                    (ClStatus::Active, ClKind::Doc) => {
                        let said = verdict.unwrap_or_else(|| panic!("{cell} is allowed"));
                        assert!(
                            said.contains(&format!("in phase {}", phase.label())),
                            "{cell}: {said}"
                        );
                        assert!(
                            said.contains("only editable in DOC phase"),
                            "{cell}: {said}"
                        );
                    },
                    (ClStatus::Active, ClKind::Src) => {
                        let said = verdict.unwrap_or_else(|| panic!("{cell} is allowed"));
                        assert!(
                            said.contains(&format!("in phase {}", phase.label())),
                            "{cell}: {said}"
                        );
                        assert!(
                            said.contains("only editable in IMPL phase"),
                            "{cell}: {said}"
                        );
                    },
                }
            }
        }
    }
}

#[test]
fn deletion_included() {
    let mut out = Vec::new();
    collect_non_additions("D\tdesign_rounds/foo.doc.md\n", Held::Staged, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].file, "design_rounds/foo.doc.md");
}

#[test]
fn mixed_input_filters_only_additions() {
    let mut out = Vec::new();
    collect_non_additions(
        "A\tdesign_rounds/new.doc.lock.md\nM\tdesign_rounds/existing.doc.md\n",
        Held::Staged,
        &mut out,
    );
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].file, "design_rounds/existing.doc.md");
}

/// A merge in flight over a changelist both sides edited on the same line.
mod in_a_merge {
    use std::path::Path;
    use std::process::Command;

    use super::super::{Change, Held, Modified, get_modified_in_design_rounds};

    const CL: &str = "design_rounds/r.doc.md";

    fn git(dir: &Path, args: &[&str]) -> bool {
        Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"))
            .status
            .success()
    }

    pub(super) fn must(dir: &Path, args: &[&str]) {
        assert!(git(dir, args), "git {args:?} failed");
    }

    fn write(mock: &Path, body: &str) {
        std::fs::create_dir_all(mock.join("design_rounds")).unwrap();
        std::fs::write(mock.join(CL), body).unwrap();
    }

    /// The mock directory of a repo mid-merge, the changelist conflicted.
    fn conflicted() -> (tempfile::TempDir, std::path::PathBuf) {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        let mock = root.join("mock");
        must(root, &["init", "-q", "-b", "trunk"]);
        must(root, &["config", "user.email", "t@example.com"]);
        must(root, &["config", "user.name", "t"]);
        must(root, &["config", "commit.gpgsign", "false"]);
        write(&mock, "one\ntwo\nthree\n");
        must(root, &["add", "-A"]);
        must(root, &["commit", "-q", "-m", "base"]);
        must(root, &["switch", "-q", "-c", "feature"]);
        write(&mock, "one\nBRANCH\nthree\n");
        must(root, &["commit", "-q", "-am", "branch"]);
        must(root, &["switch", "-q", "trunk"]);
        write(&mock, "one\nTRUNK\nthree\n");
        must(root, &["commit", "-q", "-am", "trunk"]);
        must(root, &["switch", "-q", "feature"]);
        assert!(
            !git(root, &["merge", "--no-commit", "--no-ff", "trunk"]),
            "the fixture was meant to conflict"
        );
        (tmp, mock)
    }

    #[test]
    fn a_changelist_recombined_from_both_sides_in_a_merge_is_not_reported() {
        let (_tmp, mock) = conflicted();
        write(&mock, "one\nBRANCH\nTRUNK\nthree\n");
        must(&mock, &["add", CL]);
        assert!(
            get_modified_in_design_rounds(&crate::Reading::new(&mock).view(), &mock).is_empty()
        );
    }

    #[test]
    fn a_changelist_with_a_line_smuggled_into_a_merge_is_reported() {
        let (_tmp, mock) = conflicted();
        write(&mock, "one\nBRANCH\nTRUNK\nSMUGGLED\nthree\n");
        must(&mock, &["add", CL]);
        let files = get_modified_in_design_rounds(&crate::Reading::new(&mock).view(), &mock);
        assert_eq!(files, vec![Modified {
            file:   CL.to_string(),
            change: Change::Edited(Held::Staged),
        }]);
    }

    #[test]
    fn the_same_edit_with_no_merge_in_flight_is_reported() {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let (root, mock) = (tmp.path(), tmp.path().join("mock"));
        must(root, &["init", "-q", "-b", "trunk"]);
        must(root, &["config", "user.email", "t@example.com"]);
        must(root, &["config", "user.name", "t"]);
        must(root, &["config", "commit.gpgsign", "false"]);
        write(&mock, "one\ntwo\n");
        must(root, &["add", "-A"]);
        must(root, &["commit", "-q", "-m", "base"]);
        write(&mock, "one\ntwo\nthree\n");
        must(&mock, &["add", CL]);
        assert_eq!(
            get_modified_in_design_rounds(&crate::Reading::new(&mock).view(), &mock).len(),
            1
        );
    }
}

/// A rename that makes a locked or deprecated changelist active again, read from a repository.
mod a_rename_back_to_active {
    use super::super::{
        Change,
        ClKind,
        Held,
        Phase,
        check_changelist_edit,
        get_modified_in_design_rounds,
        refusal,
    };
    use super::in_a_merge::must;

    /// A locked changelist renamed to active is refused, and so is a deprecated one, bare or
    /// numbered: a frozen changelist renamed to active is no transition. The entry carries what
    /// the rename was, so no phase admits it, the phase where an active changelist of its kind is
    /// editable included, DOC for a doc changelist and IMPL for a src changelist, where only the
    /// mark refuses. The three names a frozen changelist has are each renamed.
    #[test]
    fn a_locked_changelist_renamed_to_active_is_refused() {
        let cases = [(ClKind::Doc, "doc", Phase::Doc), (ClKind::Src, "src", Phase::Src)];
        for (kind, word, phase) in cases {
            for frozen in [".lock", ".deprecated", ".deprecated.2"] {
                let tmp = mockspace_manifest::scratch::tempdir().unwrap();
                let (root, mock) = (tmp.path(), tmp.path().join("mock"));
                must(root, &["init", "-q", "-b", "trunk"]);
                must(root, &["config", "user.email", "t@example.com"]);
                must(root, &["config", "user.name", "t"]);
                must(root, &["config", "commit.gpgsign", "false"]);
                let from = format!("design_rounds/202603071430_changelist.{word}{frozen}.md");
                let to = format!("design_rounds/202603071430_changelist.{word}.md");
                std::fs::create_dir_all(mock.join("design_rounds")).unwrap();
                std::fs::write(mock.join(&from), "# a changelist: x\n\nwhat it says\n").unwrap();
                must(root, &["add", "-A"]);
                must(root, &["commit", "-q", "-m", "base"]);
                must(&mock, &["mv", &from, &to]);
                let cell = format!("{word}{frozen} in {}", phase.label());

                let files =
                    get_modified_in_design_rounds(&crate::Reading::new(&mock).view(), &mock);
                assert_eq!(files.len(), 1, "{cell}: {files:?}");
                assert_eq!(files[0].file, to, "{cell}");
                assert_eq!(
                    files[0].change,
                    Change::RenamedFromFrozen(Held::Staged),
                    "{cell}"
                );
                let cl = crate::changelist_helpers::parse_changelist(
                    to.strip_prefix("design_rounds/").unwrap(),
                )
                .unwrap();
                assert_eq!(cl.name().kind(), kind);
                assert!(
                    check_changelist_edit(&cl, phase).is_none(),
                    "{cell}: an active changelist of its kind is editable here, so the mark is what refuses this one"
                );
                let said = refusal(&cl, phase, files[0].change).expect("refused");
                assert!(said.contains("cannot be active again"), "{cell}: {said}");
            }
        }
    }
}

/// The removal a refusal advises for a changelist unlocked beside the lock of its kind: the text
/// copied aside, then `rm` where the file is untracked, `git rm` and a commit of the removal where
/// it is tracked. The lints that gate a commit of the round, run over the tree as that commit
/// would find it, refuse the changelist beside the lock and hold nothing against its removal.
mod the_removal_of_a_changelist_beside_its_lock {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::super::ChangelistImmutability;
    use super::in_a_merge::must;
    use crate::changelist_doc_gate::ChangelistDocGate;
    use crate::changelist_lock::ChangelistLock;
    use crate::changelist_required::ChangelistRequired;
    use crate::changelist_seal::ChangelistSeal;
    use crate::{Lint, RepoLint};

    const LOCK: &str = "design_rounds/202612120900_changelist.doc.lock.md";
    const STRAY: &str = "design_rounds/202612120901_changelist.doc.md";

    /// What each of the lints that gate the round says over the repository at `root`, one line per
    /// finding.
    fn the_gate_says(root: &Path) -> Vec<String> {
        let crates = BTreeSet::new();
        let lints: [(&str, &dyn RepoLint); 5] = [
            (ChangelistSeal.name(), &ChangelistSeal),
            (ChangelistImmutability.name(), &ChangelistImmutability),
            (ChangelistRequired.name(), &ChangelistRequired),
            (ChangelistDocGate.name(), &ChangelistDocGate),
            (ChangelistLock.name(), &ChangelistLock),
        ];
        lints
            .into_iter()
            .flat_map(|(name, lint)| {
                crate::testkit::check_repo(lint, crate::RepoInput {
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
                .map(move |finding| format!("{name}: {}", finding.message))
            })
            .collect()
    }

    #[test]
    fn the_gate_refuses_the_changelist_beside_the_lock_and_holds_nothing_against_its_removal() {
        for how in ["untracked", "tracked", "tracked and edited"] {
            let tmp = mockspace_manifest::scratch::tempdir().unwrap();
            let root = tmp.path();
            must(root, &["init", "-q", "-b", "trunk"]);
            must(root, &["config", "user.email", "t@example.com"]);
            must(root, &["config", "user.name", "t"]);
            must(root, &["config", "commit.gpgsign", "false"]);
            std::fs::create_dir_all(root.join("design_rounds")).unwrap();
            std::fs::write(root.join("mockspace.toml"), "").unwrap();
            std::fs::write(
                root.join(LOCK),
                "# doc changelist: the design\n\nwhat it says\n",
            )
            .unwrap();
            if how != "untracked" {
                std::fs::write(root.join(STRAY), "# doc changelist: first\n\nold\n").unwrap();
            }
            must(root, &["add", "-A"]);
            must(root, &["commit", "-q", "-m", "seed"]);
            if how != "tracked" {
                std::fs::write(
                    root.join(STRAY),
                    "# doc changelist: the corrected design\n\nnew\n",
                )
                .unwrap();
            }

            let beside = the_gate_says(root);
            assert!(
                beside
                    .iter()
                    .any(|said| said.starts_with("changelist-seal:")),
                "{how}: the seal refuses the changelist beside its lock: {beside:?}"
            );

            if how == "untracked" {
                std::fs::remove_file(root.join(STRAY)).unwrap();
            } else {
                must(root, &["rm", "-q", "-f", STRAY]);
            }
            assert_eq!(
                the_gate_says(root),
                Vec::<String>::new(),
                "{how}: the removal"
            );
        }
    }
}
