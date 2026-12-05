//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The table carrier, from bytes.

use super::super::carrier::{Capacity, Carrier, Place};
use super::super::raw::{Moment, Raw};
use super::super::refusal::Refusal;
use super::Table;

#[test]
fn every_row_is_read_with_its_kind_its_key_its_fields_and_its_place() {
    let text = "# a comment\n[[spike]]\nid = \"a::b\"\nwhen = 2026-10-28\nn = 3\n\n[[spike]]\nid = \"c\"\ntags = [\"x\", \"y\"]\n\n[[vocab]]\nid = \"mode\"\nkind = \"phase\"\n";
    let carried = Table.read("dir/f.toml", text.as_bytes());
    assert!(carried.refusals.is_empty(), "{:?}", carried.refusals);
    let rows: Vec<(&str, Option<&Raw>, usize, &Place)> = carried
        .rows
        .iter()
        .map(|r| (r.kind.as_str(), r.id.as_ref(), r.fields.len(), &r.place))
        .collect();
    assert_eq!(rows, [
        (
            "spike",
            Some(&Raw::Str("a::b".into())),
            2,
            &Place::new("dir/f.toml", 2)
        ),
        (
            "spike",
            Some(&Raw::Str("c".into())),
            1,
            &Place::new("dir/f.toml", 7)
        ),
        (
            "vocab",
            Some(&Raw::Str("mode".into())),
            1,
            &Place::new("dir/f.toml", 11)
        ),
    ]);
    assert_eq!(
        carried.rows[0].fields[0],
        (
            "when".into(),
            Raw::Moment(Moment {
                date:   Some((2026, 10, 28)),
                time:   None,
                offset: None,
            })
        )
    );
    assert_eq!(
        carried.rows[1].fields[0],
        (
            "tags".into(),
            Raw::Array(vec![Raw::Str("x".into()), Raw::Str("y".into())])
        )
    );
    assert_eq!(
        carried.rows[2].fields[0],
        ("kind".into(), Raw::Str("phase".into())),
        "`kind` is a field, never the kind"
    );
    assert_eq!(Table.capacity(), Capacity::Many);
}

#[test]
fn a_second_row_of_one_id_and_a_row_with_no_id_are_handed_back() {
    let text = "[[spike]]\nid = \"a\"\n[[spike]]\nid = \"a\"\n[[spike]]\nn = 1\n";
    let carried = Table.read("f.toml", text.as_bytes());
    assert!(carried.refusals.is_empty());
    assert_eq!(carried.rows.len(), 3);
    assert_eq!(carried.rows[2].id, None);
}

#[test]
fn a_top_level_key_that_is_no_array_of_tables_is_refused_by_name_and_the_rows_stand() {
    let text = "title = \"x\"\n\n[registry]\nn = 1\n\n[[spike]]\nid = \"a\"\n";
    let carried = Table.read("f.toml", text.as_bytes());
    assert_eq!(carried.refusals, [
        Refusal::NotRows {
            name:  "title".into(),
            place: Place::new("f.toml", 1),
        },
        Refusal::NotRows {
            name:  "registry".into(),
            place: Place::new("f.toml", 3),
        },
    ]);
    assert_eq!(carried.refusals[0].kind(), "not-rows");
    assert_eq!(carried.rows.len(), 1);
}

#[test]
fn a_file_that_is_no_toml_gives_one_refusal_naming_it_and_no_row() {
    let carried = Table.read("bad.toml", b"[[spike]]\nid = \"a\"\nbroken = \n");
    assert!(carried.rows.is_empty());
    match &carried.refusals[..] {
        [
            Refusal::Unreadable {
                place,
                why,
            },
        ] => {
            assert_eq!(place.file(), "bad.toml");
            assert_eq!(place.line(), 3);
            assert!(!why.is_empty());
        },
        other => panic!("{other:?}"),
    }
    assert_eq!(carried.refusals[0].kind(), "unreadable-source");
}

#[test]
fn the_same_bytes_give_the_same_rows() {
    let text = b"[[spike]]\nid = \"a\"\nn = 1.5\n";
    assert_eq!(Table.read("f.toml", text), Table.read("f.toml", text));
    assert_eq!(
        Table.read("f.toml", text).rows[0].fields[0].1,
        Raw::Float(1.5)
    );
}
