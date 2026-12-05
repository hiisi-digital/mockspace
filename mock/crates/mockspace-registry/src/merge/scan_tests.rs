//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

const SAMPLE: &str = "# the file\n\nversion = 1\n\n# about a\n[[law]]\nid = \"a\"\ntext = \"\"\"\n[[fake]]\n\"\"\" # note\n\n[law.sub]\nx = 1\n\n# detached\n\n[[law]]\nid = \"b\"\n[meta]\nk = 2\n";

#[test]
fn a_file_is_cut_without_losing_a_byte() {
    for text in [
        SAMPLE,
        "",
        "x = 1\n",
        "[[a]]\nid = \"1\"",
        "# only a comment\n",
        "[[a]]\r\nid = \"1\"\r\n\r\n[[a]]\r\nid = \"2\"\r\n",
    ] {
        let doc = Doc::parse(text).unwrap();
        assert_eq!(doc.render(), text);
    }
}

#[test]
fn blocks_are_keyed_by_namespace_and_id_or_by_table_path() {
    let doc = Doc::parse(SAMPLE).unwrap();
    let keys: Vec<String> = doc.keys().iter().map(|k| k.to_string()).collect();
    assert_eq!(keys, ["[[law]] id = \"a\"", "[[law]] id = \"b\"", "[meta]"]);
}

#[test]
fn a_row_carries_its_comment_its_subtable_and_a_trailing_comment() {
    let doc = Doc::parse(SAMPLE).unwrap();
    let a = &doc.blocks[0];
    assert!(a.chunk.starts_with("# about a\n[[law]]"), "{:?}", a.chunk);
    assert!(a.chunk.contains("[law.sub]\nx = 1"), "{:?}", a.chunk);
    assert!(a.chunk.contains("\"\"\" # note\n"), "{:?}", a.chunk);
    // a string holding a header-looking line is not a block
    assert_eq!(doc.blocks.len(), 3);
}

#[test]
fn the_file_comment_and_scalars_stay_in_the_head_apart_from_the_row_comment() {
    let doc = Doc::parse(SAMPLE).unwrap();
    assert_eq!(doc.head, "# the file\n\nversion = 1\n\n");
}

#[test]
fn a_detached_comment_travels_with_the_row_above_it() {
    let doc = Doc::parse(SAMPLE).unwrap();
    assert!(
        doc.blocks[0].tail.contains("# detached"),
        "{:?}",
        doc.blocks[0].tail
    );
}

#[test]
fn a_file_the_merge_cannot_key_is_refused() {
    for (text, why) in [
        ("[[law]]\nid = \"a\"\n[[law]]\nid = \"a\"\n", "twice"),
        ("[[law]]\nname = \"a\"\n", "no string id"),
        ("[[law]]\nid = 3\n", "no string id"),
        ("[[law]\nid = \"a\"\n", "not valid TOML"),
    ] {
        let err = Doc::parse(text).unwrap_err();
        assert!(err.0.contains(why), "{text:?}: {}", err.0);
    }
}

#[test]
fn rows_of_one_namespace_may_be_separated_by_other_tables() {
    let text = "[[a]]\nid = \"1\"\n[t]\nk = 1\n[[a]]\nid = \"2\"\n";
    let doc = Doc::parse(text).unwrap();
    assert_eq!(doc.blocks.len(), 3);
    assert_eq!(doc.render(), text);
}

/// The driver cuts every file the loader reads, so a file the gather reads as TOML 1.1, an inline
/// table over several lines, is cut into rows and not handed to the text merge.
#[test]
fn a_file_the_loader_reads_is_cut_into_rows() {
    let text = "[[law]]\nid = \"a\"\nmeta = {\n  k = 1,\n}\n\n[[law]]\nid = \"b\"\n";
    let doc = Doc::parse(text).unwrap_or_else(|e| panic!("{}", e.0));
    let keys: Vec<String> = doc.keys().iter().map(|k| k.to_string()).collect();
    assert_eq!(keys, ["[[law]] id = \"a\"", "[[law]] id = \"b\""]);
    assert_eq!(doc.render(), text);
}

/// A kind written as a quoted key is the kind written bare, as the gather reads it.
#[test]
fn a_quoted_kind_is_the_bare_kind() {
    let quoted = Doc::parse("[[\"law\"]]\nid = \"a\"\n").unwrap();
    let bare = Doc::parse("[[law]]\nid = \"a\"\n").unwrap();
    assert_eq!(quoted.keys(), bare.keys());
}

/// A table with a header and no pair is a block of its own, as one with pairs is.
#[test]
fn an_empty_table_is_a_block() {
    let text = "[[law]]\nid = \"a\"\n\n[empty]\n\n[[law]]\nid = \"b\"\n";
    let doc = Doc::parse(text).unwrap();
    let keys: Vec<String> = doc.keys().iter().map(|k| k.to_string()).collect();
    assert_eq!(keys, [
        "[[law]] id = \"a\"",
        "[empty]",
        "[[law]] id = \"b\""
    ]);
    assert_eq!(doc.render(), text);
}

/// The keys of a file's blocks, as `Key` prints them.
fn keys_of(text: &str) -> Vec<String> {
    let doc = Doc::parse(text).unwrap_or_else(|e| panic!("{text:?}: {}", e.0));
    assert_eq!(doc.render(), text, "the cut lost a byte");
    doc.keys().iter().map(|k| k.to_string()).collect()
}

/// The shapes a registry file takes, each cut into the blocks the cut through `toml_edit` gave
/// before it, byte for byte.
#[test]
fn every_shape_of_a_file_is_cut_as_before() {
    let cases: &[(&str, &[&str])] = &[
        ("", &[]),
        ("# a comment and nothing else\n", &[]),
        ("[[law]]\nid = \"a\"\nmeta.k = 1\nmeta.j.x = 2\n", &[
            "[[law]] id = \"a\"",
        ]),
        (
            "[[law]]\nid = \"a\"\ntext = \"\"\"\n[[law]]\nid = \"b\"\n\"\"\"\n",
            &["[[law]] id = \"a\""],
        ),
        ("[[law]]\nid = \"a\\u0062\"\n", &["[[law]] id = \"ab\""]),
        ("[[law]]\n'id' = 'a'\n", &["[[law]] id = \"a\""]),
        ("[[law]]\r\nid = \"a\"\r\n\r\n[[law]]\r\nid = \"b\"\r\n", &[
            "[[law]] id = \"a\"",
            "[[law]] id = \"b\"",
        ]),
        (
            "[[law]]\nid = \"a\"\n[[law.part]]\nn = 1\n[[law.part]]\nn = 2\n[[law]]\nid = \"b\"\n",
            &["[[law]] id = \"a\"", "[[law]] id = \"b\""],
        ),
        ("[a.b]\nk = 1\n[a]\nj = 2\n", &["[a.b]", "[a]"]),
        ("[t]\n", &["[t]"]),
        ("x = 1\n[t]\nk = 1\n[t.u]\nv = 2\n", &["[t]"]),
        (
            "[[law]]\nid = \"a\"\n[law.meta]\nk = 1\n\n# about b\n[[law]]\nid = \"b\"\n",
            &["[[law]] id = \"a\"", "[[law]] id = \"b\""],
        ),
        ("[[law]]\nid = \"a\"\n[[note]]\nid = \"a\"\n", &[
            "[[law]] id = \"a\"",
            "[[note]] id = \"a\"",
        ]),
        (
            "[[law]]\nid = \"a\"\nlist = [\n  1,\n  2,\n]\n[[law]]\nid = \"b\"\n",
            &["[[law]] id = \"a\"", "[[law]] id = \"b\""],
        ),
    ];
    for (text, want) in cases {
        assert_eq!(keys_of(text), *want, "{text:?}");
    }
}

/// What the cut refuses, it refuses as before; only a parse error's own words are the reader's.
#[test]
fn every_file_the_cut_refuses_is_refused_as_before() {
    for (text, why) in [
        (
            "[[law]]\nid = \"a\"\n[[law]]\nid = \"a\"\n",
            "appears twice in one file",
        ),
        ("[[law]]\nname = \"a\"\n", "has no string id"),
        ("[[law]]\nid = 3\n", "has no string id"),
        ("[[law]]\nid = true\n", "has no string id"),
        ("[t]\nk = 1\n[t]\nj = 2\n", "not valid TOML"),
        ("[[law]\nid = \"a\"\n", "not valid TOML"),
    ] {
        let err = Doc::parse(text).unwrap_err();
        assert!(err.0.contains(why), "{text:?}: {}", err.0);
    }
}

/// The refusal of a text that does not parse.
fn refusal_of(text: &str) -> String {
    Doc::parse(text).unwrap_err().0
}

/// A file that does not parse is refused at the line and the column the read stopped on: here the
/// line end after the string that never closes, the twenty-first character of its line.
#[test]
fn a_parse_refusal_names_the_line_and_the_column() {
    assert_eq!(
        refusal_of("[[law]]\nid = \"a\"\ntext = \"never closed\n"),
        "not valid TOML at line 3, column 21: a string with no end"
    );
}

/// A CRLF file counts a line by its line feed; the read stops on the carriage return that ends the
/// string's line, still the twenty-first character of it, and names it a control character.
#[test]
fn a_parse_refusal_in_a_crlf_file_names_the_line_and_the_column() {
    assert_eq!(
        refusal_of("[[law]]\r\nid = \"a\"\r\ntext = \"never closed\r\n"),
        "not valid TOML at line 3, column 21: a control character"
    );
}

/// The column counts characters, so a multibyte character before the fault counts once.
#[test]
fn a_parse_refusal_after_a_multibyte_character_counts_characters() {
    assert_eq!(
        refusal_of("# ä\n[[law]]\nid = \"é\" 2\n"),
        "not valid TOML at line 3, column 10: expected newline"
    );
}
