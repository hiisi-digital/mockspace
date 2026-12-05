//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The four checks: what each reports, and the control proving it does not
//! report the same thing everywhere.
//!
//! The rendering and query paths are in `render_tests`, which shares these
//! helpers.

use super::*;

/// One kind's declaration, as a layer writes it.
pub(super) fn ns(key: &str, fields: &[(&str, &str)]) -> String {
    let mut out = format!("[[registry.namespace]]\nkey = \"{key}\"\n");
    for (name, ty) in fields {
        out.push_str(&format!(
            "[[registry.namespace.field]]\nname = \"{name}\"\ntype = \"{ty}\"\n"
        ));
    }
    out
}

/// What the declarations given, as one layer, fold and check into.
pub(super) fn folded(decls: &[String]) -> (Kinds, Vec<Refusal>) {
    let text = decls.join("\n");
    Kinds::from_layers(&[Layer {
        label: "t",
        text:  &text,
    }])
}

/// The kinds of declarations a test holds fit.
pub(super) fn kinds_of(decls: &[String]) -> Kinds {
    let (kinds, refused) = folded(decls);
    assert!(
        refused.is_empty(),
        "control: the declarations are fit: {refused:?}"
    );
    kinds
}

/// The finding kinds the declarations given are refused as.
pub(super) fn refused(decls: &[String]) -> Vec<&'static str> {
    folded(decls).1.iter().map(Refusal::kind).collect()
}

/// A registry of several rows across several namespaces, which the shared
/// single-row helper cannot express and every check here needs.
pub(super) fn reg(rows: &[(&str, &str, &[(&str, &str)])]) -> TextView {
    let mut reg = TextView::default();
    for (namespace, slug, fields) in rows {
        let row = TextRow {
            key:    (*slug).into(),
            kind:   crate::typed::fold_name(namespace),
            source: PathBuf::from("t.toml"),
            line:   1,
            fields: fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        reg.insert(row);
    }
    reg
}

pub(super) fn kinds(found: &[RegistryFinding]) -> Vec<&str> {
    found.iter().map(|f| f.kind).collect()
}

/// The registry `view` stands for, written as the file its rows would be and read back, so a test
/// that holds rows as text can ask the resolver about them.
fn closed_of(view: &TextView, kinds: &Kinds) -> crate::typed::Registry<crate::typed::Closed> {
    let mut file = String::new();
    for row in view.rows() {
        file.push_str(&format!("[[{}]]\nid = \"{}\"\n", row.kind, row.key));
        for (name, value) in &row.fields {
            let list = kinds
                .get(&row.kind)
                .and_then(|k| k.field(name))
                .is_some_and(|f| f.ty.list);
            if list {
                let items: Vec<String> = value
                    .split(", ")
                    .filter(|i| !i.trim().is_empty())
                    .map(|i| format!("\"{}\"", i.trim()))
                    .collect();
                file.push_str(&format!("{name} = [{}]\n", items.join(", ")));
            } else {
                file.push_str(&format!("{name} = \"{value}\"\n"));
            }
        }
        file.push('\n');
    }
    let mut reg = crate::typed::Registry::new(kinds.clone());
    reg.gather(
        &crate::typed::Origin::Own,
        &crate::typed::Table,
        "t.toml",
        file.as_bytes(),
    );
    reg.close()
}

/// What the reader of references to rows reports of the rows of `view`, asked of the resolver.
pub(super) fn unresolved(view: &TextView, kinds: &Kinds) -> Vec<RegistryFinding> {
    let closed = closed_of(view, kinds);
    let resolver = crate::Resolver::new(&closed, Some("home"), &[]);
    let text = TextView::of(&closed);
    crate::References::new(&resolver, &text, &BTreeMap::new())
        .in_rows(kinds, &crate::unresolved::from_disk)
}

#[test]
fn a_slug_naming_a_row_that_exists_is_accepted() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "display")])]);
    assert!(
        unresolved(&r, &nss).is_empty(),
        "a reference to a row that exists must be accepted"
    );
}

/// The case that must fail. Without it the test above is equally consistent
/// with a validator that reports nothing at all, which is what an earlier
/// draft of this module was: `row_reference_fields` returned an empty map
/// because it filtered on `is_reference_type` rather than on the namespace
/// set, and every reference in the corpus passed.
#[test]
fn a_slug_naming_no_row_is_reported() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "audio")])]);
    let found = unresolved(&r, &nss);
    assert_eq!(kinds(&found), ["unresolved-reference"], "{found:?}");
    assert!(
        found[0].message.contains("slot::audio"),
        "the message must name what was not found: {}",
        found[0].message
    );
}

/// The type is what makes a field hold references. The same value in a
/// `string[]` field is prose, and prose that happens to name a row is not a
/// reference to it.
#[test]
fn the_same_bad_value_in_an_untyped_field_is_not_reported() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "string[]")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "audio")])]);
    assert!(
        validate_row_references(&r, &nss).is_empty(),
        "a field declared `string[]` must not be validated as references"
    );
}

/// `evidence = []` is no entries, and it used to be one empty entry.
///
/// A writer wants to distinguish two states: nobody has looked, and somebody
/// looked and there is nothing to point at. Omitting the field says the first
/// and an empty array says the second, which is the whole reason for writing
/// one. Splitting `""` on `", "` yields one empty item, so the second state
/// produced a malformed-reference error per row and only the first was
/// expressible. A project writing the honest form had to delete the
/// distinction to get a clean gate.
#[test]
fn an_explicitly_empty_list_is_no_entries_rather_than_one_empty_one() {
    let nss = kinds_of(&[ns("probe", &[]), ns("law", &[("evidence", "probe[]")])]);
    let r = reg(&[("probe", "the_sweep", &[]), ("law", "associativity", &[("evidence", "")])]);
    assert!(
        validate_row_references(&r, &nss).is_empty(),
        "an empty list says somebody looked and found nothing, which is a claim worth \
         being able to write"
    );
}

/// The control, and the reason the fix is a guard rather than a skip inside
/// the split.
///
/// A stray separator in a non-empty list is still reported. Skipping every
/// empty element would have made a trailing comma silent while a leading one
/// was not, which is the arbitrary difference the original comment exists to
/// prevent, and the fix keeps it by testing the whole value before splitting.
#[test]
fn a_stray_separator_inside_a_real_list_is_still_reported() {
    let nss = kinds_of(&[ns("probe", &[]), ns("law", &[("evidence", "probe[]")])]);
    let r = reg(&[
        ("probe", "the_sweep", &[]),
        ("law", "associativity", &[(
            "evidence",
            "the_sweep, , the_sweep",
        )]),
    ]);
    let found = validate_row_references(&r, &nss);
    assert_eq!(kinds(&found), ["malformed-row-reference"], "{found:?}");
}

/// Whitespace is not content either, since a hand-written list may be spread
/// over lines and arrive here as a blank.
#[test]
fn a_list_holding_only_whitespace_is_also_no_entries() {
    let nss = kinds_of(&[ns("probe", &[]), ns("law", &[("evidence", "probe[]")])]);
    let r = reg(&[("probe", "the_sweep", &[]), ("law", "associativity", &[("evidence", "  ")])]);
    assert!(validate_row_references(&r, &nss).is_empty());
}

#[test]
fn a_qualified_value_is_refused_and_the_message_says_what_to_write() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "slot::display")])]);
    let found = validate_row_references(&r, &nss);
    assert_eq!(kinds(&found), ["malformed-row-reference"], "{found:?}");
    assert!(
        found[0].message.contains("Write `display`"),
        "the message must give the accepted form: {}",
        found[0].message
    );
}

#[test]
fn a_near_miss_names_the_slug_it_is_near() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "compositor", &[]), ("answer", "niri", &[("slot", "compositer")])]);
    let found = unresolved(&r, &nss);
    assert!(
        found[0].message.contains("Did you mean `compositor`?"),
        "{}",
        found[0].message
    );
}

/// The control on the suggestion: two short unrelated slugs must not be
/// offered for each other. The first draft compared against a fixed
/// distance of two and suggested `at` for `on`.
#[test]
fn an_unrelated_slug_is_not_offered_as_a_correction() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "at", &[]), ("answer", "x", &[("slot", "on")])]);
    let found = unresolved(&r, &nss);
    assert!(
        !found[0].message.contains("Did you mean"),
        "an unrelated slug was offered as a correction: {}",
        found[0].message
    );
}

#[test]
fn a_type_naming_nothing_is_reported() {
    let found = refused(&[ns("slot", &[]), ns("answer", &[("slot", "slott")])]);
    assert_eq!(found, ["unknown-field-type"]);
}

#[test]
fn a_type_naming_a_declared_namespace_is_not_reported() {
    assert!(
        refused(&[ns("slot", &[]), ns("answer", &[("slot", "slot"), ("slots", "slot[]")])])
            .is_empty()
    );
}

/// The scalar types, written out rather than read from `SCALARS`.
///
/// Building the fixture from the same constant the check reads makes a
/// closed loop: removing `boolean` from the list would keep this green
/// while turning every `boolean` field in every consumer into a hard error.
/// A literal list is the only version of this test that can disagree with
/// the code.
#[test]
fn every_scalar_type_is_accepted() {
    let literal = ["string", "integer", "boolean", "ref", "date", "time", "datetime", "span"];
    let fields: Vec<(String, String)> = literal
        .iter()
        .flat_map(|t| {
            [((*t).to_string(), (*t).to_string()), (format!("{t}_list"), format!("{t}[]"))]
        })
        .collect();
    let fields: Vec<(&str, &str)> = fields
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    let found = refused(&[ns("answer", &fields)]);
    assert!(found.is_empty(), "a scalar type was reported: {found:?}");
    assert_eq!(
        literal.len(),
        SCALARS.len(),
        "a scalar type was added or removed and this list did not follow"
    );
}

/// Every scalar type shadows, by a literal list as above: the scalar is checked
/// first, so a namespace sharing the name is unreachable by any field.
#[test]
fn a_namespace_named_after_a_scalar_type_is_refused() {
    for name in ["string", "integer", "boolean", "ref", "date", "time", "datetime", "span"] {
        assert_eq!(
            refused(&[ns(name, &[]), ns("answer", &[])]),
            ["namespace-shadows-type"],
            "`{name}` shadows the scalar of that name"
        );
    }
}

/// The control: names that only resemble a scalar type are namespaces.
#[test]
fn a_namespace_resembling_a_scalar_type_is_not_refused() {
    for name in ["slot", "dates", "spans", "timestamp", "datetimes"] {
        assert!(
            refused(&[ns(name, &[])]).is_empty(),
            "`{name}` is not a scalar type"
        );
    }
}

#[test]
fn an_array_field_validates_every_element() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slots", "slot[]")])]);
    let r = reg(&[
        ("slot", "display", &[]),
        ("answer", "niri", &[("slots", "display, audio, input")]),
    ]);
    let found = unresolved(&r, &nss);
    assert_eq!(
        found.len(),
        2,
        "both absent elements must report: {found:?}"
    );
}

#[test]
fn referrers_finds_the_rows_that_point_at_one() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[
        ("slot", "display", &[]),
        ("answer", "niri", &[("slot", "display")]),
        ("answer", "wlr", &[("slot", "display")]),
        ("answer", "pipewire", &[("slot", "audio")]),
    ]);
    assert_eq!(referrers(&r, &nss, "slot::display"), [
        "answer::niri",
        "answer::wlr"
    ]);
}

/// The control: a row holding the same text in an ordinary field is not a
/// referrer. Without this, `referrers` scanning every field would pass the
/// test above and be wrong about every project that writes prose.
#[test]
fn an_untyped_field_holding_the_same_slug_is_not_a_referrer() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("note", "string")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("note", "display")])]);
    assert!(referrers(&r, &nss, "slot::display").is_empty());
}

#[test]
fn a_row_nothing_points_at_has_no_referrers() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[
        ("slot", "display", &[]),
        ("slot", "audio", &[]),
        ("answer", "niri", &[("slot", "display")]),
    ]);
    assert!(
        referrers(&r, &nss, "slot::audio").is_empty(),
        "an unanswered slot is the finding, and it is an empty list"
    );
}

#[test]
fn a_partial_slug_match_is_not_a_referrer() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "display_scaling")])]);
    assert!(
        referrers(&r, &nss, "slot::display").is_empty(),
        "a slug that merely starts with the target must not count"
    );
}

/// The referrers of `q` as the reverse edges give them, which is what the view a lint and a
/// tool are handed is built from.
fn by_edges(r: &TextView, nss: &Kinds, q: &str) -> Vec<String> {
    reverse_edges(r, nss).get(q).cloned().unwrap_or_default()
}

/// The view a lint and a tool are handed must carry the same reverse edges
/// `refsto` computes, or a check and a document disagree about the same data.
#[test]
fn the_reverse_edges_are_the_ones_refsto_computes() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot[]")])]);
    let r = reg(&[
        ("slot", "display", &[]),
        ("slot", "audio", &[]),
        ("answer", "niri", &[("slot", "display")]),
        ("answer", "wlr", &[("slot", "display, audio")]),
    ]);
    assert_eq!(by_edges(&r, &nss, "slot::display"), [
        "answer::niri",
        "answer::wlr"
    ]);
    assert_eq!(by_edges(&r, &nss, "slot::audio"), ["answer::wlr"]);
    // The same question `refsto` answers, from the same data.
    assert_eq!(
        by_edges(&r, &nss, "slot::display"),
        referrers(&r, &nss, "slot::display")
    );
}

/// The control: a field that is not typed as a namespace contributes no edge,
/// so a view built by scanning every field would fail this.
#[test]
fn an_untyped_field_contributes_no_edge_to_the_view() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "string")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "display")])]);
    assert!(
        by_edges(&r, &nss, "slot::display").is_empty(),
        "an ordinary string field must not become a relation"
    );
}

/// A dangling reference is not an edge, and this is the input the two
/// implementations disagreed on.
///
/// `refsto` refuses a target that is not a row, deliberately: a row that does
/// not exist is not a row with no referrers. The reverse edges had no such guard and
/// happily reported `answer::niri` as referring to a slot nothing declares, so a
/// lint and a document gave different answers about the same data, which is the
/// one thing the view exists to prevent.
///
/// Dangling references are a live state rather than a hypothetical: the loader
/// has an `unresolved-reference` finding because they occur, and the view is
/// built before that finding can stop anything.
#[test]
fn a_dangling_reference_is_not_an_edge_in_either_direction() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "ghost")])]);
    assert!(
        referrers(&r, &nss, "slot::ghost").is_empty(),
        "the function a document uses"
    );
    assert!(
        by_edges(&r, &nss, "slot::ghost").is_empty(),
        "and the view a lint uses, which reported the edge before this"
    );
}

/// The control: the same shape with the target present is an edge on both
/// sides, so the test above is not equally consistent with a walk that emits
/// nothing.
#[test]
fn a_reference_to_a_row_that_exists_is_an_edge_in_both() {
    let nss = kinds_of(&[ns("slot", &[]), ns("answer", &[("slot", "slot")])]);
    let r = reg(&[("slot", "display", &[]), ("answer", "niri", &[("slot", "display")])]);
    assert_eq!(referrers(&r, &nss, "slot::display"), ["answer::niri"]);
    assert_eq!(by_edges(&r, &nss, "slot::display"), ["answer::niri"]);
}

/// An environment whose one declaration layer is `decls`.
pub(super) fn env_of(decls: &[String]) -> crate::Env {
    let mut cfg = crate::Env::from_dir(Path::new("/nonexistent")).unwrap();
    cfg.config = ("t".into(), decls.join("\n"));
    cfg
}
