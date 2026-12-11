//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Cross-crate lint: block edits to frozen changelists.
//!
//! Frozen changelists cannot be modified:
//! - Locked doc CLs are frozen forever.
//! - Locked src CLs are frozen forever.
//! - Deprecated CLs are frozen forever.
//! - Active doc CL is editable only in DOC phase.
//! - Active src CL is editable only in IMPL phase.
//!
//! Detection: find all changelists in `design_rounds/`, check if any
//! appear in staged or unstaged changes, and validate against the
//! current phase.
//!
//! Severity: Error (blocks commit and push).

use std::path::Path;

use crate::changelist_helpers::{self, ChangelistName, ClKind, ClStatus, ParsedChangelist, Phase};
use crate::src_layout::run_git;
use crate::{Lint, LintError, RepoContext, RepoLint, Severity};

const LINT_NAME: &str = "changelist-immutability";

pub struct ChangelistImmutability;

impl Lint for ChangelistImmutability {
    fn name(&self) -> &'static str {
        LINT_NAME
    }

    /// The design-round gate. Blocking is the tool.
    fn default_severity(&self) -> Severity {
        Severity::HARD_ERROR
    }

    fn source_only(&self) -> bool {
        false
    }
}

impl RepoLint for ChangelistImmutability {
    fn check_repo(&self, ctx: &RepoContext) -> Vec<LintError> {
        // The mock dir comes straight from the context. Previously this stole a
        // `workspace_root` from `crates.first()` and returned no findings when
        // there were no crates, which silently disabled the gate in a repo whose
        // taxonomy had not been settled yet.
        let workspace_root = ctx.mock_dir;

        let design_rounds = workspace_root.join("design_rounds");
        let all_cls = changelist_helpers::find_changelists(ctx.view(), &design_rounds);
        if all_cls.is_empty() {
            return Vec::new();
        }

        let phase = changelist_helpers::current_phase(ctx.view(), &design_rounds);

        let modified = get_modified_in_design_rounds(ctx.view(), workspace_root);
        if modified.is_empty() {
            return Vec::new();
        }

        let mut errors = Vec::new();

        for cl in &all_cls {
            let cl_rel = format!("design_rounds/{}", cl.filename);

            // Is this changelist being modified?
            let source = match modified.iter().find(|(f, _)| f == &cl_rel) {
                Some((_, s)) => s.clone(),
                None => continue,
            };

            if let Some(msg) = refusal(cl, phase, &source) {
                errors.push(LintError::error(
                    "workspace".to_string(),
                    0,
                    LINT_NAME,
                    format!("changelist `{}` ({source}) {msg}", cl.filename,),
                ));
            }
        }

        errors
    }
}

/// What refuses the change an entry reports: a rename out of a locked or deprecated name, which
/// no phase admits, or else the edit of a changelist by its status and the phase.
fn refusal(cl: &ParsedChangelist, phase: Phase, source: &str) -> Option<String> {
    if source.contains(RENAMED_FROM_FROZEN) {
        return Some(
            "cannot be active again: a locked or deprecated changelist is frozen forever. \
             Deprecate the design and write the corrected one as a new changelist."
                .to_string(),
        );
    }
    check_changelist_edit(cl, phase)
}

/// Check if editing a changelist is forbidden given the current phase.
/// Returns an error message if the edit is blocked, None if allowed.
fn check_changelist_edit(cl: &ParsedChangelist, phase: Phase) -> Option<String> {
    match cl.status {
        ClStatus::Locked => {
            Some(
                "cannot be modified: it is locked and frozen forever. \
                 Use SHAME.md.tmpl to document gaps discovered during execution."
                    .to_string(),
            )
        },
        ClStatus::Deprecated(_) => {
            Some("cannot be modified: it is deprecated and frozen forever.".to_string())
        },
        ClStatus::Active => {
            match cl.kind {
                ClKind::Doc => {
                    if phase != Phase::Doc {
                        Some(format!(
                            "cannot be modified in phase {}: active doc changelists \
                             are only editable in DOC phase.",
                            phase.label(),
                        ))
                    } else {
                        None // allowed
                    }
                },
                ClKind::Src => {
                    if phase != Phase::Src {
                        Some(format!(
                            "cannot be modified in phase {}: active src changelists \
                             are only editable in IMPL phase.",
                            phase.label(),
                        ))
                    } else {
                        None // allowed
                    }
                },
            }
        },
    }
}

/// Get modified files in design_rounds/ (staged + unstaged), excluding
/// pure additions. A pure addition is the legitimate introduction of a
/// new changelist file: the file did not exist before the working
/// change, so there is nothing to protect against modification. The
/// immutability lint exists to block edits to ALREADY-LOCKED CLs, not
/// to block their initial creation.
///
/// Uses `git diff --name-status` to distinguish:
/// - `A` (added): skip; first appearance of the file
/// - `M` (modified), `R*` (renamed), `D` (deleted): include; an edit
///   to an existing CL file
fn get_modified_in_design_rounds(
    view: &crate::View<'_>,
    workspace_root: &Path,
) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();

    // Staged changes
    if let Some(output) = run_git(view, workspace_root, &[
        "diff",
        "--cached",
        "--name-status",
        "--relative",
        "--",
        "design_rounds/",
    ]) {
        collect_non_additions(&output, "staged", &mut files);
    }

    // Unstaged tracked changes
    if let Some(output) = run_git(view, workspace_root, &[
        "diff",
        "--name-status",
        "--relative",
        "--",
        "design_rounds/",
    ]) {
        collect_non_additions(&output, "unstaged", &mut files);
    }

    // A changelist a merge carried in whole or recombined from its parents is
    // not an edit of this round; `src_layout::changed_files` excuses the same
    // staged entries for the phase gates, and this walk does not go through it.
    let merge = crate::merge::Merge::detect(view, workspace_root);
    if merge.in_progress() {
        files.retain(|(file, source)| {
            source != "staged" || !merge.inherited(view, workspace_root, file)
        });
    }

    files
}

/// The directory a path sits in, and the changelist name its last segment spells.
fn split_dir(path: &str) -> Option<(&str, ChangelistName)> {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    Some((dir, ChangelistName::parse(file)?))
}

/// Whether renaming `old` to `new` is one of the lifecycle transitions the
/// mockspace subcommands perform.
///
/// The subcommands move a changelist between statuses by renaming it, leaving
/// the content untouched. Three transitions are reachable:
///
/// - `lock` renames active to locked.
/// - `deprecate` renames active to deprecated, under whatever number.
/// - `unlock` renames locked to deprecated, under whatever number.
///
/// Nothing leads out of locked or deprecated to active: a locked or deprecated
/// changelist is frozen forever, and a design that must change is deprecated
/// and the corrected one is new. A rename that would make one active again is a
/// violation and not a transition, and so is one out of deprecated.
/// The directory, the round id and the kind must be identical either way, since
/// a transition never renames the changelist itself.
fn is_status_suffix_rename(old: &str, new: &str) -> bool {
    let (Some((old_dir, old)), Some((new_dir, new))) = (split_dir(old), split_dir(new)) else {
        return false;
    };
    if old_dir != new_dir || old.id() != new.id() || old.kind() != new.kind() {
        return false;
    }
    matches!(
        (old.status(), new.status()),
        (ClStatus::Active, ClStatus::Locked)
            | (ClStatus::Active, ClStatus::Deprecated(_))
            | (ClStatus::Locked, ClStatus::Deprecated(_))
    )
}

/// What an entry says of a changelist that a rename took out of a locked or deprecated name and
/// made active: no transition does that, so no phase admits the edit that follows it.
const RENAMED_FROM_FROZEN: &str = "renamed from a frozen changelist";

/// Whether renaming `old` to `new` makes a locked or deprecated changelist active again.
fn is_frozen_made_active(old: &str, new: &str) -> bool {
    let (Some((_, old)), Some((_, new))) = (split_dir(old), split_dir(new)) else {
        return false;
    };
    new.status() == ClStatus::Active && old.status() != ClStatus::Active
}

/// Parse `git diff --name-status` output and append non-A entries.
/// Each input line is `<STATUS>\t<PATH>` (or `<R100>\t<OLD>\t<NEW>`
/// for renames). We treat `A` (and the unlikely `A100`) as pure
/// additions to skip. Renames are kept (the post-rename path).
fn collect_non_additions(output: &str, source: &str, files: &mut Vec<(String, String)>) {
    for line in output.lines() {
        let mut parts = line.splitn(3, '\t');
        let status = match parts.next() {
            Some(s) => s,
            None => continue,
        };
        if status.is_empty() {
            continue;
        }
        if status.starts_with('A') {
            // Pure addition: first appearance, nothing to protect.
            continue;
        }
        let mut how = source.to_string();
        // For modifications, take the first path field. For renames
        // (`R100\t<old>\t<new>`), git lists both; take the new path.
        let path = if status.starts_with('R') || status.starts_with('C') {
            let old = match parts.next() {
                Some(p) => p,
                None => continue,
            };
            let new = match parts.next() {
                Some(p) => p,
                None => continue,
            };
            // The lock and deprecate transitions ARE renames: `cargo mock lock`
            // moves `<cl>.md` to `<cl>.lock.md` with the content untouched. So
            // running the command produced a state this lint rejected, which
            // made the documented flow unusable. A status-suffix rename at full
            // similarity is that transition and is allowed; any other rename of
            // a frozen changelist is still a modification.
            if status == "R100" && is_status_suffix_rename(old, new) {
                continue;
            }
            if is_frozen_made_active(old, new) {
                how = format!("{source}, {RENAMED_FROM_FROZEN}");
            }
            new
        } else {
            match parts.next() {
                Some(p) => p,
                None => continue,
            }
        };
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            add_unique(files, trimmed, &how);
        }
    }
}

fn add_unique(list: &mut Vec<(String, String)>, file: &str, source: &str) {
    if !list.iter().any(|(f, _)| f == file) {
        list.push((file.to_string(), source.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::collect_non_additions;

    #[test]
    fn pure_addition_skipped() {
        let mut out = Vec::new();
        collect_non_additions(
            "A\tdesign_rounds/202605241200_changelist.doc.lock.md\n",
            "staged",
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
        collect_non_additions("M\tdesign_rounds/foo.doc.lock.md\n", "staged", &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, "design_rounds/foo.doc.lock.md");
    }

    #[test]
    fn rename_uses_new_path() {
        // a rename that is NOT the lock/deprecate status-suffix transition is a
        // real modification of a frozen changelist, collected under its new path.
        let mut out = Vec::new();
        collect_non_additions(
            "R100\tdesign_rounds/foo.doc.md\tdesign_rounds/bar.doc.md\n",
            "staged",
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, "design_rounds/bar.doc.md");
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
                    let old =
                        format!("design_rounds/202603071430_changelist.{kind}{old_suffix}.md");
                    let new =
                        format!("design_rounds/202603071430_changelist.{kind}{new_suffix}.md");
                    let mut out = Vec::new();
                    collect_non_additions(&format!("R100\t{old}\t{new}\n"), "staged", &mut out);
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
            "staged",
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(
            out[0].0,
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
            collect_non_additions(&format!("R100\t{old}\t{new}\n"), "staged", &mut out);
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
            "staged",
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(
            out[0].0,
            "design_rounds/202603071430_changelist.doc.lock.md"
        );
    }

    /// The whole table of `check_changelist_edit`: both kinds of changelist, the three statuses and
    /// the five phases, each cell asked for its verdict and the sentence that says why. A locked or
    /// deprecated changelist is refused in every phase; an active one is editable only in the one
    /// phase that is its own, DOC for a doc changelist and IMPL for a src changelist.
    #[test]
    fn the_immutability_lint_refuses_each_edit_by_phase_and_status() {
        use super::{
            ChangelistName,
            ClKind,
            ClStatus,
            ParsedChangelist,
            Phase,
            check_changelist_edit,
        };
        use crate::changelist_helpers::DeprecationNo;

        let phases = [Phase::Topic, Phase::Doc, Phase::SrcPlan, Phase::Src, Phase::Done];
        let numbered = ClStatus::Deprecated(DeprecationNo::new(3).unwrap());
        for kind in [ClKind::Doc, ClKind::Src] {
            for status in [ClStatus::Active, ClStatus::Locked, ClStatus::FIRST_DEPRECATED, numbered]
            {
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
        collect_non_additions("D\tdesign_rounds/foo.doc.md\n", "staged", &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, "design_rounds/foo.doc.md");
    }

    #[test]
    fn mixed_input_filters_only_additions() {
        let mut out = Vec::new();
        collect_non_additions(
            "A\tdesign_rounds/new.doc.lock.md\nM\tdesign_rounds/existing.doc.md\n",
            "staged",
            &mut out,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, "design_rounds/existing.doc.md");
    }

    /// A merge in flight over a changelist both sides edited on the same line.
    mod in_a_merge {
        use std::path::Path;
        use std::process::Command;

        use super::super::get_modified_in_design_rounds;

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
            assert_eq!(files, vec![(CL.to_string(), "staged".to_string())]);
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

    /// A rename that makes a locked changelist active again, read from a repository.
    mod a_rename_back_to_active {
        use super::super::get_modified_in_design_rounds;
        use super::in_a_merge::must;

        /// A locked changelist renamed to active is no transition: the entry carries what the
        /// rename was, so no phase admits it, in DOC included, where an active doc changelist is
        /// editable.
        #[test]
        fn a_locked_changelist_renamed_to_active_is_refused() {
            let tmp = mockspace_manifest::scratch::tempdir().unwrap();
            let (root, mock) = (tmp.path(), tmp.path().join("mock"));
            must(root, &["init", "-q", "-b", "trunk"]);
            must(root, &["config", "user.email", "t@example.com"]);
            must(root, &["config", "user.name", "t"]);
            must(root, &["config", "commit.gpgsign", "false"]);
            let locked = "design_rounds/202603071430_changelist.doc.lock.md";
            let active = "design_rounds/202603071430_changelist.doc.md";
            std::fs::create_dir_all(mock.join("design_rounds")).unwrap();
            std::fs::write(mock.join(locked), "# doc changelist: x\n\nwhat it says\n").unwrap();
            must(root, &["add", "-A"]);
            must(root, &["commit", "-q", "-m", "base"]);
            must(&mock, &["mv", locked, active]);
            let files = get_modified_in_design_rounds(&crate::Reading::new(&mock).view(), &mock);
            assert_eq!(files.len(), 1, "{files:?}");
            assert_eq!(files[0].0, active);
            assert!(
                files[0].1.contains(super::super::RENAMED_FROM_FROZEN),
                "{files:?}"
            );
            let cl = crate::changelist_helpers::parse_changelist(
                active.strip_prefix("design_rounds/").unwrap(),
            )
            .unwrap();
            let phase = crate::changelist_helpers::Phase::Doc;
            assert!(
                super::super::check_changelist_edit(&cl, phase).is_none(),
                "an active doc changelist is editable in DOC, so the mark is what refuses this one"
            );
            let said = super::super::refusal(&cl, phase, &files[0].1).expect("refused");
            assert!(said.contains("cannot be active again"), "{said}");
        }
    }
}
