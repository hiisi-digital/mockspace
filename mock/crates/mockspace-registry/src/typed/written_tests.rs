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

#[test]
fn a_file_that_does_not_parse_is_refused_at_its_line() {
    let why = strings_written("[[law]]\nid = \"a\"\ntext = \"never closed\n").unwrap_err();
    assert!(why.starts_with("line 3: "), "{why}");
}
