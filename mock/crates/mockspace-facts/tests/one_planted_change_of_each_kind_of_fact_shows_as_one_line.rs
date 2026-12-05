//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One planted change of each kind of fact shows as one line, and the line names it.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/differ.rs"]
mod helper_differ;

#[path = "common/today_tree.rs"]
mod helper_today_tree;

use helper_differ::differ;
use helper_today_tree::today_tree;
use mockspace_facts::difference;
use mockspace_manifest::scratch;

/// The one line the difference of `before` and `after` is, and that it is only one.
fn one(before: &str, after: &str) -> String {
    let d = difference(before, after).unwrap();
    assert_eq!(d.lines().len(), 1, "{:?}", d.lines());
    assert!(d.differs());
    d.lines()[0].clone()
}

#[test]
fn a_row_with_another_number_of_fields_is_one_changed_line() {
    assert_eq!(
        one("row\tk::a\t2\n", "row\tk::a\t3\n"),
        "changed\trow\tk::a\tvalue\t2\t3"
    );
}

#[test]
fn an_id_written_by_another_field_is_one_changed_line() {
    assert_eq!(
        one("id\tk::a\tid\n", "id\tk::a\tkey\n"),
        "changed\tid\tk::a\tvalue\tid\tkey"
    );
}

#[test]
fn a_file_written_in_another_place_is_one_moved_line() {
    assert_eq!(
        one("file\tk::a\tx.toml\n", "file\tk::a\ty/x.toml\n"),
        "moved\tk::a\tx.toml\ty/x.toml"
    );
}

#[test]
fn a_loose_key_moved_with_its_shape_unchanged_is_one_moved_line() {
    assert_eq!(
        one(
            "file\tloose::t\tx.toml\tholds=scalar\n",
            "file\tloose::t\ty.toml\tholds=scalar\n"
        ),
        "moved\tloose::t\tx.toml\ty.toml"
    );
}

#[test]
fn a_loose_key_that_changed_its_shape_is_one_changed_line() {
    assert_eq!(
        one("loose\tloose::t\tscalar\n", "loose\tloose::t\ttable\n"),
        "changed\tloose\tloose::t\tvalue\tscalar\ttable"
    );
}

#[test]
fn a_field_with_another_value_is_one_changed_line() {
    assert_eq!(
        one("field\tk::a::w\tone\n", "field\tk::a::w\ttwo\n"),
        "changed\tfield\tk::a::w\tvalue\tone\ttwo"
    );
}

#[test]
fn a_field_retyped_with_its_text_unchanged_is_one_changed_line_naming_the_type() {
    assert_eq!(
        one("field\tk::a::w\t1\n", "field\tk::a::w\t1\ttype=integer\n"),
        "changed\tfield\tk::a::w\ttype\t\\-\tinteger"
    );
}

#[test]
fn a_field_whose_text_and_type_both_changed_is_still_one_line() {
    assert_eq!(
        one(
            "field\tk::a::w\t1\ttype=integer\n",
            "field\tk::a::w\t1.5\ttype=float\n"
        ),
        "changed\tfield\tk::a::w\tvalue\t1\t1.5\ttype\tinteger\tfloat"
    );
}

#[test]
fn a_reference_that_came_to_resolve_is_one_changed_line_naming_the_state() {
    assert_eq!(
        one(
            "reference\tk::a::r\tb\tto=k::b\tstate=dead\n",
            "reference\tk::a::r\tb\tto=k::b\tstate=resolved\n"
        ),
        "changed\treference\tk::a::r\tb\tstate\tdead\tresolved"
    );
}

#[test]
fn a_reference_that_lands_on_another_row_is_changed_and_never_respelled() {
    assert_eq!(
        one(
            "reference\tk::a::r\tb\tto=k::b\tstate=resolved\n",
            "reference\tk::a::r\tb\tto=k::c\tstate=resolved\n"
        ),
        "changed\treference\tk::a::r\tb\tto\tk::b\tk::c"
    );
}

#[test]
fn a_citation_whose_path_went_missing_is_one_changed_line() {
    assert_eq!(
        one(
            "citation\tk::a::w\tnotes/x.md\tstate=exists\n",
            "citation\tk::a::w\tnotes/x.md\tstate=missing\n"
        ),
        "changed\tcitation\tk::a::w\tnotes/x.md\tstate\texists\tmissing"
    );
}

#[test]
fn a_stamped_name_with_another_rest_is_one_changed_line() {
    assert_eq!(
        one(
            "stamp\tk::a\tt2026\tform=0\trest=x\tfolded=t2026\n",
            "stamp\tk::a\tt2026\tform=0\trest=y\tfolded=t2026\n"
        ),
        "changed\tstamp\tk::a\tt2026\trest\tx\ty"
    );
}

#[test]
fn a_planted_missing_citation_in_a_tree_is_one_line_through_the_binary() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    today_tree(a.path());
    today_tree(b.path());
    std::fs::remove_file(b.path().join("notes/202612011200_plan/README.md")).unwrap();
    assert_eq!(
        differ(a.path(), b.path()),
        (
            Some(1),
            "changed\tcitation\ttenet::second::what\tnotes/202612011200_plan/README.md\tstate\texists\tmissing\n"
                .to_string()
        )
    );
}
