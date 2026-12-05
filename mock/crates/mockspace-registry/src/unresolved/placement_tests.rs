//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a reference that answers nothing is said to stand, and which reader says it: the line of
//! each placeholder, the way an example is left unread, and the one answer of whether an item of a
//! `ref` field is the resolver's.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::tests::{ROWS, in_rows, in_text, kinds, kinds_of, registry};
use super::*;

/// The line the rows added to the control rows start on.
const FIRST: u32 = 12;

fn lines_of(found: &[RegistryFinding]) -> Vec<Option<u32>> {
    found.iter().map(|f| f.line).collect()
}

#[test]
fn two_placeholders_on_two_lines_of_one_row_are_each_at_their_own_line() {
    let found = in_rows(
        "[[law]]\nid = \"a\"\ntext = \"\"\"\nfirst {{ slot::nosuch }}\nsecond\nthird {{ slot::nosuch2 }}\n\"\"\"\n",
    );
    assert_eq!(kinds_of(&found), ["unresolved-reference"; 2], "{found:?}");
    assert_eq!(
        lines_of(&found),
        [Some(FIRST + 3), Some(FIRST + 5)],
        "{found:?}"
    );
}

#[test]
fn the_same_placeholder_written_twice_in_a_field_is_at_each_of_its_lines() {
    let found = in_rows(
        "[[law]]\nid = \"a\"\ntext = \"\"\"\n{{ slot::nosuch }}\nand {{ slot::nosuch }}\n\"\"\"\n",
    );
    assert_eq!(
        lines_of(&found),
        [Some(FIRST + 3), Some(FIRST + 4)],
        "{found:?}"
    );
}

#[test]
fn a_placeholder_in_a_line_string_is_at_the_line_of_its_field() {
    let found = in_rows("[[law]]\nid = \"a\"\nrests_on = []\ntext = \"see {{ slot::nosuch }}\"\n");
    assert_eq!(lines_of(&found), [Some(FIRST + 3)], "{found:?}");
}

#[test]
fn a_finding_names_the_first_line_of_the_row_where_the_text_of_its_file_is_not_to_be_had() {
    let closed = registry("[[law]]\nid = \"a\"\ntext = \"\"\"\n\n{{ slot::nosuch }}\n\"\"\"\n");
    let resolver = Resolver::new(&closed, Some("home"), &["mock", "live", "crates", "reg"]);
    let view = TextView::of(&closed);
    let none = |_: &Path| None;
    let found = References::new(&resolver, &view, &super::tests::roots()).in_rows(&kinds(), &none);
    assert_eq!(lines_of(&found), [Some(FIRST)], "{found:?}");
}

#[test]
fn front_matter_before_the_first_placeholder_counts_as_lines() {
    let text = "---\ntitle: a note\n---\n\nsee {{ slot::nosuch }}\n";
    for reading in [Reading::Template, Reading::Document] {
        let found = in_text(text, reading);
        assert_eq!(lines_of(&found), [Some(5)], "{reading:?}: {found:?}");
    }
}

#[test]
fn an_escaped_brace_leaves_an_example_unread_in_a_document_only() {
    let text = "write \\{{ slot::nosuch }} to cite\n";
    assert!(in_text(text, Reading::Document).is_empty());
    assert_eq!(in_text(text, Reading::Template).len(), 1);
    let beside = "\\{{ slot::nosuch }} and {{ slot::nosuch }}\n";
    assert_eq!(in_text(beside, Reading::Document).len(), 1);
}

#[test]
fn a_placeholder_split_over_two_lines_is_no_placeholder() {
    let text = "see {{ slot::\nnosuch }} here\n";
    for reading in [Reading::Template, Reading::Document] {
        let found = in_text(text, reading);
        assert!(found.is_empty(), "{reading:?}: {found:?}");
    }
}

#[test]
fn a_template_that_documents_the_syntax_holds_its_examples_in_a_fenced_block() {
    let text = "How to cite:\n\n```\n{{ slot::nosuch }}\n```\n\nand {{ slot::display }}\n";
    assert!(in_text(text, Reading::Template).is_empty());
    let span = "How to cite: `{{ slot::nosuch }}`\n";
    assert_eq!(in_text(span, Reading::Template).len(), 1);
    assert!(in_text(span, Reading::Document).is_empty());
}

#[test]
fn the_fields_the_renderer_computes_are_the_resolvers_to_say() {
    for computed in [
        "{{ slot::display::id }}",
        "{{ reference::paper::id }}",
        "{{ reference::paper::citation }}",
    ] {
        assert!(
            in_text(computed, Reading::Template).is_empty(),
            "{computed}"
        );
    }
    let found = in_text("{{ slot::display::citation }}", Reading::Template);
    assert_eq!(
        found.len(),
        1,
        "citation is the renderer's only on a `reference` row: {found:?}"
    );
}

/// An item of a `ref` field is the resolver's or the citation reader's, and exactly one of the two
/// readers takes it, whatever the spelling of the root it starts with.
#[test]
fn a_root_keyed_with_a_hyphen_is_read_by_one_reader_whatever_its_spelling() {
    let roots: BTreeMap<String, String> = [("my-root".to_string(), "mine".to_string())]
        .into_iter()
        .collect();
    for item in ["my_root::notes", "my-root::notes", "no_root::notes", "slot::nosuch"] {
        let more = format!("[[law]]\nid = \"a\"\nrests_on = [\"{item}\"]\n");
        let closed = registry(&more);
        let resolver = Resolver::new(&closed, Some("home"), &["my-root", "crates", "reg"]);
        let view = TextView::of(&closed);
        let text = format!("{ROWS}\n{more}");
        let read = |p: &Path| (p == Path::new("a.toml")).then(|| text.clone());
        let by_resolver = References::new(&resolver, &view, &roots).in_rows(&kinds(), &read);
        let by_citation =
            crate::validate_provenance(Path::new("."), &roots, &BTreeSet::new(), &view, &kinds());
        let (a, b) = (kinds_of(&by_resolver), kinds_of(&by_citation));
        assert_eq!(
            a.len() + b.len(),
            1,
            "`{item}` is said once, not by both nor by neither: {a:?} and {b:?}"
        );
    }
}
