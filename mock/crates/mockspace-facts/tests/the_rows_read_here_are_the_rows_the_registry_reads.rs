//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reader of table files here reads the rows the registry's own carrier reads, over a fixture
//! of every shape a row takes in a registry directory. The facts are an instrument independent of
//! the registry, and this is what shows it is not an instrument of a different tree.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use mockspace_facts::{Row, RowReader, TableFile, Value};
use mockspace_registry::{Carrier, Moment, Raw, Table};

/// A registry's raw value as a value of here.
fn value(raw: &Raw) -> Value {
    match raw {
        Raw::Str(s) => Value::Text(s.clone()),
        Raw::Int(n) => Value::Int(*n),
        Raw::Float(x) => Value::Float(*x),
        Raw::Bool(b) => Value::Bool(*b),
        Raw::Moment(m) => Value::Moment(moment(m)),
        Raw::Array(items) => Value::Array(items.iter().map(value).collect()),
        Raw::Table(pairs) => {
            Value::Table(pairs.iter().map(|(k, v)| (k.clone(), value(v))).collect())
        },
    }
}

fn moment(m: &Moment) -> String {
    let mut out = String::new();
    if let Some((y, mo, d)) = m.date {
        out.push_str(&format!("{y:04}-{mo:02}-{d:02}"));
    }
    if let Some((h, mi, s, ns)) = m.time {
        if m.date.is_some() {
            out.push('T');
        }
        out.push_str(&format!("{h:02}:{mi:02}:{s:02}"));
        if ns != 0 {
            out.push_str(&format!(".{ns:09}"));
        }
    }
    match m.offset {
        Some(0) => out.push('Z'),
        Some(o) => {
            let o = i32::from(o);
            out.push_str(&format!(
                "{}{:02}:{:02}",
                if o < 0 { '-' } else { '+' },
                o.abs() / 60,
                o.abs() % 60
            ));
        },
        None => {},
    }
    out
}

/// The rows of `text` as the registry's table carrier reads them, as rows of here: its `id` set
/// back in front of its fields, which the carrier holds apart.
fn registry_rows(text: &str) -> Vec<Row> {
    let carried = Table.read("f.toml", text.as_bytes());
    assert!(carried.refusals.is_empty(), "{:?}", carried.refusals);
    carried
        .rows
        .iter()
        .map(|r| {
            let mut fields: Vec<(String, Value)> = r
                .fields
                .iter()
                .map(|(k, v)| (k.clone(), value(v)))
                .collect();
            if let Some(id) = &r.id {
                fields.insert(0, ("id".to_string(), value(id)));
            }
            Row {
                space: r.kind.clone(),
                fields,
            }
        })
        .collect()
}

fn here_rows(text: &str) -> Vec<Row> {
    TableFile.read("f.toml", text.as_bytes(), "").unwrap().rows
}

/// What a row holds with its `id` first, so two readers that keep the same fields in another
/// order of `id` against the rest are still compared on every field.
fn sorted(mut rows: Vec<Row>) -> Vec<Row> {
    for r in &mut rows {
        r.fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    rows
}

const FIXTURES: &[&str] = &[
    // plain rows, comments, a hyphenated namespace, a second field of one name
    "# a file\n[[tenet]]\nid = \"a\"\nwhat = \"x\" # trailing\n\n[[ikiuni-renderer]]\nid = \"b\"\nkind = \"law\"\n",
    // every scalar kind
    "[[k]]\nid = \"a\"\nn = -3\nf = 1.5e3\nb = false\nd = 2026-11-04\nt = 10:30:00\ndt = 2026-11-04T10:00:00Z\no = 2026-11-04T10:00:00+02:00\nl = 1979-05-27T07:32:00.5\n",
    // strings: escapes, literal, multi-line, quotes
    "[[k]]\nid = \"a\"\ne = \"tab\\there \\u00e5\"\nl = 'literal \\n stays'\nm = \"\"\"\nline one\nline two\"\"\"\nq = '''\nraw\n'''\n",
    // arrays and inline tables, nested
    "[[k]]\nid = \"a\"\nl = [\"x\", \"y\", [1, 2], { p = 1, q = \"z\" }]\nt = { a = { b = [true, false] } }\nempty = []\n",
    // a table with a dotted key and a subtable of a row
    "[[k]]\nid = \"a\"\nx.y = 1\nx.z = \"w\"\n\n[k.sub]\nv = 2\n",
    // a row with no id, and an id that is no string
    "[[k]]\nname = \"anon\"\n\n[[k]]\nid = 5\n",
    // two files' worth of rows in one: many tables of one namespace and a quoted header
    "[[\"quoted space\"]]\nid = \"a\"\n\n[[k]]\nid = \"a\"\n\n[[k]]\nid = \"b\"\n",
    // the id key written twice is refused by the parser, so a row never holds two
    "[[k]]\nid = \"a\"\nafter = \"x\"\nid2 = \"y\"\n",
];

#[test]
fn the_two_readers_read_the_same_rows_over_every_shape() {
    for (i, text) in FIXTURES.iter().enumerate() {
        let here = here_rows(text);
        let there = registry_rows(text);
        assert!(!here.is_empty(), "fixture {i} gave no row");
        assert_eq!(here.len(), there.len(), "fixture {i}");
        assert_eq!(sorted(here), sorted(there), "fixture {i}");
    }
}

#[test]
fn the_two_readers_refuse_the_same_files() {
    for text in [
        "[[k]]\nid = \"a\n",
        "[[k]]\nid = 1 2\n",
        "= x\n",
        "[[k]]\nid = \"a\"\nid = \"b\"\n",
    ] {
        let theirs = Table.read("f.toml", text.as_bytes());
        let ours = TableFile.read("f.toml", text.as_bytes(), "");
        assert!(!theirs.refusals.is_empty(), "{text}");
        assert!(ours.is_err(), "{text}");
    }
}

#[test]
fn the_row_a_reader_reads_in_a_new_shape_is_what_this_test_would_have_caught() {
    // The control: a reader that changed a value is not equal to the registry's.
    let text = "[[k]]\nid = \"a\"\nwhat = \"x\"\n";
    let mut here = here_rows(text);
    here[0].fields[1].1 = Value::Text("y".to_string());
    assert_ne!(sorted(here), sorted(registry_rows(text)));
}
