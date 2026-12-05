//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The kinds table: the checks of a declaration over every type of the fixed set, the shipped
//! layer, and a field's bounds and closed set on a value.

use super::super::raw::Raw;
use super::super::refusal::Refusal;
use super::super::typing::Misfit;
use super::super::value::{SCALARS, Value};
use super::{Kinds, Layer};

fn kinds(text: &str) -> (Kinds, Vec<Refusal>) {
    Kinds::from_layers(&[Layer {
        label: "the config",
        text,
    }])
}

/// One field of `ty` with the extra lines `more`, on a kind `k` beside a kind `other`.
fn field(ty: &str, more: &str) -> String {
    format!(
        "[[registry.namespace]]\nkey = \"other\"\n\n[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace.field]]\nname = \"f\"\ntype = \"{ty}\"\n{more}\n"
    )
}

/// Every type of the fixed set and a declared kind, each with a listed value of it and one that
/// no value of it holds.
fn types() -> Vec<(&'static str, &'static str, &'static str)> {
    let all = vec![
        ("string", "any text", ""),
        ("integer", "5", "05"),
        ("boolean", "true", "yes"),
        ("date", "2026-02-28", "2026-02-31"),
        ("time", "18:49:00", "25:00:00"),
        ("datetime", "2026-02-28T18:49:00Z", "2026-02-28"),
        ("span", "PT1H", "P"),
        ("ref", "reference::a", "  "),
        ("other", "a::b", "Not A Key"),
    ];
    assert_eq!(all.len(), SCALARS.len() + 1);
    for s in SCALARS {
        assert!(all.iter().any(|(t, ..)| t == s), "`{s}` left out");
    }
    all
}

fn kinds_of(refused: &[Refusal]) -> Vec<&'static str> {
    refused.iter().map(Refusal::kind).collect()
}

#[test]
fn every_unfit_declaration_is_refused_over_every_type_of_the_fixed_set() {
    for (ty, good, bad) in types() {
        for list in ["", "[]"] {
            let t = format!("{ty}{list}");
            let (k, refused) = kinds(&field(&t, &format!("values = [\"{good}\"]")));
            assert!(refused.is_empty(), "`{t}` listing `{good}`: {refused:?}");
            assert!(k.get("k").is_some());
            if ty != "string" {
                let (k, refused) = kinds(&field(&t, &format!("values = [\"{bad}\"]")));
                assert_eq!(
                    refused,
                    [Refusal::UnfitValue {
                        kind:  "k".into(),
                        field: "f".into(),
                        ty:    t.clone(),
                        value: bad.into(),
                    }],
                    "`{t}` listing `{bad}`"
                );
                assert!(k.get("k").is_none(), "a refused kind is not in the table");
            }
            let (_, refused) = kinds(&field(&t, "min = 1"));
            let want: &[&str] = if ty == "integer" { &[] } else { &["misplaced-field-bound"] };
            assert_eq!(kinds_of(&refused), want, "a bound on `{t}`");
        }
    }
}

#[test]
fn a_bound_holds_a_listed_integer_and_min_above_max_is_refused() {
    let (_, refused) = kinds(&field("integer", "min = 1\nmax = 3\nvalues = [\"4\"]"));
    assert_eq!(kinds_of(&refused), ["unfit-field-value"]);
    let (_, refused) = kinds(&field("integer[]", "min = 3\nmax = 1"));
    assert!(
        matches!(&refused[..], [Refusal::MisplacedBound { why, .. }] if why.contains("above")),
        "{refused:?}"
    );
}

#[test]
fn each_other_check_of_a_declaration_refuses_by_name() {
    let cases: Vec<(String, &str)> = vec![
        (field("strng", ""), "unknown-field-type"),
        (
            "[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace.field]]\nname = \"f\"\n"
                .into(),
            "field-without-type",
        ),
        (
            field("string", "").replace("name = \"f\"", "name = \"id\""),
            "reserved-field",
        ),
        (
            field("string", "").replace("key = \"k\"", "key = \"k\"\npath = \"f\""),
            "unfit-path-field",
        ),
        (
            field("other[]", "").replace("key = \"k\"", "key = \"k\"\npath = \"f\""),
            "unfit-path-field",
        ),
        (
            "[[registry.namespace]]\nkey = \"integer\"\n".into(),
            "namespace-shadows-type",
        ),
        (
            "[[registry.namespace]]\nkey = \"crates\"\n".into(),
            "namespace-reserved-name",
        ),
        (
            field("other", "").replace(
                "key = \"other\"",
                "key = \"other\"\nvalue_field = \"x\"\n[[registry.namespace.field]]\nname = \"x\"\ntype = \"string\"",
            ),
            "row-reference-to-a-value-namespace",
        ),
    ];
    for (text, kind) in cases {
        let (_, refused) = kinds(&text);
        assert_eq!(kinds_of(&refused), [kind], "{text}");
    }
    let (k, refused) =
        kinds(&field("other", "").replace("key = \"k\"", "key = \"k\"\npath = \"f\""));
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(k.get("k").unwrap().path, ["f"]);
}

#[test]
fn a_kind_named_as_a_citation_root_collides() {
    let (k, _) = kinds("[[registry.namespace]]\nkey = \"seed\"\n");
    assert_eq!(k.root_collisions(["seed", "mock"]), [
        Refusal::RootCollision {
            kind: "seed".into(),
        }
    ]);
}

#[test]
fn the_shipped_kinds_are_a_layer_a_project_folds_onto_and_the_bare_roots() {
    let (k, refused) = kinds("");
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(k.bare_roots().collect::<Vec<_>>(), ["vocab", "reference"]);
    let project = "[[registry.namespace]]\nkey = \"vocab\"\ntitle = \"Terms\"\n[[registry.namespace.field]]\nname = \"what\"\nrequired = false\n[[registry.namespace.field]]\nname = \"since\"\ntype = \"date\"\n";
    let (k, refused) = kinds(project);
    assert!(refused.is_empty(), "{refused:?}");
    let vocab = k.get("vocab").unwrap();
    assert_eq!(vocab.title.as_deref(), Some("Terms"));
    assert_eq!(
        vocab
            .fields
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        ["kind", "name", "what", "note", "provenance", "since"]
    );
    assert!(
        !vocab.field("what").unwrap().required,
        "a higher `required = false` lifts a lower `true`"
    );
    assert_eq!(
        vocab.group_by.as_deref(),
        Some("kind"),
        "a key the project leaves out stays the shipped one"
    );
    assert_eq!(k.nearest("vocabb"), Some("vocab"));
}

#[test]
fn a_field_holds_its_bounds_and_its_closed_set_on_each_member_and_not_on_an_expression() {
    let (k, refused) = kinds(&field(
        "integer[]",
        "min = 0\nmax = 9\nvalues = [\"1\", \"2\", \"10\"]",
    ));
    assert_eq!(
        kinds_of(&refused),
        ["unfit-field-value"],
        "10 is outside the bound"
    );
    let (k2, refused) = kinds(&field(
        "integer[]",
        "min = 0\nmax = 9\nvalues = [\"1\", \"2\"]",
    ));
    assert!(refused.is_empty() && k.get("k").is_none(), "{refused:?}");
    let f = k2.get("k").unwrap().field("f").unwrap();
    assert_eq!(
        f.typed(&Raw::Array(vec![Raw::Int(1), Raw::Int(2)])),
        Ok(Value::List(vec![Value::Integer(1), Value::Integer(2)]))
    );
    assert_eq!(
        f.typed(&Raw::Array(vec![Raw::Int(1), Raw::Int(12)])),
        Err(Misfit::OutOfBounds(12))
    );
    assert_eq!(
        f.typed(&Raw::Array(vec![Raw::Int(3)])),
        Err(Misfit::NotInSet("3".into()))
    );
    assert!(matches!(
        f.typed(&Raw::Str("{{ reg::a::b }}".into())),
        Ok(Value::Expr(_))
    ));
}

/// `value_field` and `group_by` each name a field of their kind, and one naming no field is
/// refused as `unfit-named-field`, naming the kind, the key and the field. The control of each
/// names a field that is there.
#[test]
fn a_value_field_or_a_group_by_naming_no_field_is_refused() {
    let field = "[[registry.namespace.field]]\nname = \"f\"\ntype = \"string\"\n";
    for key in ["value_field", "group_by"] {
        let (k, refused) = kinds(&format!(
            "[[registry.namespace]]\nkey = \"k\"\n{key} = \"f\"\n{field}"
        ));
        assert!(
            refused.is_empty(),
            "{key}: the control names a field that is there: {refused:?}"
        );
        assert!(k.get("k").is_some());
        let (k, refused) = kinds(&format!(
            "[[registry.namespace]]\nkey = \"k\"\n{key} = \"gone\"\n{field}"
        ));
        assert_eq!(kinds_of(&refused), ["unfit-named-field"], "{key}");
        let said = refused[0].to_string();
        assert!(
            said.contains("`k`") && said.contains(key) && said.contains("`gone`"),
            "{said}"
        );
        assert!(
            k.get("k").is_none(),
            "{key}: a refused kind is out of the table whole"
        );
    }
}

/// A kind's key is folded by the fold of names every reference reads by: a hyphen is an
/// underscore and a capital its lower case, and the table is looked up by the key as declared or
/// folded. Every other lookup is held by `tests/a_hyphenated_kind_is_reached_as_declared.rs`.
#[test]
fn a_kinds_key_is_folded_as_a_name_and_the_table_is_looked_up_by_either() {
    let (k, refused) = kinds("[[registry.namespace]]\nkey = \"Ikiuni-Renderer\"\n");
    assert!(refused.is_empty(), "{refused:?}");
    let kind = k.get("ikiuni_renderer").expect("the folded key");
    assert_eq!(kind.name, "ikiuni_renderer");
    assert!(k.get("ikiuni-renderer").is_some() && k.get("Ikiuni-Renderer").is_some());
}

/// A key the fold of names makes no name of is refused as `malformed-namespace-key`, and the
/// other kinds of its layer stand.
#[test]
fn a_kinds_key_no_fold_makes_a_name_of_is_refused() {
    for key in ["", "_hidden", "a.b", "two words", "käsi"] {
        let (k, refused) = kinds(&format!(
            "[[registry.namespace]]\nkey = \"{key}\"\n\n[[registry.namespace]]\nkey = \"fine\"\n"
        ));
        assert_eq!(kinds_of(&refused), ["malformed-namespace-key"], "`{key}`");
        assert!(
            refused[0].to_string().contains(&format!("`{key}`")),
            "{}",
            refused[0]
        );
        assert!(
            k.get("fine").is_some(),
            "`{key}`: the other kind of the layer stands"
        );
    }
}
