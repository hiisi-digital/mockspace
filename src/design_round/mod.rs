//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Subcommands for managing design round lifecycle.
//!
//! `cargo mock lock`: lock the open changelist: DOC to DRAFT, or to IMPL where a src changelist
//! is kept; IMPL to CLOSED.
//! `cargo mock deprecate`: withdraw the changelist of the open window: in DOC the doc changelist
//! and a kept src changelist, to TOPIC; in IMPL the src changelist, to DRAFT; in TOPIC a kept src
//! changelist. A stub beside a lock is retired in any phase.
//! `cargo mock unlock`: withdraw the locked design so it can be written again: the doc lock (and
//! in CLOSED the src lock) is deprecated under the next number, an open src changelist is kept,
//! and the round is in TOPIC. Nothing is unlocked and no source is touched.
//! `cargo mock close`: archive a completed round (CLOSED phase).
//! `cargo mock archive`: archive an abandoned round from any phase.
//! `cargo mock round-id`: print a fresh round id (see [`lint_rules::round_id`]).
//! `cargo mock rename-round`: give a round a new id, when two share one.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use mockspace_lint_rules as lint_rules;
use mockspace_lint_rules::changelist_helpers::{
    self,
    ChangelistName,
    ClKind,
    ClStatus,
    ParsedChangelist,
    Phase,
};

use crate::config::Config;

mod archive;
pub(crate) use archive::*;
mod files;
pub use files::RenameResult;
pub(crate) use files::*;
mod git;
pub(crate) use git::*;
mod rename;
pub use rename::{cmd_rename_round, cmd_round_id};
mod transition;
pub(crate) use transition::*;
pub use transition::{NoReplace, RenamePlan, Renamer};
mod phase;
pub use phase::{
    Act,
    CheckedTree,
    Closed,
    Doc,
    DocPlan,
    Draft,
    Impl,
    KeptPlan,
    Landed,
    Mark,
    NoPlan,
    ReadRound,
    Round,
    Step,
    Topic,
    Unlockable,
};
mod refused;
mod verbs;
pub use verbs::{cmd_deprecate, cmd_lock, cmd_unlock};
pub(crate) mod round_merge;

mod owed;
use owed::say_what_the_replacement_owes;
mod subjects;
#[cfg(test)]
mod tests;

/// A fresh reading rooted at `dir`, for one question asked of the round as it stands now. Fresh
/// each time, because a subcommand moves the files it asks about between one question and the
/// next.
pub(crate) fn reading_of(dir: &Path) -> lint_rules::Reading {
    lint_rules::Reading::new(dir)
}

/// Options parsed from CLI flags for design round subcommands.
pub struct SubcmdOpts {
    pub auto_commit: bool,
}

// ---------------------------------------------------------------------------
// close
// ---------------------------------------------------------------------------

pub fn cmd_close(cfg: &Config, opts: &SubcmdOpts) -> ExitCode {
    cmd_close_taking(cfg, opts, &[])
}

/// `close`, taking the flat files named in `take` into the round as well.
pub fn cmd_close_taking(cfg: &Config, opts: &SubcmdOpts, take: &[String]) -> ExitCode {
    let dr = design_rounds_dir(cfg);

    // A topic a close left flat, with no round open: `--take` files it under the newest closed
    // round, since the close that left it cannot be run again.
    if !take.is_empty() && !changelist_helpers::has_any_changelist(&reading_of(&dr).view(), &dr) {
        return adopt_into_last_round(cfg, opts, &dr, take);
    }

    match ReadRound::read(&dr) {
        ReadRound::Closed(round) => round.close(cfg, opts, take),
        other => {
            eprintln!(
                "error: can only close a round in CLOSED phase (current: {})",
                other.phase().label()
            );
            eprintln!("  both doc and src changelists must be locked");
            eprintln!("  for an abandoned round, use `cargo mock archive` instead");
            ExitCode::FAILURE
        },
    }
}

impl Round<Closed> {
    /// Archive the round, taking the flat files named in `take` into it as well. A method of the
    /// round read in CLOSED alone: no other phase has it.
    pub fn close(self, cfg: &Config, opts: &SubcmdOpts, take: &[String]) -> ExitCode {
        let dr = self.dir();

        // Before anything moves: `--auto-commit` commits the close without a hook,
        // so the `changelist-seal` lint would first see this round as history.
        let findings = lint_rules::active_round_findings(&reading_of(dr).view(), dr);
        if !findings.is_empty() {
            eprintln!("error: the round is not sealed, so it is not closed");
            for finding in &findings {
                eprintln!("  {finding}");
            }
            return ExitCode::FAILURE;
        }

        let all_cls = changelist_helpers::find_changelists(&reading_of(dr).view(), dr);
        let round_name = determine_round_name(&all_cls);

        perform_archive(cfg, opts, dr, &round_name, ArchiveKind::Closed, take)
    }
}

/// Moves the flat files `take` names into the newest closed round of `dr`, the one with a `.meta`
/// and the greatest id. The files stay as written, so what a round's `.meta` records is unchanged.
fn adopt_into_last_round(cfg: &Config, opts: &SubcmdOpts, dr: &Path, take: &[String]) -> ExitCode {
    let unknown: Vec<&String> = take
        .iter()
        .filter(|n| *n == "README.md" || n.contains('/') || !dr.join(n.as_str()).is_file())
        .collect();
    if !unknown.is_empty() {
        for name in unknown {
            eprintln!("error: --take {name}: no such flat file in design_rounds/");
        }
        return ExitCode::FAILURE;
    }
    let mut closed: Vec<String> = std::fs::read_dir(dr)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| lint_rules::round_id::is_round_dir(n))
        .filter(|n| dr.join(n).join(".meta").is_file())
        .collect();
    closed.sort();
    let Some(round) = closed.pop() else {
        eprintln!("error: no closed round in design_rounds/ to file `--take` under");
        return ExitCode::FAILURE;
    };
    // A topic stamped after the day the round closed is the next round's, not this one's.
    // The minute `close` wrote into `.meta` as `close_at`; for a round closed before it wrote one, the
    // minute of the closing commit from the sha `.meta` recorded; the day alone only where that commit
    // cannot be read. While a new round is open in TOPIC this timestamp is the only thing keeping its
    // topics out of the old round, and it compares the local clock that stamped them with the one
    // `close` read, so it is a boundary on one machine and a good guess across two.
    let meta = std::fs::read_to_string(dr.join(&round).join(".meta")).unwrap_or_default();
    let closed_at: Option<String> = meta
        .lines()
        .find_map(|l| l.strip_prefix("close_at:"))
        .and_then(|m| valid_minute(m.trim()))
        .map(str::to_string)
        .or_else(|| {
            meta.lines()
                .find_map(|l| l.strip_prefix("closed:"))
                .and_then(|sha| git_commit_stamp(cfg, sha.trim()))
        });
    let closed_on: String = closed_at.clone().unwrap_or_else(|| {
        meta.lines()
            .find_map(|l| l.strip_prefix("close_date:"))
            .map(|d| d.chars().filter(char::is_ascii_digit).collect())
            .unwrap_or_default()
    });
    let width = closed_on.len().min(12);
    let mut names: Vec<&String> = Vec::new();
    for name in take {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let mut refused = false;
    for name in &names {
        if dr.join(&round).join(name.as_str()).exists() {
            eprintln!(
                "error: --take {name}: {round}/ already holds a file of that name, and a closed round's file is not overwritten"
            );
            refused = true;
        }
        let stamped = lint_rules::round_id::split_prefix(name)
            .map(|(id, _)| id[.. id.len().min(width)].to_string());
        if stamped.is_none() {
            eprintln!(
                "error: --take {name}: no round id leads the name, so there is no telling whose it is; only a stamped flat file is taken"
            );
            refused = true;
        }
        if let Some(at) = stamped
            && !closed_on.is_empty()
            && at > closed_on
        {
            let when = if closed_at.is_some() { "the minute" } else { "the day" };
            eprintln!(
                "error: --take {name}: stamped after {when} {round} closed ({closed_on}), so it is the next round's and stays flat"
            );
            refused = true;
        }
    }
    if refused {
        return ExitCode::FAILURE;
    }
    let mut touched = Vec::new();
    for name in &names {
        let from = dr.join(name.as_str());
        let to = dr.join(&round).join(name.as_str());
        if let Err(e) = std::fs::rename(&from, &to) {
            eprintln!("error: failed to move {name}: {e}");
            return ExitCode::FAILURE;
        }
        touched.push(from);
        touched.push(to);
    }
    eprintln!("moved {} files to {round}/", names.len());
    commit_or_suggest(
        cfg,
        opts,
        &touched,
        &format!("chore: file topics under round {round}"),
    );
    ExitCode::SUCCESS
}

pub fn cmd_archive(cfg: &Config, opts: &SubcmdOpts) -> ExitCode {
    let dr = design_rounds_dir(cfg);
    if !dr.is_dir() {
        eprintln!("error: no design_rounds/ at {}", dr.display());
        eprintln!("  create it, or point --dir at the mock workspace that has one");
        return ExitCode::FAILURE;
    }

    // Named by the round's changelists where it has any, the way `close` names it, so the archive
    // carries the id of the round and not of whichever topic happens to be oldest. With none
    // (the TOPIC phase) the earliest file of any kind names it.
    let changelists = changelist_helpers::find_changelists(&reading_of(&dr).view(), &dr);
    let round_name = if !changelists.is_empty() {
        determine_round_name(&changelists)
    } else {
        match determine_round_name_from_dir(&dr) {
            Some(name) => name,
            None => {
                eprintln!(
                    "error: no round files to archive (design_rounds/ has no timestamp-prefixed \
                     files)"
                );
                return ExitCode::FAILURE;
            },
        }
    };

    perform_archive(
        cfg,
        opts,
        &dr,
        &format!("{round_name}-abandoned"),
        ArchiveKind::Abandoned,
        &[],
    )
}

/// The design-round files that carry a legacy `YYYY-MM-DD_` prefix, each with the name the compact
/// timestamp form gives it, both as paths from the repository root. A file whose new name is
/// taken is a refusal, since renaming over it would lose one of the two.
pub fn legacy_renames(cfg: &Config) -> Result<Vec<(String, String)>, String> {
    let dr = design_rounds_dir(cfg);
    let entries =
        fs::read_dir(&dr).map_err(|e| format!("no design_rounds/ at {}: {e}", dr.display()))?;
    let lead = dr
        .strip_prefix(&cfg.repo_root)
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .map_err(|_| format!("{} is outside the repository", dr.display()))?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n != "README.md" && n.ends_with(".md"))
        .collect();
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let Some(new_name) = legacy_to_new_filename(&name) else {
            continue;
        };
        if dr.join(&new_name).exists() {
            return Err(format!(
                "{lead}/{name} would be renamed to {new_name}, which exists"
            ));
        }
        let to = format!("{lead}/{new_name}");
        if let Some((other, _)) = out.iter().find(|(_, taken)| *taken == to) {
            return Err(format!(
                "{other} and {lead}/{name} would both be renamed to {new_name}"
            ));
        }
        out.push((format!("{lead}/{name}"), format!("{lead}/{new_name}")));
    }
    Ok(out)
}
