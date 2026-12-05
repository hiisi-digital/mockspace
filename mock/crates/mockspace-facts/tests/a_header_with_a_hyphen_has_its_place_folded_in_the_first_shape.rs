//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree read as the header of each table says prints the place of a row with the space folded,
//! so a header written with a hyphen and a reference to it meet, and rows of one folded space and
//! one key under headers spelled differently are withheld with a refusal naming both headers.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use helper_run::run;
use helper_write::write;
use mockspace_manifest::scratch;

const CFG: &str = "[[source]]\nunder = \"registry\"\n";

fn lines(root: &std::path::Path) -> Vec<String> {
    run(root, CFG).facts.iter().map(|f| f.line()).collect()
}

#[test]
fn a_header_written_with_a_hyphen_prints_its_place_with_an_underscore() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "registry/x.toml",
        "[[some-kind]]\nid = \"one\"\n",
    );
    let got = lines(tmp.path());
    for want in [
        "row\tsome_kind::one\t1",
        "id\tsome_kind::one\tid",
        "file\tsome_kind::one\tregistry/x.toml",
        "field\tsome_kind::one::id\tone",
    ] {
        assert!(got.contains(&want.to_string()), "{want}\n{got:#?}");
    }
    assert!(got.iter().all(|l| !l.contains("some-kind")), "{got:#?}");
}

#[test]
fn a_reference_to_a_row_under_a_hyphenated_header_lands_on_its_folded_place() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "registry/x.toml",
        "[[some-kind]]\nid = \"one\"\nnote = \"some-kind::one\"\n",
    );
    let got = lines(tmp.path());
    assert!(
        got.contains(
            &"reference\tsome_kind::one::note\tsome-kind::one\tto=some_kind::one\tstate=resolved"
                .to_string()
        ),
        "{got:#?}"
    );
}

#[test]
fn rows_of_one_key_under_two_headers_that_fold_alike_are_withheld_and_both_named() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "registry/x.toml", "[[a-b]]\nid = \"k\"\n");
    write(tmp.path(), "registry/y.toml", "[[a_b]]\nid = \"k\"\n");
    write(tmp.path(), "registry/z.toml", "[[a_b]]\nid = \"other\"\n");
    let run = run(tmp.path(), CFG);
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    let why = &run.refusals[0].reason;
    for named in ["`a-b`", "`a_b`", "registry/x.toml", "registry/y.toml", "`k`", "a_b"] {
        assert!(why.contains(named), "{named}: {why}");
    }
    let got: Vec<String> = run.facts.iter().map(|f| f.line()).collect();
    assert!(got.iter().all(|l| !l.contains("a_b::k")), "{got:#?}");
    assert!(
        got.contains(&"row\ta_b::other\t1".to_string()),
        "the row of another key stays: {got:#?}"
    );
}

#[test]
fn two_rows_of_one_key_written_alike_under_one_header_are_an_equal_pair_and_no_refusal() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "registry/x.toml",
        "[[a-b]]\nid = \"k\"\n\n[[a-b]]\nid = \"k\"\n",
    );
    let run = run(tmp.path(), CFG);
    assert!(run.refusals.is_empty(), "{:?}", run.refusals);
    let got: Vec<String> = run.facts.iter().map(|f| f.line()).collect();
    assert_eq!(
        got.iter()
            .filter(|l| l.as_str() == "row\ta_b::k\t1")
            .count(),
        2,
        "{got:#?}"
    );
}
