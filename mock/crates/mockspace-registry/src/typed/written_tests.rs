//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[test]
fn every_string_is_found_with_its_keys_and_its_span_as_written() {
    let text = "v = \"top\"\n[[law]]\nid = 'a'\nn = 3\nlist = [\"x\", { k = \"y\" }]\n[law.sub]\n\
                deep = \"\"\"z\"\"\"\n";
    let got = strings_written(text).unwrap();
    let seen: Vec<(&str, Vec<&str>, &str, &str)> = got
        .iter()
        .map(|w| {
            (
                w.top.as_str(),
                w.path.iter().map(String::as_str).collect(),
                &text[w.span.clone()],
                w.value.as_str(),
            )
        })
        .collect();
    assert_eq!(seen, [
        ("v", vec![], "\"top\"", "top"),
        ("law", vec!["id"], "'a'", "a"),
        ("law", vec!["list"], "\"x\"", "x"),
        ("law", vec!["list", "k"], "\"y\"", "y"),
        ("law", vec!["sub", "deep"], "\"\"\"z\"\"\"", "z"),
    ]);
}

#[test]
fn an_escape_is_read_to_its_value_and_the_span_keeps_it_as_written() {
    let text = "[[law]]\nid = \"a\\u0062\"\n";
    let got = strings_written(text).unwrap();
    assert_eq!(got[0].value, "ab");
    assert_eq!(&text[got[0].span.clone()], "\"a\\u0062\"");
}

/// A file that does not parse is refused in the words the merge driver refuses it in.
#[test]
fn a_file_that_does_not_parse_is_refused_at_its_line_and_column() {
    let why = strings_written("[[law]]\nid = \"a\"\ntext = \"never closed\n").unwrap_err();
    assert_eq!(
        why,
        "not valid TOML at line 3, column 21: a string with no end"
    );
}

/// The column counts characters and the refusal sits beside a multibyte character, where a cut at
/// a byte offset would land inside it or count it as two.
#[test]
fn a_refusal_beside_a_multibyte_character_counts_characters() {
    for (text, line, column) in [
        ("x = \"é\" 2\n", 1, 9),
        ("x = 1é\n", 1, 6),
        ("é = 1\n", 1, 1),
        ("x = \"ö\n", 1, 7),
        ("# ä\n[a]\nk = \"€\" 3\n", 3, 9),
    ] {
        let why = strings_written(text).unwrap_err();
        let want = format!("not valid TOML at line {line}, column {column}: ");
        assert!(why.starts_with(&want), "{text:?}: {why}");
    }
}

/// A file written with CRLF counts its lines by the line feed; the read stops on the carriage
/// return, the twenty-first character of its line.
#[test]
fn a_refusal_in_a_crlf_file_names_the_line_and_the_column() {
    let why = strings_written("[[law]]\r\nid = \"a\"\r\ntext = \"never closed\r\n").unwrap_err();
    assert_eq!(
        why,
        "not valid TOML at line 3, column 21: a control character"
    );
}
