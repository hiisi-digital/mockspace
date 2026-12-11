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

/// Where git holds a change of a changelist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Staged,
    Unstaged,
}

/// What was done to a changelist that the lint reports. A rename out of a locked or deprecated name
/// to an active one is a variant of its own: no transition does it, so no phase admits it, and the
/// verdict reads the variant and not the words of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    /// Edited, deleted, or renamed to a name no transition gives.
    Edited(Held),
    /// Renamed out of a locked or deprecated name and made active.
    RenamedFromFrozen(Held),
}

impl Change {
    fn held(self) -> Held {
        match self {
            Change::Edited(held) | Change::RenamedFromFrozen(held) => held,
        }
    }

    /// How the change is said in a finding.
    fn label(self) -> String {
        let held = match self.held() {
            Held::Staged => "staged",
            Held::Unstaged => "unstaged",
        };
        match self {
            Change::Edited(_) => held.to_string(),
            Change::RenamedFromFrozen(_) => format!("{held}, renamed from a frozen changelist"),
        }
    }
}

/// A changelist of `design_rounds/` that a change touched, by its path relative to the mock
/// directory.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Modified {
    file:   String,
    change: Change,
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
            let filename = cl.name().file_name();
            let cl_rel = format!("design_rounds/{filename}");

            // Is this changelist being modified?
            let Some(change) = modified.iter().find(|m| m.file == cl_rel).map(|m| m.change) else {
                continue;
            };

            if let Some(msg) = refusal(cl, phase, change) {
                errors.push(LintError::error(
                    "workspace".to_string(),
                    0,
                    LINT_NAME,
                    format!("changelist `{filename}` ({}) {msg}", change.label()),
                ));
            }
        }

        errors
    }
}

/// What refuses the change an entry reports: a rename out of a locked or deprecated name, which
/// no phase admits, or else the edit of a changelist by its status and the phase.
fn refusal(cl: &ParsedChangelist, phase: Phase, change: Change) -> Option<String> {
    if let Change::RenamedFromFrozen(_) = change {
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
    match cl.name().status() {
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
            match cl.name().kind() {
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
/// - `M` (modified), `R*` (renamed): include; an edit to an existing CL file
/// - `D` (deleted): collected like the others, but the lint looks up only the changelists still
///   in the directory, so a deletion is never matched and is not refused
fn get_modified_in_design_rounds(view: &crate::View<'_>, workspace_root: &Path) -> Vec<Modified> {
    let mut files: Vec<Modified> = Vec::new();

    // Staged changes
    if let Some(output) = run_git(view, workspace_root, &[
        "diff",
        "--cached",
        "--name-status",
        "--relative",
        "--",
        "design_rounds/",
    ]) {
        collect_non_additions(&output, Held::Staged, &mut files);
    }

    // Unstaged tracked changes
    if let Some(output) = run_git(view, workspace_root, &[
        "diff",
        "--name-status",
        "--relative",
        "--",
        "design_rounds/",
    ]) {
        collect_non_additions(&output, Held::Unstaged, &mut files);
    }

    // A changelist a merge carried in whole or recombined from its parents is
    // not an edit of this round; `src_layout::changed_files` excuses the same
    // staged entries for the phase gates, and this walk does not go through it.
    let merge = crate::merge::Merge::detect(view, workspace_root);
    if merge.in_progress() {
        files.retain(|m| {
            m.change.held() != Held::Staged || !merge.inherited(view, workspace_root, &m.file)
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

/// Whether renaming `old` to `new` makes a locked or deprecated changelist active again: no
/// transition does that, so no phase admits the edit that follows it.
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
fn collect_non_additions(output: &str, held: Held, files: &mut Vec<Modified>) {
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
        let mut change = Change::Edited(held);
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
                change = Change::RenamedFromFrozen(held);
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
            add_unique(files, trimmed, change);
        }
    }
}

fn add_unique(list: &mut Vec<Modified>, file: &str, change: Change) {
    if !list.iter().any(|m| m.file == file) {
        list.push(Modified {
            file: file.to_string(),
            change,
        });
    }
}

#[cfg(test)]
#[path = "changelist_immutability_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "changelist_immutability_deletion_tests.rs"]
mod deletion_tests;
