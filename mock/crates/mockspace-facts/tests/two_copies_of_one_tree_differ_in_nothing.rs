//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two copies of one tree differ in nothing, in each shape; a copy with one value changed differs,
//! and the difference says so by its exit code.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/declared_tree.rs"]
mod helper_declared_tree;

#[path = "common/differ.rs"]
mod helper_differ;

#[path = "common/today_tree.rs"]
mod helper_today_tree;

#[path = "common/write.rs"]
mod helper_write;

use helper_declared_tree::declared_tree;
use helper_differ::differ;
use helper_today_tree::today_tree;
use helper_write::write;
use mockspace_manifest::scratch;

#[test]
fn two_copies_of_a_tree_in_the_first_shape_differ_in_nothing() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    today_tree(a.path());
    today_tree(b.path());
    assert_eq!(differ(a.path(), b.path()), (Some(0), String::new()));
}

#[test]
fn two_copies_of_a_tree_in_the_declared_shape_differ_in_nothing() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    declared_tree(a.path());
    declared_tree(b.path());
    assert_eq!(differ(a.path(), b.path()), (Some(0), String::new()));
}

#[test]
fn the_same_two_copies_with_one_value_changed_differ_and_say_so() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    declared_tree(a.path());
    declared_tree(b.path());
    write(
        b.path(),
        "registry/tenets.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"the first, changed\"\ncites = [\"second\"]\nneeds = \"second\"\n\n\
         [[tenet]]\nid = \"second\"\nwhat = \"see notes/202612011200_plan/README.md for it\"\n\n\
         [[tenet]]\nid = \"third::deep\"\nwhat = \"a row whose key is a path\"\n",
    );
    let (code, text) = differ(a.path(), b.path());
    assert_eq!(code, Some(1));
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(
        text.starts_with(
            "changed\tfield\ttenet::first::what\tvalue\tthe first\tthe first, changed"
        ),
        "{text}"
    );
}
