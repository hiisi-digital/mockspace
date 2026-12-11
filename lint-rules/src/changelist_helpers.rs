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
//! `<round id>_changelist.{doc|src}.{lock|deprecated[.<n>]}?.md`
//!
//! The first deprecated changelist of a kind has no number and the n-th, from the second on,
//! carries `n` in decimal with no leading zero. [`ChangelistName`] is the one reader and writer of
//! that grammar, and the phase rule is the one table [`PHASE_TABLE`].

use std::num::NonZeroU32;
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

impl ClKind {
    /// The word a changelist's name spells its kind with.
    pub const fn word(self) -> &'static str {
        match self {
            ClKind::Doc => "doc",
            ClKind::Src => "src",
        }
    }
}

/// Which deprecated changelist of its kind a changelist is: the first, which has no number in its
/// name, or the n-th from the second on, which has `n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeprecationNo(NonZeroU32);

impl DeprecationNo {
    /// The first deprecated changelist of a kind, named without a number.
    pub const FIRST: Self = Self(NonZeroU32::MIN);

    /// The `n`-th deprecated changelist; `None` for zero.
    pub const fn new(n: u32) -> Option<Self> {
        match NonZeroU32::new(n) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }

    pub const fn get(self) -> u32 {
        self.0.get()
    }

    /// Whether this is the first, which a name spells with no number.
    pub const fn is_first(self) -> bool {
        self.0.get() == 1
    }

    /// The pattern, in extended regular expressions and with no anchor, for the number a name
    /// spells after `deprecated.`: every decimal number from two up to the largest this type
    /// holds, written with no leading zero. [`ChangelistName::parse`] reads exactly these, so the
    /// bound is the type's own and no reader keeps a bound of its own.
    pub fn name_number_ere() -> String {
        let max = NonZeroU32::MAX.get().to_string();
        let digits = max.as_bytes();
        let mut alternatives = vec!["[2-9]".to_string()];
        for len in 2 .. digits.len() {
            alternatives.push(format!("[1-9][0-9]{{{}}}", len - 1));
        }
        // The numbers of the longest length below the bound: the bound's own digits up to one
        // place, a smaller digit there, and any digits after it.
        for (at, &digit) in digits.iter().enumerate() {
            let lowest = if at == 0 { b'1' } else { b'0' };
            if digit > lowest {
                let smaller = if digit - 1 == lowest {
                    (lowest as char).to_string()
                } else {
                    format!("[{}-{}]", lowest as char, (digit - 1) as char)
                };
                let after = digits.len() - at - 1;
                let rest = if after == 0 { String::new() } else { format!("[0-9]{{{after}}}") };
                alternatives.push(format!("{}{smaller}{rest}", &max[.. at]));
            }
        }
        alternatives.push(max);
        format!("({})", alternatives.join("|"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClStatus {
    Active,
    Locked,
    Deprecated(DeprecationNo),
}

impl ClStatus {
    /// The status of the first deprecated changelist of a kind.
    pub const FIRST_DEPRECATED: Self = ClStatus::Deprecated(DeprecationNo::FIRST);

    /// Whether this is a deprecated status, of whatever number.
    pub const fn is_deprecated(self) -> bool {
        matches!(self, ClStatus::Deprecated(_))
    }

    /// The pattern, in extended regular expressions, that the end of a changelist's name matches
    /// after its kind, for this status: `.md`, `.lock.md`, or `.deprecated.md` with the number a
    /// deprecated name may carry. A deprecated status matches every number its grammar allows,
    /// whatever number this one holds.
    pub fn name_end_ere(self) -> String {
        match self {
            ClStatus::Active => r"\.md".to_string(),
            ClStatus::Locked => r"\.lock\.md".to_string(),
            ClStatus::Deprecated(_) => {
                format!(r"\.deprecated(\.{})?\.md", DeprecationNo::name_number_ere())
            },
        }
    }

    /// The text a name carries for this status after its kind.
    fn name_end(self) -> String {
        match self {
            ClStatus::Active => "md".to_string(),
            ClStatus::Locked => "lock.md".to_string(),
            ClStatus::Deprecated(no) if no.is_first() => "deprecated.md".to_string(),
            ClStatus::Deprecated(no) => format!("deprecated.{}.md", no.get()),
        }
    }

    /// The status a name's end spells, or `None` where it spells none of the grammar.
    fn from_name_end(end: &str) -> Option<Self> {
        match end {
            "md" => Some(ClStatus::Active),
            "lock.md" => Some(ClStatus::Locked),
            "deprecated.md" => Some(ClStatus::FIRST_DEPRECATED),
            _ => {
                let n = end.strip_prefix("deprecated.")?.strip_suffix(".md")?;
                let plain =
                    !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && !n.starts_with('0');
                let no = DeprecationNo::new(n.parse().ok().filter(|_| plain)?)?;
                // The first is spelled with no number, so a one is not a name.
                (!no.is_first()).then_some(ClStatus::Deprecated(no))
            },
        }
    }
}

/// A changelist's name: the round's id, the kind and the status, which holds the number of a
/// deprecated one. It parses a file name and writes one, and nothing else reads or writes the
/// suffix of a changelist's name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChangelistName {
    id:     String,
    kind:   ClKind,
    status: ClStatus,
}

impl ChangelistName {
    /// A name of `id`, `kind` and `status`; `None` where `id` is not a round id.
    pub fn new(id: &str, kind: ClKind, status: ClStatus) -> Option<Self> {
        match crate::round_id::split_prefix(id) {
            Some((head, "")) if head == id => {
                Some(Self {
                    id: id.to_string(),
                    kind,
                    status,
                })
            },
            _ => None,
        }
    }

    /// The name a file is spelled with, or `None` where it is not a changelist's.
    pub fn parse(file_name: &str) -> Option<Self> {
        let (id, rest) = crate::round_id::split_prefix(file_name)?;
        let after = rest.strip_prefix("_changelist.")?;
        let (kind, end) = if let Some(end) = after.strip_prefix("doc.") {
            (ClKind::Doc, end)
        } else {
            (ClKind::Src, after.strip_prefix("src.")?)
        };
        Some(Self {
            id: id.to_string(),
            kind,
            status: ClStatus::from_name_end(end)?,
        })
    }

    /// The pattern, in extended regular expressions and with no anchor, for the whole file name of
    /// a changelist of `kind` and `status`: [`ChangelistName::parse`] reads a name as that kind and
    /// status exactly where it matches, and a deprecated status matches every number its grammar
    /// allows. Another reader of a changelist's name, the write guard's script among them, takes
    /// its pattern from here and keeps none of its own.
    pub fn ere(kind: ClKind, status: ClStatus) -> String {
        format!(
            r"{}_changelist\.{}{}",
            crate::round_id::id_ere(),
            kind.word(),
            status.name_end_ere()
        )
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn kind(&self) -> ClKind {
        self.kind
    }

    pub const fn status(&self) -> ClStatus {
        self.status
    }

    /// This changelist's name under another status.
    pub fn with_status(&self, status: ClStatus) -> Self {
        Self {
            status,
            ..self.clone()
        }
    }

    /// The file name, `<id>_changelist.<kind>.<status end>`.
    pub fn file_name(&self) -> String {
        format!(
            "{}_changelist.{}.{}",
            self.id,
            self.kind.word(),
            self.status.name_end()
        )
    }
}

impl std::fmt::Display for ChangelistName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.file_name())
    }
}

#[derive(Debug, Clone)]
pub struct ParsedChangelist {
    pub filename: String,
    pub kind:     ClKind,
    pub status:   ClStatus,
}

impl From<ChangelistName> for ParsedChangelist {
    fn from(name: ChangelistName) -> Self {
        Self {
            filename: name.file_name(),
            kind:     name.kind,
            status:   name.status,
        }
    }
}

impl ParsedChangelist {
    /// The name this changelist's file is spelled with; `None` for a file the grammar does not
    /// spell, which no reader of a round's directory hands out.
    pub fn name(&self) -> Option<ChangelistName> {
        ChangelistName::parse(&self.filename)
    }
}

/// The deprecated changelists of `kind`, in the order of their numbers and, among those of one
/// number, of their ids.
pub fn deprecated_in_order(cls: &[ParsedChangelist], kind: ClKind) -> Vec<ParsedChangelist> {
    let mut deprecated: Vec<ParsedChangelist> = cls
        .iter()
        .filter(|cl| cl.kind == kind && cl.status.is_deprecated())
        .cloned()
        .collect();
    deprecated.sort_by(|a, b| {
        let number = |cl: &ParsedChangelist| {
            match cl.status {
                ClStatus::Deprecated(no) => Some(no),
                _ => None,
            }
        };
        let id = |cl: &ParsedChangelist| cl.name().map(|name| name.id().to_string());
        number(a).cmp(&number(b)).then_with(|| id(a).cmp(&id(b)))
    });
    deprecated
}

/// The number a new deprecated changelist of `kind` takes: one past the highest of its kind among
/// `cls`, whatever their ids, and the first where there is none. `None` where the numbers are
/// spent.
pub fn next_deprecation_no(cls: &[ParsedChangelist], kind: ClKind) -> Option<DeprecationNo> {
    let highest = cls
        .iter()
        .filter(|cl| cl.kind == kind)
        .filter_map(|cl| {
            match cl.status {
                ClStatus::Deprecated(no) => Some(no),
                _ => None,
            }
        })
        .max();
    match highest {
        None => Some(DeprecationNo::FIRST),
        Some(no) => DeprecationNo::new(no.get().checked_add(1)?),
    }
}

// ---------------------------------------------------------------------------
// The phase rule
// ---------------------------------------------------------------------------

/// What the changelists of a round say, as four facts: whether an active doc, a locked doc, an
/// active src and a locked src changelist exist. Deprecated changelists are none of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Facts(u8);

impl Facts {
    pub const ACTIVE_DOC: Facts = Facts(1);
    pub const ACTIVE_SRC: Facts = Facts(4);
    /// Every combination of the four facts, sixteen of them.
    pub const ALL: [Facts; 16] = {
        let mut all = [Facts::NONE; 16];
        let mut bits = 0;
        while bits < 16 {
            all[bits] = Facts(bits as u8);
            bits += 1;
        }
        all
    };
    pub const LOCKED_DOC: Facts = Facts(2);
    pub const LOCKED_SRC: Facts = Facts(8);
    pub const NONE: Facts = Facts(0);
    /// The four facts, each with the kind and the status of the changelist that makes it hold.
    pub const SINGLES: [(Facts, ClKind, ClStatus); 4] = [
        (Facts::ACTIVE_DOC, ClKind::Doc, ClStatus::Active),
        (Facts::LOCKED_DOC, ClKind::Doc, ClStatus::Locked),
        (Facts::ACTIVE_SRC, ClKind::Src, ClStatus::Active),
        (Facts::LOCKED_SRC, ClKind::Src, ClStatus::Locked),
    ];

    /// These facts and those.
    pub const fn and(self, other: Facts) -> Facts {
        Facts(self.0 | other.0)
    }

    /// Whether every fact of `other` holds here.
    pub const fn holds(self, other: Facts) -> bool {
        self.0 & other.0 == other.0
    }

    /// The fact a changelist of this kind and status makes hold; none for a deprecated one.
    pub const fn of(kind: ClKind, status: ClStatus) -> Facts {
        match (kind, status) {
            (ClKind::Doc, ClStatus::Active) => Facts::ACTIVE_DOC,
            (ClKind::Doc, ClStatus::Locked) => Facts::LOCKED_DOC,
            (ClKind::Src, ClStatus::Active) => Facts::ACTIVE_SRC,
            (ClKind::Src, ClStatus::Locked) => Facts::LOCKED_SRC,
            (_, ClStatus::Deprecated(_)) => Facts::NONE,
        }
    }

    /// The facts the changelists make hold.
    pub fn of_all(cls: &[ParsedChangelist]) -> Facts {
        cls.iter().fold(Facts::NONE, |facts, cl| {
            facts.and(Facts::of(cl.kind, cl.status))
        })
    }
}

/// The phase rule, declared once: the rows are read in order and the first whose facts all hold
/// gives the phase. The last row asks for none and so always holds. The engine reads the phase
/// from it ([`phase_of`]) and the write guard's table is written from it.
pub const PHASE_TABLE: [(Facts, Phase); 5] = [
    (Facts::LOCKED_DOC.and(Facts::LOCKED_SRC), Phase::Done),
    (Facts::LOCKED_DOC.and(Facts::ACTIVE_SRC), Phase::Src),
    (Facts::LOCKED_DOC, Phase::SrcPlan),
    (Facts::ACTIVE_DOC, Phase::Doc),
    (Facts::NONE, Phase::Topic),
];

/// The phase the facts of a round give by [`PHASE_TABLE`].
pub const fn phase_of(facts: Facts) -> Phase {
    let mut row = 0;
    while row < PHASE_TABLE.len() {
        if facts.holds(PHASE_TABLE[row].0) {
            return PHASE_TABLE[row].1;
        }
        row += 1;
    }
    Phase::Topic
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

/// Parse a filename into a changelist descriptor, if it matches [`ChangelistName`]'s grammar.
pub fn parse_changelist(name: &str) -> Option<ParsedChangelist> {
    ChangelistName::parse(name).map(ParsedChangelist::from)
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
        .any(|cl| !cl.status.is_deprecated())
}

/// Determine the current phase based on changelist state: the facts the changelists make hold,
/// read by [`PHASE_TABLE`]. Deprecated changelists, of every number, hold none.
pub fn current_phase(view: &View<'_>, design_rounds: &Path) -> Phase {
    phase_of(Facts::of_all(&find_changelists(view, design_rounds)))
}

/// Collect all frozen changelist filenames (locked + deprecated).
pub fn frozen_changelists(view: &View<'_>, design_rounds: &Path) -> Vec<ParsedChangelist> {
    find_changelists(view, design_rounds)
        .into_iter()
        .filter(|cl| cl.status == ClStatus::Locked || cl.status.is_deprecated())
        .collect()
}

#[cfg(test)]
#[path = "changelist_name_tests.rs"]
mod name_tests;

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
        assert_eq!(cl.status, ClStatus::FIRST_DEPRECATED);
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
                ClStatus::FIRST_DEPRECATED,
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
                ClStatus::FIRST_DEPRECATED,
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
