//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The write guard's reading of a round's phase and of a changelist's name.
//!
//! The guard is a bash script run on every write, so it cannot ask the engine for the phase.
//! What it carries instead is written here from the lint crate's own declarations: the phase
//! table [`PHASE_TABLE`] and the whole grammar of a changelist's name ([`ChangelistName::ere`]),
//! the round id, the kind, the status and the bound of a deprecated number included. The guard
//! keeps no table and no pattern of its own, and sorts a name by kind and status with none of its
//! own substrings.

use mockspace_lint_rules::changelist_helpers::{
    ChangelistName,
    ClKind,
    ClStatus,
    Facts,
    PHASE_TABLE,
};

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

/// The three statuses a name is sorted into: any deprecated number is the third.
const STATUSES: [ClStatus; 3] = [ClStatus::Active, ClStatus::Locked, ClStatus::FIRST_DEPRECATED];

/// The shell that sorts `$BASENAME` into the flags of one changelist: whether it is one, of which
/// kind, locked and deprecated. A name no pattern of the grammar matches sets none, so it is no
/// changelist to the guard, as it is none to the parser.
pub(super) fn name_flags() -> String {
    let mut sh = String::new();
    let mut first = true;
    for kind in [ClKind::Doc, ClKind::Src] {
        for status in STATUSES {
            let word = if first { "if" } else { "elif" };
            first = false;
            let mut sets = String::from("IS_CHANGELIST=true");
            sets.push_str(match kind {
                ClKind::Doc => "; IS_DOC_CHANGELIST=true",
                ClKind::Src => "; IS_SRC_CHANGELIST=true",
            });
            sets.push_str(match status {
                ClStatus::Active => "",
                ClStatus::Locked => "; IS_LOCKED=true",
                ClStatus::Deprecated(_) => "; IS_DEPRECATED=true",
            });
            sh.push_str(&format!(
                "    {word} _is \"$BASENAME\" '^{}$'; then\n        {sets}\n",
                ChangelistName::ere(kind, status)
            ));
        }
    }
    sh.push_str("    fi\n");
    sh
}

/// The shell that sets, for the kind in `$CL_KIND`, the patterns of an active and of a locked
/// changelist of that kind: `CL_ACTIVE_RE` and `CL_LOCKED_RE`, each anchored.
pub(super) fn kind_patterns() -> String {
    let mut sh = String::new();
    for (at, kind) in [ClKind::Doc, ClKind::Src].into_iter().enumerate() {
        let word = if at == 0 { "if" } else { "else" };
        if at == 0 {
            sh.push_str(&format!(
                "{word} [[ \"$CL_KIND\" == {} ]]; then\n",
                kind.word()
            ));
        } else {
            sh.push_str(&format!("{word}\n"));
        }
        for (name, status) in
            [("CL_ACTIVE_RE", ClStatus::Active), ("CL_LOCKED_RE", ClStatus::Locked)]
        {
            sh.push_str(&format!(
                "    {name}='^{}$'\n",
                ChangelistName::ere(kind, status)
            ));
        }
    }
    sh.push_str("fi\n");
    sh
}

/// The shell that reads the facts of the round from the tracked changelists and sets `PHASE` by
/// the rows of the phase table, in order. A list that git does not give is no round without
/// changelists, which would read as the first phase, and refuses the call.
pub(super) fn phase_detection() -> String {
    let mut sh = String::from(
        "__HELD=$(git -C \"$REPO_ROOT\" ls-files \"${MOCK_ROOT}/design_rounds/\" 2>/dev/null) || _unread \"git does not list the files of the rounds\"\n",
    );
    for (_, kind, status) in Facts::SINGLES {
        sh.push_str(&format!(
            "{var}=$(_first_match \"$__HELD\" \"^${{MOCK_ROOT}}/design_rounds/{name}$\") || _unread \"the files of the rounds are not read\" \"${var}\"\n",
            var = variable(kind, status),
            name = ChangelistName::ere(kind, status),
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
