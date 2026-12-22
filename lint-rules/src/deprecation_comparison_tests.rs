//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which deprecated changelists a later one has answered, and what the live changelist of a kind
//! still owes.

use super::*;

const FIRST: &str = "## Overview\nUses `Alpha`.\n## Types\nThe `Marker` type.\n";
const SECOND: &str = "## Design\nUses `Beta`.\n";
const STUB: &str = "# doc changelist\n\n";

/// A comparison section answering the first deprecated text.
const ANSWERS_FIRST: &str = "\
## Comparison to deprecated changelist

### Overview
`Alpha` is gone.

### Types
`Marker` stays.
";

/// A comparison section answering the second deprecated text.
const ANSWERS_SECOND: &str = "\
## Comparison to deprecated changelist

### Design
`Beta` is replaced.
";

/// A comparison section answering the first and the second.
const ANSWERS_BOTH: &str = "\
## Comparison to deprecated changelist

### Overview
`Alpha` is gone.

### Types
`Marker` stays.

### Design
`Beta` is replaced.
";

fn cl(name: &str) -> ParsedChangelist {
    changelist_helpers::parse_changelist(name).unwrap()
}

fn messages(errors: &[LintError]) -> Vec<&str> {
    errors.iter().map(|e| e.message.as_str()).collect()
}

/// A deprecated changelist whose comparison a later deprecated one holds is owed nothing more, and
/// the later one is then the one the live changelist answers.
#[test]
fn a_deprecated_changelist_answered_by_a_later_one_is_owed_nothing_more() {
    let second_with_comparison = format!("{SECOND}\n{ANSWERS_FIRST}");
    let ordered = [
        ("first.doc.deprecated.md", FIRST),
        (
            "second.doc.deprecated.2.md",
            second_with_comparison.as_str(),
        ),
    ];
    let owed: Vec<&str> = unanswered(ClKind::Doc, &ordered)
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(owed, ["second.doc.deprecated.2.md"]);

    // The live changelist answers the second, and the second's own text, which holds the first's
    // answer, and need not answer the first itself.
    let answers_the_second = format!(
        "{ANSWERS_SECOND}\n### Comparison to deprecated changelist\n`Alpha` and `Marker` were answered.\n"
    );
    let errors = errors_of_kind(ClKind::Doc, &ordered, "live.doc.md", &answers_the_second);
    assert!(errors.is_empty(), "{:?}", messages(&errors));
    // Control: without the subheader it needs, the live changelist is refused for the second only.
    let errors = errors_of_kind(ClKind::Doc, &ordered, "live.doc.md", ANSWERS_SECOND);
    assert!(!errors.is_empty());
    assert!(
        errors
            .iter()
            .all(|e| e.message.contains("second.doc.deprecated.2.md"))
    );

    // Control: with nothing after it, the first is owed, and the live changelist is refused for it.
    let errors = errors_of_kind(ClKind::Doc, &ordered[.. 1], "live.doc.md", ANSWERS_SECOND);
    assert!(!errors.is_empty());
    assert!(
        errors
            .iter()
            .all(|e| e.message.contains("first.doc.deprecated.md"))
    );
}

/// One section of the live changelist covers every deprecated changelist nothing after it answered:
/// a subheader for each header and each backticked name of each.
#[test]
fn the_live_changelist_answers_every_unanswered_deprecated_changelist_of_its_kind() {
    let ordered = [("first.doc.deprecated.md", FIRST), ("second.doc.deprecated.2.md", SECOND)];

    let errors = errors_of_kind(ClKind::Doc, &ordered, "live.doc.md", ANSWERS_BOTH);
    assert!(errors.is_empty(), "{:?}", messages(&errors));

    // Answering only the second leaves the first unanswered, and the error names it.
    let errors = errors_of_kind(ClKind::Doc, &ordered, "live.doc.md", ANSWERS_SECOND);
    let said = messages(&errors).join("\n");
    assert!(said.contains("### Overview"), "{said}");
    assert!(said.contains("`Alpha`"), "{said}");
    assert!(!said.contains("### Design"), "{said}");

    // With no section at all, one error names every deprecated changelist.
    let errors = errors_of_kind(ClKind::Doc, &ordered, "live.doc.md", "## Changes\nNew.\n");
    assert_eq!(errors.len(), 1, "{:?}", messages(&errors));
    let said = &errors[0].message;
    assert!(
        said.contains("first.doc.deprecated.md") && said.contains("second.doc.deprecated.2.md")
    );
}

/// A stub deprecated after a changelist that said something answers nothing and owes nothing: the
/// text before it is still owed to the live changelist.
#[test]
fn a_stub_deprecated_beside_a_lock_is_no_way_round_the_comparison() {
    let ordered = [("first.doc.deprecated.md", FIRST), ("stub.doc.deprecated.2.md", STUB)];
    let owed: Vec<&str> = unanswered(ClKind::Doc, &ordered)
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(owed, ["first.doc.deprecated.md"]);

    let errors = errors_of_kind(
        ClKind::Doc,
        &ordered,
        "live.doc.lock.md",
        "## Changes\nNew.\n",
    );
    assert_eq!(errors.len(), 1, "{:?}", messages(&errors));
    assert!(errors[0].message.contains("first.doc.deprecated.md"));

    // And a stub on its own, with nothing before it, owes nothing.
    assert!(
        errors_of_kind(
            ClKind::Doc,
            &ordered[1 ..],
            "live.doc.lock.md",
            "## Changes\n"
        )
        .is_empty()
    );
}

/// The live changelist of a kind is the active one, else the locked one, and never one of the
/// other kind.
#[test]
fn the_live_changelist_of_a_kind_is_the_active_one_before_the_locked_one() {
    let live = |names: &[&str], kind| {
        let cls: Vec<ParsedChangelist> = names.iter().map(|n| cl(n)).collect();
        live_of_kind(&cls, kind).map(|cl| cl.name().file_name())
    };
    let both = [
        "202612010900_changelist.doc.lock.md",
        "202612020900_changelist.doc.md",
        "202612030900_changelist.doc.deprecated.md",
        "202612010900_changelist.src.lock.md",
    ];
    assert_eq!(
        live(&both, ClKind::Doc).as_deref(),
        Some("202612020900_changelist.doc.md")
    );
    assert_eq!(
        live(&both, ClKind::Src).as_deref(),
        Some("202612010900_changelist.src.lock.md")
    );
    assert_eq!(
        live(&both[.. 1], ClKind::Doc).as_deref(),
        Some("202612010900_changelist.doc.lock.md")
    );
    assert_eq!(live(&both[2 .. 3], ClKind::Doc), None);
    assert_eq!(live(&both[.. 3], ClKind::Src), None);
}
