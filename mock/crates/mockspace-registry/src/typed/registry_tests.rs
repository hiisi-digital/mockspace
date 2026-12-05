//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rules over the whole set, over planted cases.

use super::super::carrier::Place;
use super::super::decl::Layer;
use super::super::kinds::Kinds;
use super::super::refusal::Refusal;
use super::super::row::{Origin, RowId};
use super::super::table::Table;
use super::super::text::TextView;
use super::super::value::Value;
use super::{Closed, Registry};

const KINDS: &str = "
[[registry.namespace]]
key = \"area\"

[[registry.namespace]]
key = \"note\"
[[registry.namespace.field]]
name = \"n\"
type = \"integer\"

[[registry.namespace]]
key = \"question\"
path = \"area\"
[[registry.namespace.field]]
name = \"area\"
type = \"area\"
required = true
[[registry.namespace.field]]
name = \"status\"
type = \"string\"
";

fn read(files: &[(&Origin, &str, &str)]) -> Registry<Closed> {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "test",
        text:  KINDS,
    }]);
    assert!(refused.is_empty(), "{refused:?}");
    let mut reg = Registry::new(kinds);
    for (origin, path, text) in files {
        reg.gather(origin, &Table, path, text.as_bytes());
    }
    reg.close()
}

fn id(kind: &str, key: &str) -> RowId {
    RowId::new(Origin::Own, kind.into(), key.into())
}

fn kinds_of(reg: &Registry<Closed>) -> Vec<&'static str> {
    reg.refusals().iter().map(Refusal::kind).collect()
}

#[test]
fn one_id_read_twice_is_refused_naming_every_place_across_files_and_gives_no_row() {
    let row = "[[note]]\nid = \"a\"\nn = 1\n";
    let reg = read(&[(&Origin::Own, "x.toml", row), (&Origin::Own, "deep/y.toml", row)]);
    assert_eq!(reg.refusals(), [Refusal::DuplicateId {
        id:     id("note", "a"),
        places: vec![Place::new("x.toml", 1), Place::new("deep/y.toml", 1)],
    }]);
    assert!(reg.row("note", "a").is_none());
    assert_eq!(reg.withheld().collect::<Vec<_>>(), [&id("note", "a")]);
}

#[test]
fn a_second_copy_refused_for_a_field_still_counts_as_a_copy_of_its_id() {
    let reg = read(&[(
        &Origin::Own,
        "x.toml",
        "[[note]]\nid = \"a\"\nn = 1\n[[note]]\nid = \"a\"\nn = \"one\"\n",
    )]);
    assert_eq!(kinds_of(&reg), ["wrong-type", "duplicate-id"]);
    assert!(reg.rows().next().is_none());
}

#[test]
fn the_same_key_under_two_origins_is_two_rows() {
    let row = "[[note]]\nid = \"a\"\nn = 1\n";
    let other = Origin::Named("elsewhere".into());
    let reg = read(&[(&Origin::Own, "x.toml", row), (&other, "x.toml", row)]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    assert!(reg.row("note", "a").is_some());
    assert!(reg.row_of(&other, "note", "a").is_some());
    assert_eq!(reg.rows().count(), 2);
}

#[test]
fn the_prefix_rule_finds_a_branch_past_a_key_that_sorts_between() {
    let text = "[[note]]\nid = \"a\"\n[[note]]\nid = \"a0\"\n[[note]]\nid = \"a::b\"\n";
    let reg = read(&[(&Origin::Own, "x.toml", text)]);
    assert_eq!(reg.refusals(), [Refusal::IdIsABranch {
        id:     id("note", "a"),
        of:     id("note", "a::b"),
        places: vec![Place::new("x.toml", 1), Place::new("x.toml", 5)],
    }]);
    assert_eq!(
        reg.rows()
            .map(|r| r.id().key().to_string())
            .collect::<Vec<_>>(),
        ["a0"]
    );
}

#[test]
fn a_key_folds_its_leading_names_into_the_path_fields_and_a_written_one_is_refused() {
    let text = "[[area]]\nid = \"engine\"\n";
    let qs = "[[question]]\nid = \"engine::core::allowed\"\nstatus = \"open\"\n";
    let reg = read(&[(&Origin::Own, "a.toml", text), (&Origin::Own, "q.toml", qs)]);
    assert_eq!(kinds_of(&reg), ["unfoldable-id"], "{:?}", reg.refusals());
    let q = reg.row("question", "engine::core::allowed");
    assert!(
        q.is_none(),
        "`engine::core` is no key of `area`, so the key has no reading"
    );
    let reg = read(&[
        (&Origin::Own, "a.toml", "[[area]]\nid = \"engine\"\n"),
        (
            &Origin::Own,
            "q.toml",
            "[[question]]\nid = \"engine::allowed\"\n",
        ),
    ]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    let q = reg.row("question", "engine::allowed").expect("folded");
    assert_eq!(q.field("area"), Some(&Value::Row("engine".into())));
    let reg = read(&[
        (&Origin::Own, "a.toml", text),
        (
            &Origin::Own,
            "q.toml",
            "[[question]]\nid = \"engine::allowed\"\narea = \"engine\"\n",
        ),
    ]);
    assert_eq!(
        kinds_of(&reg),
        ["folded-field-written"],
        "{:?}",
        reg.refusals()
    );
}

#[test]
fn a_key_with_no_reading_or_with_two_is_unfoldable() {
    let reg = read(&[(
        &Origin::Own,
        "q.toml",
        "[[question]]\nid = \"nowhere::allowed\"\n",
    )]);
    assert_eq!(reg.refusals(), [Refusal::UnfoldableId {
        id:       id("question", "nowhere::allowed"),
        readings: 0,
        place:    Place::new("q.toml", 1),
    }]);
    assert!(reg.rows().next().is_none());
}

#[test]
fn a_key_folds_through_a_target_refused_for_a_field_and_the_fold_is_within_its_origin() {
    let areas = "[[area]]\nid = \"engine\"\nstray = 1\n";
    let reg = read(&[
        (&Origin::Own, "a.toml", areas),
        (
            &Origin::Own,
            "q.toml",
            "[[question]]\nid = \"engine::allowed\"\n",
        ),
    ]);
    assert_eq!(
        kinds_of(&reg),
        ["undeclared-field"],
        "the question still folds: {:?}",
        reg.refusals()
    );
    assert!(reg.row("question", "engine::allowed").is_some());
    let other = Origin::Named("elsewhere".into());
    let reg = read(&[
        (&other, "a.toml", "[[area]]\nid = \"engine\"\n"),
        (
            &Origin::Own,
            "q.toml",
            "[[question]]\nid = \"engine::allowed\"\n",
        ),
    ]);
    assert_eq!(kinds_of(&reg), ["unfoldable-id"]);
}

#[test]
fn the_text_view_gives_todays_strings() {
    let reg = read(&[(
        &Origin::Own,
        "x.toml",
        "[[note]]\nid = \"a\"\nn = 3\n[[vocab]]\nid = \"m\"\nname = \"M\"\nwhat = \"{{ reg::note::a }}\"\n",
    )]);
    let view = TextView::of(&reg);
    let rows: Vec<(String, Vec<(String, String)>)> = view
        .iter()
        .map(|(q, r)| (q.to_string(), r.fields.clone().into_iter().collect()))
        .collect();
    assert_eq!(rows, [
        ("note::a".to_string(), vec![(
            "n".to_string(),
            "3".to_string()
        )]),
        ("vocab::m".to_string(), vec![
            ("name".into(), "M".into()),
            ("what".into(), "{{ reg::note::a }}".into())
        ]),
    ]);
}

/// Rows written under a kind's key as declared, a hyphen and a capital in it, are read under the
/// folded kind, and a reference's root written as declared reaches them.
#[test]
fn rows_written_under_a_hyphenated_key_are_read_under_the_folded_kind() {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"Ikiuni-Renderer\"\n[[registry.namespace.field]]\nname = \"n\"\ntype = \"string\"\n",
    }]);
    assert!(refused.is_empty(), "{refused:?}");
    let mut reg = Registry::new(kinds);
    reg.gather(
        &Origin::Own,
        &Table,
        "a.toml",
        b"[[Ikiuni-Renderer]]\nid = \"a_row\"\nn = \"x\"\n",
    );
    let reg = reg.close();
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    assert!(reg.row("ikiuni_renderer", "a_row").is_some());
    assert!(
        reg.row("Ikiuni-Renderer", "a_row").is_some(),
        "the kind as declared reaches the row"
    );
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), [
        "ikiuni_renderer::a_row"
    ]);
}

/// Every key that is a proper prefix of another of its kind is a branch, held against every open
/// prefix and not its neighbour alone: `a` with `a::b` and `a::c`, and `b` with `b::c::d` and
/// `b::e`, are all withheld, and `x::y`, a prefix of nothing and extending nothing, stands.
#[test]
fn every_branch_is_found_with_several_extensions_at_several_depths() {
    let keys = ["a", "a::b", "a::c", "b", "b::c::d", "b::e", "x::y"];
    let text: String = keys
        .iter()
        .map(|k| format!("[[note]]\nid = \"{k}\"\n"))
        .collect();
    let reg = read(&[(&Origin::Own, "x.toml", &text)]);
    let withheld: Vec<&str> = reg.withheld().map(RowId::key).collect();
    assert_eq!(
        withheld,
        ["a", "a::b", "a::c", "b", "b::c::d", "b::e"],
        "{:?}",
        reg.refusals()
    );
    assert!(
        kinds_of(&reg).iter().all(|k| *k == "id-is-a-branch"),
        "{:?}",
        reg.refusals()
    );
    assert_eq!(
        reg.rows()
            .map(|r| r.id().key().to_string())
            .collect::<Vec<_>>(),
        ["x::y"]
    );
}

/// A chain of prefixes, each the prefix of the next, is a branch at every step: `a` of `a::b` and
/// `a::b` of `a::b::c`, so all three are withheld and each pair is named once.
#[test]
fn a_chain_of_prefixes_is_a_branch_at_every_step() {
    let text = "[[note]]\nid = \"a\"\n[[note]]\nid = \"a::b\"\n[[note]]\nid = \"a::b::c\"\n";
    let reg = read(&[(&Origin::Own, "x.toml", text)]);
    assert_eq!(reg.refusals(), [
        Refusal::IdIsABranch {
            id:     id("note", "a"),
            of:     id("note", "a::b"),
            places: vec![Place::new("x.toml", 1), Place::new("x.toml", 3)],
        },
        Refusal::IdIsABranch {
            id:     id("note", "a::b"),
            of:     id("note", "a::b::c"),
            places: vec![Place::new("x.toml", 3), Place::new("x.toml", 5)],
        },
    ]);
    assert_eq!(reg.withheld().map(RowId::key).collect::<Vec<_>>(), [
        "a", "a::b", "a::b::c"
    ]);
    assert!(reg.rows().next().is_none());
}

/// A key is a prefix of another only within its own kind: `a` of `area` and `a::b` of `note`, which
/// sort next to each other, are two rows and no branch.
#[test]
fn the_same_prefix_in_two_kinds_is_no_branch() {
    let text = "[[area]]\nid = \"a\"\n[[note]]\nid = \"a::b\"\n";
    let reg = read(&[(&Origin::Own, "x.toml", text)]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    assert!(reg.row("area", "a").is_some());
    assert!(reg.row("note", "a::b").is_some());
    assert_eq!(reg.rows().count(), 2);
}

/// A row filed in the text view under a hyphenated kind is reached under the kind as declared and
/// as folded, however it was filed: put in, lent, or its fields replaced.
#[test]
fn a_row_filed_under_a_hyphenated_kind_is_reached_both_ways() {
    use std::collections::BTreeMap;

    use super::super::text::TextRow;
    let row = |n: &str| {
        TextRow {
            kind: "ikiuni-renderer".into(),
            key: "a_row".into(),
            fields: [("n".to_string(), n.to_string())].into_iter().collect(),
            ..TextRow::default()
        }
    };
    let n_of = |v: &TextView, q: &str| v.get(q).map(|r| r.fields["n"].clone());
    let mut view = TextView::default();
    view.insert(row("1"));
    for q in ["ikiuni-renderer::a_row", "ikiuni_renderer::a_row"] {
        assert_eq!(n_of(&view, q).as_deref(), Some("1"), "{q}");
    }
    assert_eq!(
        view.rows_of("ikiuni-renderer"),
        view.rows_of("ikiuni_renderer")
    );
    assert_eq!(view.rows_of("ikiuni_renderer").len(), 1);

    let fields: BTreeMap<String, String> =
        [("n".to_string(), "2".to_string())].into_iter().collect();
    view.set_fields("ikiuni-renderer::a_row", fields);
    assert_eq!(n_of(&view, "ikiuni_renderer::a_row").as_deref(), Some("2"));

    let mut lent = view.index_only();
    lent.lend_row("ikiuni-renderer::a_row".into(), row("3"));
    for q in ["ikiuni-renderer::a_row", "ikiuni_renderer::a_row"] {
        assert_eq!(n_of(&lent, q).as_deref(), Some("3"), "{q}");
    }
}

/// A lent row's own kind is folded as an inserted one's is, so its `qualified` is the key it is
/// filed under.
#[test]
fn a_lent_row_names_the_kind_it_is_filed_under() {
    use super::super::text::TextRow;
    let mut lent = TextView::default().index_only();
    lent.lend_row("ikiuni-renderer::a_row".into(), TextRow {
        kind: "ikiuni-renderer".into(),
        key: "a_row".into(),
        ..TextRow::default()
    });
    let (q, row) = lent.iter().next().expect("the lent row");
    assert_eq!(row.qualified(), q);
    assert_eq!(row.kind, "ikiuni_renderer");
}
