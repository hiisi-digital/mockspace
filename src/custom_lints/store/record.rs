//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a run leaves beside the generated crate, and what a later run reads back: the owner, the
//! tool names registered twice, and the stamp of last use.

use std::path::Path;
use std::time::SystemTime;

use super::{OWNER, USED};

/// Record which worktree last wrote the shared crate, and where, for the reaper. Every run records
/// it, a build cut to one tool included.
pub(crate) fn record_owner(gen_dir: &Path, mock_dir: &Path) -> Result<(), String> {
    crate::custom_lints::write_if_changed(&gen_dir.join(OWNER), &mock_dir.display().to_string())
}

/// The tool names more than one source registers, as the last whole build saw them, one per line.
const DUPLICATES: &str = "duplicate-tools";

/// Record which tool names the last whole build found registered more than once. A
/// run of one tool does not build the packs, so it cannot ask them; it reads this instead.
pub(crate) fn record_duplicates(mock_dir: &Path, names: &[String]) -> Result<(), String> {
    let local = crate::build_dir::ensure_under_target(mock_dir, &[crate::build_dir::LINT_CRATE]);
    crate::custom_lints::write_if_changed(&local.join(DUPLICATES), &names.join("\n"))
}

/// What the last whole build recorded: `None` when none has (or the file is gone), `Some(empty)` when it
/// found no duplicate.
pub(crate) fn duplicates_of(mock_dir: &Path) -> Option<Vec<String>> {
    read_record(&crate::build_dir::lint_crate_dir(mock_dir).join(DUPLICATES))
}

fn read_record(file: &Path) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(file).ok()?;
    Some(
        text.lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// The record a run of one tool reads: this worktree's own, else the newest one a sibling worktree of the
/// same clone left at the same mock directory.
///
/// A worktree made for one errand (a ticket seat, a helper's clone) has never run a whole build, and with
/// no record of its own its first run of one tool took the whole build, every lint and every tool in
/// release, which in a helper container ran past an hour. The record is the last whole build's and was
/// never tied to the revisions this run builds against, so a sibling's is the same kind of answer. A
/// collision only this worktree's own tools introduce is refused by its next whole build.
pub(crate) fn duplicates_for_run(repo_root: &Path, mock_dir: &Path) -> Option<Vec<String>> {
    if let Some(own) = duplicates_of(mock_dir) {
        return Some(own);
    }
    let rel = mock_dir.strip_prefix(repo_root).ok()?;
    let listed = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let newest = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .map(|w| crate::build_dir::lint_crate_dir(&Path::new(w).join(rel)).join(DUPLICATES))
        .filter_map(|f| Some((std::fs::metadata(&f).ok()?.modified().ok()?, f)))
        .max_by_key(|(at, _)| *at)?;
    read_record(&newest.1)
}
/// What a run of one tool does, given the record of the last whole build.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ScopedPlan {
    /// The tool's name is registered twice: refused, as every whole run refuses it.
    Refuse(Vec<String>),
    /// Nothing recorded yet: the tool with the packs, whose tools are what a name can collide with,
    /// and none of the repo's lints and other tools. The run asks the loaded pack for duplicates
    /// itself.
    OneToolAndPacks,
    /// Recorded and clean for this tool: build that tool alone.
    OneTool,
}

pub(crate) fn plan_scoped(recorded: Option<Vec<String>>, tool: &str) -> ScopedPlan {
    match recorded {
        None => ScopedPlan::OneToolAndPacks,
        Some(d) if d.iter().any(|n| n == tool) => ScopedPlan::Refuse(d),
        Some(_) => ScopedPlan::OneTool,
    }
}

/// Stamp the directory as used now. Written on every run, unlike the owner,
/// because its modification time is the whole of what it records.
pub(crate) fn touch_used(gen_dir: &Path) -> Result<(), String> {
    let path = gen_dir.join(USED);
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    std::fs::write(&path, now.to_string())
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
