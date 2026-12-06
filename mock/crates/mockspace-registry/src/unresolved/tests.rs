//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A reference to a row that answers nothing, held to its finding in each place it is written,
//! each case with the one that must stay quiet.

use std::collections::BTreeMap;
use std::path::Path;

use super::*;
use crate::typed::{Closed, Kinds, Layer, Registry, Table};

pub(super) const DECLARED: &str = r#"
[[registry.namespace]]
key = "slot"

[[registry.namespace]]
key = "answer"
[[registry.namespace.field]]
name = "slot"
type = "slot"

[[registry.namespace]]
key = "law"
[[registry.namespace.field]]
name = "rests_on"
type = "ref[]"
[[registry.namespace.field]]
name = "text"
type = "string"
"#;

pub(super) const ROWS: &str = "[[slot]]\nid = \"display\"\n\n[[answer]]\nid = \"niri\"\nslot = \"display\"\n\n\
                    [[reference]]\nid = \"paper\"\ntitle = \"A paper\"\n";

pub(super) fn kinds() -> Kinds {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  DECLARED,
    }]);
    assert!(
        refused.is_empty(),
        "control: the declarations are fit: {refused:?}"
    );
    kinds
}

/// A registry of `ROWS` and `more`, closed, in a space named `home`.
pub(super) fn registry(more: &str) -> Registry<Closed> {
    let mut reg = Registry::new(kinds());
    let text = format!("{ROWS}\n{more}");
    reg.gather(&Origin::Own, &Table, "a.toml", text.as_bytes());
    let closed = reg.close();
    assert!(
        closed.refusals().is_empty(),
        "control: the rows are fit: {:?}",
        closed.refusals()
    );
    closed
}

pub(super) fn roots() -> BTreeMap<String, String> {
    [("mock", "mock"), ("live", ".")]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// What `more`, rows added to the control rows, reports of its rows.
pub(super) fn in_rows(more: &str) -> Vec<RegistryFinding> {
    let closed = registry(more);
    let resolver = Resolver::new(&closed, Some("home"), &["mock", "live", "crates", "reg"]);
    let view = TextView::of(&closed);
    let text = format!("{ROWS}\n{more}");
    let read = |p: &Path| (p == Path::new("a.toml")).then(|| text.clone());
    References::new(&resolver, &view, &roots()).in_rows(&kinds(), &read)
}

/// What `text`, a template or a document, reports of itself.
pub(super) fn in_text(text: &str) -> Vec<RegistryFinding> {
    let closed = registry("");
    let resolver = Resolver::new(&closed, Some("home"), &["mock", "live", "crates", "reg"]);
    let view = TextView::of(&closed);
    References::new(&resolver, &view, &roots()).in_text(Path::new("t.md"), text)
}

pub(super) fn kinds_of(found: &[RegistryFinding]) -> Vec<&str> {
    found.iter().map(|f| f.kind).collect()
}

#[test]
fn the_control_rows_and_texts_report_nothing() {
    assert!(in_rows("").is_empty());
    let text = "{{ slot::display }} {{ answer::niri::slot }} {{ reg::slot::display }} {{ slot }}\n";
    assert!(in_text(text).is_empty());
}

#[test]
fn a_dangling_key_in_a_typed_field_is_reported_at_the_line_of_its_value() {
    let found = in_rows("[[answer]]\nid = \"sway\"\nslot = \"nosuch\"\n");
    assert_eq!(kinds_of(&found), ["unresolved-reference"], "{found:?}");
    assert!(
        found[0].message.contains("slot::nosuch"),
        "{}",
        found[0].message
    );
    assert_eq!(found[0].source.as_deref(), Some(Path::new("a.toml")));
    assert_eq!(found[0].line, Some(14));
}

#[test]
fn a_key_a_row_is_close_to_is_named_in_the_finding() {
    let found = in_rows("[[answer]]\nid = \"sway\"\nslot = \"displa\"\n");
    assert!(
        found[0].message.contains("Did you mean `display`?"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_link_naming_no_row_is_reported_and_one_naming_a_row_is_not() {
    let found = in_rows("[[law]]\nid = \"a\"\nrests_on = [\"slot::display\", \"slot::nosuch\"]\n");
    assert_eq!(kinds_of(&found), ["unresolved-reference"], "{found:?}");
    assert!(
        found[0].message.contains("slot::nosuch"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_namespace_nothing_declares_in_a_link_is_reported_by_the_resolver() {
    let found = in_rows("[[law]]\nid = \"a\"\nrests_on = [\"nosuch::display\"]\n");
    assert_eq!(kinds_of(&found), ["unresolved-reference"], "{found:?}");
    assert!(
        found[0]
            .message
            .contains("`nosuch` names no space and no kind"),
        "{}",
        found[0].message
    );
}

#[test]
fn an_item_naming_a_root_or_three_names_is_a_citation_and_is_not_read_here() {
    let found = in_rows(
        "[[law]]\nid = \"a\"\nrests_on = [\"mock::page\", \"mock::a::b\", \"far::a::b\"]\n",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_placeholder_in_a_string_field_is_read_at_its_row() {
    let found = in_rows(
        "[[law]]\nid = \"a\"\ntext = \"see {{ slot::nosuch }} and {{ nosuch::display }}\"\n",
    );
    assert_eq!(
        kinds_of(&found),
        ["unresolved-reference", "unresolved-reference"],
        "{found:?}"
    );
    // The line of the placeholder, which is the line of the field.
    assert!(found.iter().all(|f| f.line == Some(14)), "{found:?}");
    let ok = in_rows("[[law]]\nid = \"a\"\ntext = \"see {{ slot::display }}\"\n");
    assert!(ok.is_empty(), "{ok:?}");
}

#[test]
fn a_dangling_slug_and_an_undeclared_namespace_in_a_text_are_reported_at_their_lines() {
    let text = "one\n\nsee {{ slot::nosuch }}\nand {{ nosuch::display }} here\n";
    let found = in_text(text);
    assert_eq!(
        kinds_of(&found),
        ["unresolved-reference", "unresolved-reference"],
        "{found:?}"
    );
    assert_eq!(found[0].line, Some(3));
    assert_eq!(found[1].line, Some(4));
    assert!(
        found[0]
            .message
            .starts_with("{{ slot::nosuch }} does not resolve")
    );
    assert_eq!(found[0].source.as_deref(), Some(Path::new("t.md")));
}

#[test]
fn a_fenced_block_and_a_one_line_code_span_are_left_alone_in_any_text() {
    let fenced = "```\n{{ slot::nosuch }}\n```\n~~~\n{{ slot::nosuch }}\n~~~\n";
    assert!(in_text(fenced).is_empty());
    let span = "an example `{{ slot::nosuch }}` and ``{{ slot::nosuch }}`` here\n";
    assert!(in_text(span).is_empty());
    let after = "`code` then {{ slot::nosuch }} and `a` b\n";
    assert_eq!(in_text(after).len(), 1);
    let unclosed = "a ` then {{ slot::nosuch }}\n";
    assert_eq!(in_text(unclosed).len(), 1);
}

#[test]
fn what_is_no_reference_to_a_row_and_no_refused_text_is_not_read() {
    for text in [
        "{{ abi_count }}",
        "{{ crates::mockspace_registry }}",
        "{{ mock::notes::page }}",
        "{{ live::src::lib }}",
        "{{ reg }}",
        "{{ }}",
    ] {
        let found = in_text(text);
        assert!(found.is_empty(), "`{text}` was read: {found:?}");
    }
}

#[test]
fn a_text_the_standard_refuses_is_a_finding_naming_the_migration() {
    for text in [
        "{{ a::B }}",
        "{{ a b }}",
        "{{ reg::Slot::NoSuch }}",
        "{{ mock::notes::#page }}",
        "{{ pathof(Slot::display) }}",
    ] {
        let found = in_text(text);
        assert_eq!(
            kinds_of(&found),
            ["unresolved-reference"],
            "`{text}`: {found:?}"
        );
        assert!(
            found[0]
                .message
                .contains("`cargo mock migrate references-to-letkajenkka`"),
            "`{text}`: {}",
            found[0].message
        );
    }
    // The control: the same rows in the standard's spelling.
    assert!(in_text("{{ reg::slot::display }} {{ pathof(slot::display) }}").is_empty());
    let found = in_rows("[[law]]\nid = \"a\"\ntext = \"see {{ reg::Slot::NoSuch }}\"\n");
    assert_eq!(kinds_of(&found), ["unresolved-reference"], "{found:?}");
    assert!(
        found[0].message.contains("references-to-letkajenkka"),
        "{found:?}"
    );
}

#[test]
fn the_registry_root_an_operation_and_a_chain_are_taken_off_before_the_path_is_asked() {
    for text in [
        "{{ reg::slot::nosuch }}",
        "{{ pathof(slot::nosuch) }}",
        "{{ sourcesof(slot::nosuch) }}",
        "{{ refsto(slot::nosuch) }}",
        "{{ pathof(slot::nosuch).dir() }}",
    ] {
        assert_eq!(in_text(text).len(), 1, "`{text}` was not read");
    }
    for text in [
        "{{ pathof(slot::display) }}",
        "{{ refsto(slot::display) }}",
        "{{ pathof(slot::display).dir() }}",
        "{{ pathof(crates::mockspace_registry) }}",
    ] {
        let found = in_text(text);
        assert!(found.is_empty(), "`{text}` was read: {found:?}");
    }
}

#[test]
fn a_field_a_kind_does_not_declare_is_a_miss_and_the_computed_ones_are_not() {
    let found = in_text("{{ slot::display::nosuch }}");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("has no field `nosuch`"),
        "{}",
        found[0].message
    );
    for computed in ["{{ slot::display::id }}", "{{ reg::reference::paper::citation }}"] {
        let found = in_text(computed);
        assert!(found.is_empty(), "`{computed}` was read: {found:?}");
    }
}
