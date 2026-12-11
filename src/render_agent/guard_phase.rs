//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The write guard's reading of a round's phase and of a changelist's name.
//!
//! The guard is a bash script run on every write, so it cannot ask the engine for the phase.
//! What it carries instead is written here from the lint crate's own declarations: the phase
//! table [`PHASE_TABLE`] and the grammar of a changelist's name ([`ClStatus::name_end_ere`]).
//! The guard keeps no table or pattern of its own.

use mockspace_lint_rules::changelist_helpers::{ClKind, ClStatus, Facts, PHASE_TABLE};

/// The shell variable that holds the first tracked changelist of a kind and status, empty where
/// there is none.
fn variable(kind: ClKind, status: ClStatus) -> &'static str {
    match (kind, status) {
        (ClKind::Doc, ClStatus::Active) => "DOC_CL_ACTIVE",
        (ClKind::Doc, ClStatus::Locked) => "DOC_CL_LOCKED",
        (ClKind::Src, ClStatus::Active) => "SRC_CL_ACTIVE",
        (ClKind::Src, ClStatus::Locked) => "SRC_CL_LOCKED",
        (_, ClStatus::Deprecated(_)) => "DEPRECATED_CL",
    }
}

/// The alternation of the words a name spells its kind with.
fn kinds_ere() -> String {
    format!("({}|{})", ClKind::Doc.word(), ClKind::Src.word())
}

/// A pattern for a changelist that is frozen from its name alone: locked, or deprecated under any
/// number.
pub(super) fn frozen_name_ere() -> String {
    format!(
        r"_changelist\.{}({}|{})$",
        kinds_ere(),
        ClStatus::Locked.name_end_ere(),
        ClStatus::FIRST_DEPRECATED.name_end_ere()
    )
}

/// A pattern for an active changelist of either kind.
pub(super) fn active_name_ere() -> String {
    format!(
        r"_changelist\.{}{}$",
        kinds_ere(),
        ClStatus::Active.name_end_ere()
    )
}

/// The shell that reads the facts of the round from the tracked changelists and sets `PHASE` by
/// the rows of the phase table, in order.
pub(super) fn phase_detection() -> String {
    let mut sh = String::new();
    for (_, kind, status) in Facts::SINGLES {
        sh.push_str(&format!(
            "{var}=$(git -C \"$REPO_ROOT\" ls-files \"${{MOCK_ROOT}}/design_rounds/\" 2>/dev/null \\\n    | grep -E \"^${{MOCK_ROOT}}/design_rounds/[^/]+_changelist\\.{kind}{end}$\" \\\n    | head -1) || true\n",
            var = variable(kind, status),
            kind = kind.word(),
            end = status.name_end_ere(),
        ));
    }
    for (at, (needs, phase)) in PHASE_TABLE.iter().enumerate() {
        let held: Vec<String> = Facts::SINGLES
            .iter()
            .filter(|(fact, ..)| needs.holds(*fact))
            .map(|(_, kind, status)| format!("-n \"${}\"", variable(*kind, *status)))
            .collect();
        let line = if held.is_empty() {
            "else".to_string()
        } else {
            let word = if at == 0 { "if" } else { "elif" };
            format!("{word} [[ {} ]]; then", held.join(" && "))
        };
        sh.push_str(&format!("{line}\n    PHASE=\"{}\"\n", phase.label()));
    }
    sh.push_str("fi\n");
    sh
}
