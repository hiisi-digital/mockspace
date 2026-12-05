//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of a declaration and its fold across layers.

use super::super::refusal::Refusal;
use super::{FieldDecl, KindDecl, Layer, fields_of, fold_layers};

fn layer<'a>(label: &'a str, text: &'a str) -> Layer<'a> {
    Layer {
        label,
        text,
    }
}

fn one(layers: &[Layer<'_>]) -> KindDecl {
    let (folded, refused) = fold_layers(layers);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(folded.len(), 1, "{folded:?}");
    folded.into_iter().next().unwrap()
}

#[test]
fn the_keys_of_each_declaration_type_are_what_its_derive_lists() {
    assert_eq!(fields_of::<KindDecl>(), [
        "key",
        "title",
        "description",
        "value_field",
        "group_by",
        "console_direct",
        "path",
        "field"
    ]);
    assert_eq!(fields_of::<FieldDecl>(), [
        "name",
        "type",
        "required",
        "description",
        "visibility",
        "values",
        "min",
        "max"
    ]);
}

/// A value for `key` in a lower layer and another in a higher, as declaration text, and what the
/// fold must hold for it. A key `fields_of` lists with no value here fails the test.
fn kind_case(key: &str) -> (&'static str, &'static str, fn(&KindDecl) -> bool) {
    match key {
        "key" => ("", "", |_| true),
        "title" => {
            ("title = \"low\"", "title = \"high\"", |k| {
                k.title.as_deref() == Some("high")
            })
        },
        "description" => {
            ("description = \"low\"", "description = \"high\"", |k| {
                k.description.as_deref() == Some("high")
            })
        },
        "value_field" => {
            ("value_field = \"a\"", "value_field = \"b\"", |k| {
                k.value_field.as_deref() == Some("b")
            })
        },
        "group_by" => {
            ("group_by = \"a\"", "group_by = \"b\"", |k| {
                k.group_by.as_deref() == Some("b")
            })
        },
        "console_direct" => {
            ("console_direct = true", "console_direct = false", |k| {
                k.console_direct == Some(false)
            })
        },
        "path" => {
            ("path = \"a\"", "path = \"a::b\"", |k| {
                k.path.as_deref() == Some("a::b")
            })
        },
        "field" => {
            (
                "[[registry.namespace.field]]\nname = \"x\"",
                "[[registry.namespace.field]]\nname = \"y\"",
                |k| k.field.iter().map(|f| f.name.as_str()).collect::<Vec<_>>() == ["x", "y"],
            )
        },
        other => panic!("no case for the kind key `{other}`"),
    }
}

fn field_case(key: &str) -> (&'static str, &'static str, fn(&FieldDecl) -> bool) {
    match key {
        "name" => ("", "", |_| true),
        "type" => {
            ("type = \"string\"", "type = \"integer\"", |f| {
                f.ty.as_deref() == Some("integer")
            })
        },
        "required" => {
            ("required = true", "required = false", |f| {
                f.required == Some(false)
            })
        },
        "description" => {
            ("description = \"low\"", "description = \"high\"", |f| {
                f.description.as_deref() == Some("high")
            })
        },
        "visibility" => {
            (
                "visibility = \"public\"",
                "visibility = \"internal\"",
                |f| f.visibility == Some(crate::FieldVisibility::Internal),
            )
        },
        "values" => {
            ("values = [\"a\", \"b\"]", "values = [\"b\", \"c\"]", |f| {
                f.values.as_deref()
                    == Some(&["a".to_string(), "b".into(), "b".into(), "c".into()][..])
            })
        },
        "min" => ("min = 1", "min = 2", |f| f.min == Some(2)),
        "max" => ("max = 1", "max = 2", |f| f.max == Some(2)),
        other => panic!("no case for the field key `{other}`"),
    }
}

#[test]
fn every_key_a_declaration_takes_is_read_and_folded() {
    for key in fields_of::<KindDecl>() {
        let (low, high, holds) = kind_case(key);
        let lower = format!("[[registry.namespace]]\nkey = \"k\"\n{low}\n");
        let higher = format!("[[registry.namespace]]\nkey = \"k\"\n{high}\n");
        let k = one(&[layer("lower", &lower), layer("higher", &higher)]);
        assert!(holds(&k), "the kind key `{key}` did not fold: {k:?}");
    }
    for key in fields_of::<FieldDecl>() {
        let (low, high, holds) = field_case(key);
        let lower = format!(
            "[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace.field]]\nname = \"f\"\n{low}\n"
        );
        let higher = format!(
            "[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace.field]]\nname = \"f\"\n{high}\n"
        );
        let k = one(&[layer("lower", &lower), layer("higher", &higher)]);
        assert_eq!(k.field.len(), 1, "fields of one name are one field: {k:?}");
        assert!(
            holds(&k.field[0]),
            "the field key `{key}` did not fold: {k:?}"
        );
    }
}

#[test]
fn a_key_no_declaration_takes_is_reported_by_name_and_passed_over() {
    let text = "[[registry.namespace]]\nkey = \"k\"\nprefix = \"K\"\ntitle = \"T\"\n\n[[registry.namespace.field]]\nname = \"f\"\ntype = \"string\"\nstray = 1\n";
    let (folded, refused) = fold_layers(&[layer("the config", text)]);
    assert_eq!(refused, [
        Refusal::UnknownKey {
            layer: "the config".into(),
            kind:  "k".into(),
            field: None,
            key:   "prefix".into(),
        },
        Refusal::UnknownKey {
            layer: "the config".into(),
            kind:  "k".into(),
            field: Some("f".into()),
            key:   "stray".into(),
        },
    ]);
    assert_eq!(refused[0].kind(), "unknown-config-key");
    assert_eq!(folded.len(), 1);
    assert_eq!(
        folded[0].title.as_deref(),
        Some("T"),
        "the kind is read with the key passed over"
    );
    assert_eq!(folded[0].field[0].ty.as_deref(), Some("string"));
}

#[test]
fn two_declarations_of_one_key_in_one_layer_are_refused_and_across_layers_fold() {
    let twice = "[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace]]\nkey = \"k\"\n";
    let (_, refused) = fold_layers(&[layer("one", twice)]);
    assert_eq!(refused, [Refusal::DuplicateKindKey {
        layer: "one".into(),
        key:   "k".into(),
    }]);
    let once = "[[registry.namespace]]\nkey = \"k\"\n";
    let (folded, refused) = fold_layers(&[layer("a", once), layer("b", once)]);
    assert!(
        refused.is_empty() && folded.len() == 1,
        "{refused:?} {folded:?}"
    );
}

#[test]
fn fields_keep_the_order_they_first_appear_in_and_kinds_theirs() {
    let lower = "[[registry.namespace]]\nkey = \"b\"\n[[registry.namespace.field]]\nname = \"z\"\n[[registry.namespace.field]]\nname = \"a\"\n";
    let higher = "[[registry.namespace]]\nkey = \"a\"\n[[registry.namespace]]\nkey = \"b\"\n[[registry.namespace.field]]\nname = \"m\"\n[[registry.namespace.field]]\nname = \"z\"\n";
    let (folded, refused) = fold_layers(&[layer("lower", lower), layer("higher", higher)]);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(folded.iter().map(|k| k.key.as_str()).collect::<Vec<_>>(), [
        "b", "a"
    ]);
    assert_eq!(
        folded[0]
            .field
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        ["z", "a", "m"]
    );
}

#[test]
fn a_layer_that_does_not_read_is_refused_by_its_label_and_the_others_stand() {
    let good = "[[registry.namespace]]\nkey = \"k\"\n";
    let (folded, refused) =
        fold_layers(&[layer("bad", "[[registry.namespace]]\nkey = 3\n"), layer("good", good)]);
    assert!(
        matches!(&refused[..], [Refusal::DeclarationUnread { layer, .. }] if layer == "bad"),
        "{refused:?}"
    );
    assert_eq!(folded.len(), 1);
}

/// Fields of one name are one field, and meet key by key, in the layer that first declares their
/// kind as much as across layers. The control is the same two keys written in one entry.
#[test]
fn a_field_written_twice_in_the_layer_that_declares_its_kind_is_one_field() {
    let twice = "[[registry.namespace]]\nkey = \"k\"\n[[registry.namespace.field]]\nname = \"f\"\ntype = \"string\"\n\
                 [[registry.namespace.field]]\nname = \"f\"\nrequired = true\n";
    let d = one(&[layer("the config", twice)]);
    assert_eq!(d.field.len(), 1, "{:?}", d.field);
    assert_eq!(d.field[0].ty.as_deref(), Some("string"));
    assert_eq!(d.field[0].required, Some(true));
}
