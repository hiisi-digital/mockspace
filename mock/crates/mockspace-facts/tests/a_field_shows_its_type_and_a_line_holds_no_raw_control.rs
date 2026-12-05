//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A `field` fact shows what type its value is, a long value is told from a short one that reads
//! like it, and no control character stands raw in a line.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use helper_lines::lines;
use helper_write::write;
use mockspace_manifest::scratch;

fn of(rows: &str) -> Vec<String> {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", rows);
    lines(tmp.path(), "")
}

fn field(all: &[String], name: &str) -> String {
    all.iter()
        .find(|l| l.starts_with(&format!("field\tk::a::{name}\t")))
        .unwrap_or_else(|| panic!("no field {name}: {all:?}"))
        .clone()
}

#[test]
fn an_integer_a_float_and_a_string_that_print_alike_are_three_facts() {
    let all = of("[[k]]\nid = \"a\"\ni = 1\nf = 1.0\ns = \"1\"\n");
    assert_eq!(field(&all, "i"), "field\tk::a::i\t1\ttype=integer");
    assert_eq!(field(&all, "f"), "field\tk::a::f\t1.0\ttype=float");
    assert_eq!(field(&all, "s"), "field\tk::a::s\t1");
}

#[test]
fn a_boolean_and_the_string_of_its_word_are_two_facts() {
    let all = of("[[k]]\nid = \"a\"\nb = true\ns = \"true\"\n");
    assert_eq!(field(&all, "b"), "field\tk::a::b\ttrue\ttype=boolean");
    assert_eq!(field(&all, "s"), "field\tk::a::s\ttrue");
}

#[test]
fn a_float_is_written_as_toml_writes_it() {
    let all = of("[[k]]\nid = \"a\"\na = 1e300\nb = 2.5\nc = nan\nd = -inf\ne = 0.000001\n");
    assert_eq!(field(&all, "a"), "field\tk::a::a\t1e300\ttype=float");
    assert_eq!(field(&all, "b"), "field\tk::a::b\t2.5\ttype=float");
    assert_eq!(field(&all, "c"), "field\tk::a::c\tnan\ttype=float");
    assert_eq!(field(&all, "d"), "field\tk::a::d\t-inf\ttype=float");
    assert_eq!(field(&all, "e"), "field\tk::a::e\t1e-6\ttype=float");
}

#[test]
fn a_date_an_array_and_a_table_say_what_they_are() {
    let all = of("[[k]]\nid = \"a\"\nd = 2026-11-04\nl = [1, \"1\"]\nt = { p = 1 }\n");
    assert_eq!(
        field(&all, "d"),
        "field\tk::a::d\t2026-11-04\ttype=datetime"
    );
    assert_eq!(field(&all, "l"), "field\tk::a::l\t[1, \"1\"]\ttype=array");
    assert_eq!(field(&all, "t"), "field\tk::a::t\t{p = 1}\ttype=table");
}

#[test]
fn a_short_value_that_reads_like_a_digest_is_told_from_a_long_one() {
    let long = "y".repeat(200);
    let all = of(&format!(
        "[[k]]\nid = \"a\"\nshort = \"sha256:0123456789abcdef/200\"\nlong = \"{long}\"\n"
    ));
    let short = field(&all, "short");
    assert_eq!(short, "field\tk::a::short\tsha256:0123456789abcdef/200");
    let long = field(&all, "long");
    assert!(
        long.contains("\tdigest=sha256") && long.ends_with("\tlen=200"),
        "{long}"
    );
    assert!(!long.contains("sha256:"), "{long}");
}

#[test]
fn a_control_character_is_escaped_and_the_line_holds_none_raw() {
    let all =
        of("[[k]]\nid = \"a\"\nc = \"a\\u001eb\\u001fc\\u0085d\\u2028e\\u2029f\\u0007g\\\\h\"\n");
    let c = field(&all, "c");
    assert_eq!(
        c,
        "field\tk::a::c\ta\\u001eb\\u001fc\\u0085d\\u2028e\\u2029f\\u0007g\\\\h"
    );
    for line in &all {
        assert!(
            !line.chars().any(|ch| ch.is_control() && ch != '\t'),
            "{line:?}"
        );
        assert!(
            !line.contains('\u{2028}') && !line.contains('\u{2029}'),
            "{line:?}"
        );
    }
}

#[test]
fn a_float_that_is_nan_is_equal_to_itself_and_a_reading_names_no_reader_for_it() {
    use mockspace_facts::Value;
    assert_eq!(Value::Float(f64::NAN), Value::Float(f64::NAN));
    assert_ne!(Value::Float(0.0), Value::Float(-0.0));
    assert_ne!(Value::Int(1), Value::Float(1.0));
    let all = of("[[k]]\nid = \"a\"\nn = nan\n");
    assert!(all.iter().all(|l| !l.contains("reader=")), "{all:?}");
}

#[test]
fn a_table_key_is_quoted_as_toml_needs_and_two_tables_that_differ_print_differently() {
    let joined = of("[[k]]\nid = \"a\"\nt = { a = 1, b = 2 }\n");
    let single = of("[[k]]\nid = \"a\"\nt = { \"a = 1, b\" = 2 }\n");
    assert_eq!(
        field(&joined, "t"),
        "field\tk::a::t\t{a = 1, b = 2}\ttype=table"
    );
    assert_eq!(
        field(&single, "t"),
        "field\tk::a::t\t{\"a = 1, b\" = 2}\ttype=table"
    );
    let spaced = of("[[k]]\nid = \"a\"\nt = { \"x y\" = 1, \"\" = 2, z-1_ = 3 }\n");
    assert_eq!(
        field(&spaced, "t"),
        "field\tk::a::t\t{\"x y\" = 1, \"\" = 2, z-1_ = 3}\ttype=table"
    );
}

/// What a line holds for the one character `c` between two letters: the escape the format names.
fn escaped(c: char) -> String {
    match c {
        '\t' => "\\t".to_string(),
        '\n' => "\\n".to_string(),
        '\r' => "\\r".to_string(),
        c => format!("\\u{:04x}", u32::from(c)),
    }
}

#[test]
fn every_control_character_and_both_line_separators_are_escaped() {
    let chars: Vec<char> = (0x00 ..= 0x1F)
        .chain(0x7F ..= 0x9F)
        .chain([0x2028, 0x2029])
        .map(|n| char::from_u32(n).unwrap())
        .collect();
    let mut rows = String::new();
    for c in &chars {
        rows.push_str(&format!(
            "[[k]]\nid = \"c{:04x}\"\nv = \"x\\u{:04x}y\"\n\n",
            u32::from(*c),
            u32::from(*c)
        ));
    }
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", &rows);
    let all = lines(tmp.path(), "");
    for c in &chars {
        let want = format!("field\tk::c{:04x}::v\tx{}y", u32::from(*c), escaped(*c));
        assert!(
            all.contains(&want),
            "U+{:04X}: {want:?} not in the lines",
            u32::from(*c)
        );
    }
    for line in &all {
        assert!(
            !line
                .chars()
                .any(|ch| (ch.is_control() && ch != '\t') || ch == '\u{2028}' || ch == '\u{2029}'),
            "{line:?}"
        );
    }
}
