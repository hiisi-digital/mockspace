//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The difference tells a fact only one side has, a fact both have with another value, a move and
//! a respelling apart, counts equal lines as a multiset, depends on nothing but the two texts, and
//! refuses a text that is no facts, naming the side and the line.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/binary.rs"]
mod helper_binary;

#[path = "common/write.rs"]
mod helper_write;

use helper_binary::binary;
use helper_write::write;
use mockspace_facts::difference;
use mockspace_manifest::scratch;

fn lines(before: &str, after: &str) -> Vec<String> {
    difference(before, after).unwrap().lines().to_vec()
}

#[test]
fn equal_texts_differ_in_nothing_and_print_nothing() {
    let d = difference(
        "row\tk::a\t1\nid\tk::a\tid\n",
        "id\tk::a\tid\nrow\tk::a\t1\n",
    )
    .unwrap();
    assert!(!d.differs());
    assert!(d.lines().is_empty());
    assert_eq!(d.text(), "");
}

#[test]
fn a_fact_only_one_side_has_is_gone_or_new_with_its_own_line() {
    assert_eq!(lines("row\tk::a\t1\n", ""), ["gone\trow\tk::a\t1"]);
    assert_eq!(lines("", "row\tk::a\t1\n"), ["new\trow\tk::a\t1"]);
    assert_eq!(lines("citation\tk::a::w\tx.md\tstate=missing\n", ""), [
        "gone\tcitation\tk::a::w\tx.md\tstate=missing"
    ]);
}

#[test]
fn equal_lines_are_a_multiset_so_one_copy_less_is_one_line_gone() {
    assert_eq!(lines("row\tk::a\t1\nrow\tk::a\t1\n", "row\tk::a\t1\n"), [
        "gone\trow\tk::a\t1"
    ]);
}

#[test]
fn two_references_of_one_place_are_told_apart_by_what_they_say() {
    let before = "reference\tk::a::r\tx\tto=k::x\tstate=resolved\nreference\tk::a::r\ty\tto=k::y\tstate=resolved\n";
    let after = "reference\tk::a::r\tx\tto=k::x\tstate=resolved\nreference\tk::a::r\ty\tto=k::y\tstate=dead\n";
    assert_eq!(lines(before, after), [
        "changed\treference\tk::a::r\ty\tstate\tresolved\tdead"
    ]);
}

#[test]
fn a_respelled_reference_names_its_two_spellings_and_where_they_land() {
    assert_eq!(
        lines(
            "reference\tk::a::r\tx\tto=k::x\tstate=resolved\n",
            "reference\tk::a::r\there::k::x\tto=k::x\tstate=resolved\n"
        ),
        ["respelled\tk::a::r\tx\there::k::x\tk::x"]
    );
}

#[test]
fn a_move_with_another_attribute_is_a_change_and_not_a_move() {
    assert_eq!(
        lines(
            "file\tk::a\tx.toml\treader=a\n",
            "file\tk::a\ty.toml\treader=a\tn=2\n"
        ),
        ["changed\tfile\tk::a\tvalue\tx.toml\ty.toml\tn\t\\-\t2"]
    );
}

#[test]
fn a_fact_printed_for_each_of_two_readers_is_paired_in_the_order_of_its_lines() {
    assert_eq!(
        lines(
            "field\tk::a::w\t1\treader=a\nfield\tk::a::w\t2\treader=b\n",
            "field\tk::a::w\t1\treader=a\nfield\tk::a::w\t3\treader=b\n"
        ),
        ["changed\tfield\tk::a::w\tvalue\t2\t3"]
    );
}

#[test]
fn the_lines_do_not_depend_on_the_order_of_the_texts() {
    let a = "row\tk::b\t1\nrow\tk::a\t1\nfile\tk::a\tx\nid\tk::a\tid\n";
    let b = "id\tk::a\tid\nfile\tk::a\ty\nrow\tk::c\t1\nrow\tk::a\t2\n";
    let reversed = |t: &str| {
        t.lines()
            .rev()
            .map(|l| format!("{l}\n"))
            .collect::<String>()
    };
    let straight = lines(a, b);
    assert_eq!(straight, lines(&reversed(a), &reversed(b)));
    let mut sorted = straight.clone();
    sorted.sort();
    assert_eq!(straight, sorted);
    assert_eq!(straight.len(), 4, "{straight:?}");
}

#[test]
fn a_text_that_is_no_facts_is_refused_with_its_side_and_line() {
    for (text, line) in [
        ("row\tk::a\t1\nnonsense\tk\tv\n", 2),
        ("row\tk::a\n", 1),
        ("row\tk::a\t1\tbare\n", 1),
        ("row\tk::a\t1\t=x\n", 1),
        ("\n", 1),
        ("row\tk::a\t1\n\nrow\tk::b\t1\n", 2),
    ] {
        let e = difference(text, "").unwrap_err();
        assert_eq!((e.side, e.line), ("before", line), "{text:?}");
        let e = difference("", text).unwrap_err();
        assert_eq!((e.side, e.line), ("after", line), "{text:?}");
        assert!(e.to_string().starts_with(&format!("after:{line}:")), "{e}");
    }
}

#[test]
fn the_binary_exits_zero_one_or_two() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a", "row\tk::a\t1\n");
    write(tmp.path(), "b", "row\tk::a\t1\n");
    write(tmp.path(), "c", "row\tk::a\t2\n");
    write(tmp.path(), "bad", "what\n");
    let at = |n: &str| tmp.path().join(n);
    let run =
        |a: &str, b: &str| binary(&["--diff", at(a).to_str().unwrap(), at(b).to_str().unwrap()]);
    assert_eq!(run("a", "b").status.code(), Some(0));
    assert!(run("a", "b").stdout.is_empty());
    let differ = run("a", "c");
    assert_eq!(differ.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(differ.stdout).unwrap(),
        "changed\trow\tk::a\tvalue\t1\t2\n"
    );
    let bad = run("a", "bad");
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8(bad.stderr).unwrap().contains("after:1"));
    assert_eq!(run("a", "missing").status.code(), Some(2));
    assert_eq!(
        binary(&["--diff", at("a").to_str().unwrap()]).status.code(),
        Some(2)
    );
}
