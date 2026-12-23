//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The comparison check itself, and the lint's whole run over a round's directory.

use std::fs;

use super::*;
use crate::testkit::LintFixture;

// -----------------------------------------------------------------------
// find_comparison_section tests
// -----------------------------------------------------------------------

#[test]
fn finds_comparison_section() {
    let content = "\
## Overview
Some overview.

## Comparison to deprecated changelist

### Overview
Changes here.

## Next section
";
    let section = find_comparison_section(content).unwrap();
    assert!(section.contains("### Overview"));
    assert!(section.contains("Changes here."));
    assert!(!section.contains("## Next section"));
}

#[test]
fn finds_comparison_section_case_insensitive() {
    let content = "## comparison to Deprecated Changelist\nSome text.\n";
    assert!(find_comparison_section(content).is_some());
}

#[test]
fn no_comparison_section() {
    let content = "## Overview\nJust overview.\n";
    assert!(find_comparison_section(content).is_none());
}

/// The section is found by the whole of its heading, the one the lint asks for, and not by the
/// plural of it, by a heading that only begins with its name or by one that holds it deeper.
#[test]
fn the_comparison_section_is_a_whole_heading_and_no_prefix_or_deeper_heading_of_it() {
    for found in [
        "## Comparison to deprecated changelist\nx\n",
        "  ## Comparison To Deprecated Changelist  \nx\n",
    ] {
        assert!(find_comparison_section(found).is_some(), "{found:?}");
    }
    for other in [
        "## Comparison to deprecated changelists\nx\n",
        "## Comparison to deprecated changelist and more\nx\n",
        "## Comparison to deprecated changelistsx\nx\n",
        "### Comparison to deprecated changelist\nx\n",
        "# Comparison to deprecated changelist\nx\n",
        "## The Comparison to deprecated changelist\nx\n",
    ] {
        assert!(find_comparison_section(other).is_none(), "{other:?}");
    }
}

#[test]
fn comparison_section_at_end_of_file() {
    let content = "\
## Comparison to deprecated changelist

### Types
All types covered.
";
    let section = find_comparison_section(content).unwrap();
    assert!(section.contains("### Types"));
    assert!(section.contains("All types covered."));
}

// -----------------------------------------------------------------------
// the headers and the bare title
// -----------------------------------------------------------------------

#[test]
fn extracts_h2_headers() {
    let content = "\
## Overview
text
## Storage types
text
### Not this one
## Final notes
";
    let headers = extract_h2_headers(content);
    assert_eq!(headers, vec!["Overview", "Storage types", "Final notes"]);
}

#[test]
fn extracts_h3_lowercase() {
    let content = "\
### Overview
### Storage Types
### final notes
";
    let headers = extract_h3_headers_lowercase(content);
    assert_eq!(headers, vec!["overview", "storage types", "final notes"]);
}

/// A stub retired beside a lock owes nothing, whatever the status of the changelist beside it,
/// since `unlock` can withdraw that one; a changelist with content still owes the comparison.
#[test]
fn only_a_changelist_with_content_owes_a_comparison() {
    assert!(!owes_a_comparison("# src changelist\n\n"));
    assert!(owes_a_comparison("# src changelist: x\n\nreal\n"));
}

// -----------------------------------------------------------------------
// check_comparison tests
// -----------------------------------------------------------------------

#[test]
fn passes_when_comparison_is_complete() {
    let deprecated = "\
## Overview
Uses `StorageRecord` and `Behavior`.
## Types
The `Marker` type.
";
    let active = "\
## Changes
New approach.

## Comparison to deprecated changelist

### Overview
Changed approach to `StorageRecord` and `Behavior`.

### Types
The `Marker` type was redesigned.
";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    assert!(
        errors.is_empty(),
        "expected no errors, got: {:?}",
        errors.iter().map(|e| &e.message).collect::<Vec<_>>()
    );
}

#[test]
fn fails_when_comparison_section_missing() {
    let deprecated = "## Overview\nSome text.\n";
    let active = "## Changes\nNew approach.\n";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .message
            .contains("missing a `## Comparison to deprecated changelist`")
    );
}

#[test]
fn fails_when_subheader_missing() {
    let deprecated = "\
## Overview
Text.
## Types
More text.
";
    let active = "\
## Comparison to deprecated changelist

### Overview
Covered.
";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    // Missing ### Types
    assert!(errors.iter().any(|e| e.message.contains("### Types")));
}

#[test]
fn fails_when_type_name_missing() {
    let deprecated = "\
## Overview
Uses `StorageRecord` and `Behavior`.
";
    let active = "\
## Comparison to deprecated changelist

### Overview
Only mentions `StorageRecord`.
";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    assert!(errors.iter().any(|e| e.message.contains("`Behavior`")));
}

#[test]
fn subheader_matching_is_case_insensitive() {
    let deprecated = "\
## Storage Types
Text about `Foo`.
";
    let active = "\
## Comparison to deprecated changelist

### storage types
Mentions `Foo`.
";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    assert!(
        errors.is_empty(),
        "expected no errors, got: {:?}",
        errors.iter().map(|e| &e.message).collect::<Vec<_>>()
    );
}

#[test]
fn src_kind_label_in_messages() {
    let deprecated = "## Overview\nText.\n";
    let active = "## Changes\nNew.\n";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.src.md",
        active,
        ClKind::Src,
    );
    assert!(errors[0].message.starts_with("src changelist"));
}

#[test]
fn severity_is_push_gate() {
    let deprecated = "## Overview\nText.\n";
    let active = "## Changes\nNew.\n";
    let errors = check_comparison(
        "old.deprecated.md",
        deprecated,
        "new.doc.md",
        active,
        ClKind::Doc,
    );
    assert!(!errors.is_empty());
    assert_eq!(errors[0].severity, crate::Severity::PUSH_GATE);
}

// -----------------------------------------------------------------------
// the lint's whole run, over a round's directory
// -----------------------------------------------------------------------

const OLD_DOC: &str = "## Overview\nUses `Alpha`.\n## Types\nThe `Marker` type.\n";
const OLD_DOC_2: &str = "## Design\nUses `Beta`.\n";
const OLD_SRC: &str = "## Plan\nBuilds `Gamma`.\n";

const ANSWERS_OLD_DOC: &str = "\
## Comparison to deprecated changelist

### Overview
`Alpha` is gone.

### Types
`Marker` stays.
";

const ANSWERS_OLD_DOC_2: &str = "\
## Comparison to deprecated changelist

### Design
`Beta` is replaced.
";

const ANSWERS_OLD_SRC: &str = "\
## Comparison to deprecated changelist

### Plan
`Gamma` is not built.
";

/// What the lint says over a `design_rounds/` holding `files`, with the SHAME document of the one
/// crate it is given, if any.
fn run(files: &[(&str, &str)], shame: Option<&str>) -> Vec<LintError> {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dr = tmp.path().join("design_rounds");
    fs::create_dir_all(&dr).unwrap();
    for (name, text) in files {
        fs::write(dr.join(name), text).unwrap();
    }
    let mut fixture = LintFixture::new("").with_workspace_root(tmp.path());
    if let Some(shame) = shame {
        fixture = fixture.with_shame_doc(shame);
    }
    let ctx = fixture.ctx();
    DeprecationComparison.check_all(&[("a", &ctx)])
}

fn said(errors: &[LintError]) -> Vec<&str> {
    errors.iter().map(|e| e.message.as_str()).collect()
}

/// With nothing deprecated, or with no live changelist of the kind to answer, nothing is owed; with
/// one, a missing comparison is refused and a complete one passes.
#[test]
fn the_run_refuses_a_live_changelist_with_no_comparison_and_owes_nothing_otherwise() {
    let dep = "202612010900_changelist.doc.deprecated.md";
    let live = "202612020900_changelist.doc.md";

    assert!(run(&[(live, "## Overview\nText.\n")], None).is_empty());
    assert!(
        run(&[(dep, OLD_DOC)], None).is_empty(),
        "no live changelist, no violation"
    );

    let errors = run(&[(dep, OLD_DOC), (live, "## Changes\nNew.\n")], None);
    assert_eq!(errors.len(), 1, "{:?}", said(&errors));
    assert!(
        errors[0]
            .message
            .contains("Comparison to deprecated changelist")
    );

    let errors = run(&[(dep, OLD_DOC), (live, ANSWERS_OLD_DOC)], None);
    assert!(errors.is_empty(), "{:?}", said(&errors));
}

/// The deprecated changelists are read in the order of their numbers, not of the directory's
/// listing: the changelist deprecated second has the earlier id here, so a listing reads it first
/// and finds the first one unanswered.
#[test]
fn the_run_reads_the_deprecated_changelists_by_number_and_not_by_listing() {
    let first = "202612020900_changelist.doc.deprecated.md";
    let second = "202612010900_changelist.doc.deprecated.2.md";
    let live = "202612030900_changelist.doc.md";
    let second_text = format!("{OLD_DOC_2}\n{ANSWERS_OLD_DOC}");

    // The live changelist answers the second, whose own text carries a comparison section, so its
    // section holds a subheader for that one and the names the first held.
    let answers = format!(
        "{ANSWERS_OLD_DOC_2}\n### Comparison to deprecated changelist\n`Alpha` and `Marker` were answered.\n"
    );
    let errors = run(
        &[(first, OLD_DOC), (second, &second_text), (live, &answers)],
        None,
    );
    assert!(errors.is_empty(), "{:?}", said(&errors));

    // Control: the same two texts with the second answering nothing owe the first as well.
    let errors = run(
        &[(first, OLD_DOC), (second, OLD_DOC_2), (live, ANSWERS_OLD_DOC_2)],
        None,
    );
    assert!(!errors.is_empty());
    assert!(
        errors.iter().all(|e| e.message.contains(first)),
        "{:?}",
        said(&errors)
    );
}

/// Each kind has its own live changelist, the active one before the locked one, and each is
/// answered for its own deprecated changelists and no other kind's.
#[test]
fn the_run_answers_each_kind_by_its_own_live_changelist() {
    let doc_dep = "202612010900_changelist.doc.deprecated.md";
    let doc_live = "202612020900_changelist.doc.md";
    let doc_lock = "202612010800_changelist.doc.lock.md";
    let src_dep = "202612010900_changelist.src.deprecated.md";
    let src_lock = "202612020900_changelist.src.lock.md";

    // The doc kind answered, the src kind not: one error, of the src kind, about its lock.
    let errors = run(
        &[
            (doc_dep, OLD_DOC),
            (doc_live, ANSWERS_OLD_DOC),
            (src_dep, OLD_SRC),
            (src_lock, "## Plan\nSame.\n"),
        ],
        None,
    );
    assert_eq!(errors.len(), 1, "{:?}", said(&errors));
    assert!(
        errors[0]
            .message
            .starts_with(&format!("src changelist `{src_lock}`")),
        "{:?}",
        said(&errors)
    );
    assert!(errors[0].message.contains(src_dep), "{:?}", said(&errors));

    // The src kind answered, the doc kind not.
    let errors = run(
        &[
            (doc_dep, OLD_DOC),
            (doc_live, "## Changes\nNew.\n"),
            (src_dep, OLD_SRC),
            (src_lock, ANSWERS_OLD_SRC),
        ],
        None,
    );
    assert_eq!(errors.len(), 1, "{:?}", said(&errors));
    assert!(
        errors[0]
            .message
            .starts_with(&format!("doc changelist `{doc_live}`")),
        "{:?}",
        said(&errors)
    );

    // The active changelist answers before the locked one beside it.
    let errors = run(
        &[
            (doc_dep, OLD_DOC),
            (doc_lock, "## Changes\nNothing.\n"),
            (doc_live, ANSWERS_OLD_DOC),
        ],
        None,
    );
    assert!(errors.is_empty(), "{:?}", said(&errors));
}

/// The SHAME entry that waives a finding is keyed by the live changelist's name, and waives that
/// kind alone.
#[test]
fn a_shame_entry_keyed_by_the_live_changelist_waives_its_own_kind_only() {
    let doc_dep = "202612010900_changelist.doc.deprecated.md";
    let doc_live = "202612020900_changelist.doc.md";
    let src_dep = "202612010900_changelist.src.deprecated.md";
    let src_live = "202612020900_changelist.src.md";
    let files = [
        (doc_dep, OLD_DOC),
        (doc_live, "## Changes\nNew.\n"),
        (src_dep, OLD_SRC),
        (src_live, "## Plan\nSame.\n"),
    ];
    let words = "It stays until the next round answers it, because the two crates that build \
                 on it still read the old text and moving them takes a round of its own, which \
                 is planned for after the present one lands, and until then nothing new is \
                 built on top of it and the old text is read exactly as it was written, with no \
                 part of it changed or left out by anyone in between.";
    assert!(words.split_whitespace().count() >= 50);
    let shame = format!("# shame\n\n## {doc_live}\n\n{words}\n");

    let errors = run(&files, None);
    assert_eq!(errors.len(), 2, "{:?}", said(&errors));

    let errors = run(&files, Some(&shame));
    assert_eq!(errors.len(), 1, "{:?}", said(&errors));
    assert!(
        errors[0].message.starts_with("src changelist"),
        "{:?}",
        said(&errors)
    );

    // The key is the whole of a heading: an entry under a longer name that begins with it, or under
    // a deeper heading that holds it, waives nothing.
    for heading in [format!("## {doc_live}.old"), format!("### {doc_live}")] {
        let shame = format!("# shame\n\n## Other\n\n{heading}\n\n{words}\n");
        let errors = run(&files, Some(&shame));
        assert_eq!(errors.len(), 2, "{heading}: {:?}", said(&errors));
    }
}
