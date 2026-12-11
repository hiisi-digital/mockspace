//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Shared helpers for changelist detection and phase determination.
//!
//! Centralises the logic for parsing changelist filenames, scanning
//! the design_rounds directory, and computing the current phase.
//!
//! Naming convention:
//! `YYYYMMDDHHMM_changelist.{doc|src}.{lock|deprecated}?.md`

use std::path::Path;

use crate::{Entry, View};

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClKind {
    Doc,
    Src,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClStatus {
    Active,
    Locked,
    Deprecated,
}

#[derive(Debug, Clone)]
pub struct ParsedChangelist {
    pub filename: String,
    pub kind:     ClKind,
    pub status:   ClStatus,
}

/// Lifecycle phase of a design round.
///
/// User-visible labels (returned by `label()`) deliberately differ from
/// the variant names. The labels were renamed from `SRC-PLAN` / `SRC` /
/// `DONE` to `DRAFT` / `IMPL` / `CLOSED` because the verb `lock` reads
/// confusingly against the older names: users expect `cargo mock lock`
/// to mean "freeze the plan before I implement", but it transitions
/// from `IMPL` to `CLOSED`. Under the new labels the verb is consistent
/// with the file-suffix state (the changelist becomes `.lock.md` and
/// the round closes), and the name `IMPL` makes clear that source
/// edits happen *before* the lock, not after. The variant identifiers
/// stay close to the underlying file-suffix machinery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// No changelists at all: only topic files allowed.
    Topic,
    /// Unlocked doc CL exists: doc templates editable.
    Doc,
    /// Doc CL locked, no src CL: src CL creation only. Label: `DRAFT`.
    SrcPlan,
    /// Doc CL locked, unlocked src CL exists: source editable. Label: `IMPL`.
    Src,
    /// Both CLs locked: round complete, nothing editable. Label: `CLOSED`.
    Done,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Topic => "TOPIC",
            Phase::Doc => "DOC",
            Phase::SrcPlan => "DRAFT",
            Phase::Src => "IMPL",
            Phase::Done => "CLOSED",
        }
    }
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

/// Parse a filename into a changelist descriptor, if it matches.
///
/// Format: `YYYYMMDDHHMM_changelist.{doc|src}.{lock|deprecated}?.md`
pub fn parse_changelist(name: &str) -> Option<ParsedChangelist> {
    // Pattern: {YYYYMMDDHHMM}_changelist.{doc|src}.{lock|deprecated}?.md
    if let Some(rest) = strip_timestamp_prefix(name)
        && let Some(after) = rest.strip_prefix("_changelist.")
    {
        return parse_new_format_suffix(after, name);
    }

    None
}

/// Strip a round id (`YYYYMMDDHHMM`, or with a `-tag`, see [`crate::round_id`])
/// and return the remainder.
fn strip_timestamp_prefix(name: &str) -> Option<&str> {
    crate::round_id::split_prefix(name).map(|(_, rest)| rest)
}

/// Parse the suffix after `_changelist.` in new-format filenames.
///
/// Valid suffixes:
///   `doc.md`, `doc.lock.md`, `doc.deprecated.md`
///   `src.md`, `src.lock.md`, `src.deprecated.md`
fn parse_new_format_suffix(suffix: &str, full_name: &str) -> Option<ParsedChangelist> {
    let (kind, rest) = if let Some(rest) = suffix.strip_prefix("doc.") {
        (ClKind::Doc, rest)
    } else {
        let rest = suffix.strip_prefix("src.")?;
        (ClKind::Src, rest)
    };

    let status = match rest {
        "md" => ClStatus::Active,
        "lock.md" => ClStatus::Locked,
        "deprecated.md" => ClStatus::Deprecated,
        _ => return None,
    };

    Some(ParsedChangelist {
        filename: full_name.to_string(),
        kind,
        status,
    })
}

// ---------------------------------------------------------------------------
// Scanning
// ---------------------------------------------------------------------------

/// Scan the design_rounds directory for all changelists.
/// Only returns root-level files (not in subdirectories: those are archived).
pub fn find_changelists(view: &View<'_>, design_rounds: &Path) -> Vec<ParsedChangelist> {
    let Some(listing) = view.list(design_rounds) else {
        return Vec::new();
    };
    listing
        .entries()
        .iter()
        .filter(|e| Entry::is_file(e))
        .filter_map(|e| parse_changelist(e.name()))
        .collect()
}

// ---------------------------------------------------------------------------
// Convenience finders
// ---------------------------------------------------------------------------

/// Find an active (unlocked, non-deprecated) doc changelist.
pub fn find_active_doc_cl(view: &View<'_>, design_rounds: &Path) -> Option<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .find(|cl| cl.kind == ClKind::Doc && cl.status == ClStatus::Active)
}

/// Find a locked doc changelist.
pub fn find_locked_doc_cl(view: &View<'_>, design_rounds: &Path) -> Option<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .find(|cl| cl.kind == ClKind::Doc && cl.status == ClStatus::Locked)
}

/// Find an active (unlocked, non-deprecated) src changelist.
pub fn find_active_src_cl(view: &View<'_>, design_rounds: &Path) -> Option<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .find(|cl| cl.kind == ClKind::Src && cl.status == ClStatus::Active)
}

/// Find a locked src changelist.
pub fn find_locked_src_cl(view: &View<'_>, design_rounds: &Path) -> Option<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .find(|cl| cl.kind == ClKind::Src && cl.status == ClStatus::Locked)
}

/// The active changelists that sit beside a locked one of their kind.
///
/// A round has one changelist of each kind, so an unlocked one next to a locked one is not the
/// round's record: a stub, which `deprecate` retires when it is a bare title. They are what `changelist-seal` names,
/// and what `deprecate` retires whatever the phase says.
pub fn stray_active_changelists(view: &View<'_>, design_rounds: &Path) -> Vec<ParsedChangelist> {
    let cls = find_changelists(view, design_rounds);
    let locked = |kind: ClKind| {
        cls.iter()
            .any(|cl| cl.kind == kind && cl.status == ClStatus::Locked)
    };
    let (doc_locked, src_locked) = (locked(ClKind::Doc), locked(ClKind::Src));
    cls.into_iter()
        .filter(|cl| {
            cl.status == ClStatus::Active
                && match cl.kind {
                    ClKind::Doc => doc_locked,
                    ClKind::Src => src_locked,
                }
        })
        .collect()
}

/// Whether any non-deprecated changelist exists.
pub fn has_any_changelist(view: &View<'_>, design_rounds: &Path) -> bool {
    find_changelists(view, design_rounds)
        .iter()
        .any(|cl| cl.status != ClStatus::Deprecated)
}

/// Determine the current phase based on changelist state.
pub fn current_phase(view: &View<'_>, design_rounds: &Path) -> Phase {
    let cls = find_changelists(view, design_rounds);

    // Filter out deprecated CLs: they don't count.
    let active_doc = cls
        .iter()
        .any(|cl| cl.kind == ClKind::Doc && cl.status == ClStatus::Active);
    let locked_doc = cls
        .iter()
        .any(|cl| cl.kind == ClKind::Doc && cl.status == ClStatus::Locked);
    let active_src = cls
        .iter()
        .any(|cl| cl.kind == ClKind::Src && cl.status == ClStatus::Active);
    let locked_src = cls
        .iter()
        .any(|cl| cl.kind == ClKind::Src && cl.status == ClStatus::Locked);

    if locked_doc && locked_src {
        Phase::Done
    } else if locked_doc && active_src {
        Phase::Src
    } else if locked_doc {
        Phase::SrcPlan
    } else if active_doc {
        Phase::Doc
    } else {
        Phase::Topic
    }
}

/// Collect all frozen changelist filenames (locked + deprecated).
pub fn frozen_changelists(view: &View<'_>, design_rounds: &Path) -> Vec<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .filter(|cl| cl.status == ClStatus::Locked || cl.status == ClStatus::Deprecated)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_new_format_doc_active() {
        let cl = parse_changelist("202603071430_changelist.doc.md").unwrap();
        assert_eq!(cl.kind, ClKind::Doc);
        assert_eq!(cl.status, ClStatus::Active);
    }

    #[test]
    fn parse_new_format_doc_locked() {
        let cl = parse_changelist("202603071430_changelist.doc.lock.md").unwrap();
        assert_eq!(cl.kind, ClKind::Doc);
        assert_eq!(cl.status, ClStatus::Locked);
    }

    #[test]
    fn parse_new_format_src_deprecated() {
        let cl = parse_changelist("202603071430_changelist.src.deprecated.md").unwrap();
        assert_eq!(cl.kind, ClKind::Src);
        assert_eq!(cl.status, ClStatus::Deprecated);
    }

    /// The six names of a changelist, one per kind and status, each read back as the kind and the
    /// status it spells and with the name it was read from, and none of the six read as another.
    #[test]
    fn every_kind_and_status_of_a_changelist_name_parses() {
        let names = [
            (
                "202603071430_changelist.doc.md",
                ClKind::Doc,
                ClStatus::Active,
            ),
            (
                "202603071430_changelist.doc.lock.md",
                ClKind::Doc,
                ClStatus::Locked,
            ),
            (
                "202603071430_changelist.doc.deprecated.md",
                ClKind::Doc,
                ClStatus::Deprecated,
            ),
            (
                "202603071430_changelist.src.md",
                ClKind::Src,
                ClStatus::Active,
            ),
            (
                "202603071430_changelist.src.lock.md",
                ClKind::Src,
                ClStatus::Locked,
            ),
            (
                "202603071430_changelist.src.deprecated.md",
                ClKind::Src,
                ClStatus::Deprecated,
            ),
        ];
        for (name, kind, status) in names {
            let cl = parse_changelist(name).unwrap_or_else(|| panic!("{name} does not parse"));
            assert_eq!(cl.kind, kind, "{name}");
            assert_eq!(cl.status, status, "{name}");
            assert_eq!(cl.filename, name, "{name}");
        }
    }

    #[test]
    fn parse_topic_returns_none() {
        assert!(parse_changelist("202603071430_topic.foundation.md").is_none());
    }

    #[test]
    fn parse_random_returns_none() {
        assert!(parse_changelist("README.md").is_none());
    }
}
