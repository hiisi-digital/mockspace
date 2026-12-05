//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two runs over one tree print equal bytes, and so does a run over a copy of it.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use common::{CFG, lines, run, sample, write};
use mockspace_manifest::scratch;

#[test]
fn two_runs_print_the_same_bytes() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let first = run(tmp.path(), CFG).text();
    let second = run(tmp.path(), CFG).text();
    assert!(!first.is_empty());
    assert_eq!(first, second);
}

#[test]
fn a_copy_of_the_tree_prints_the_same_bytes() {
    let one = scratch::tempdir().unwrap();
    let two = scratch::tempdir().unwrap();
    sample(one.path());
    sample(two.path());
    assert_eq!(run(one.path(), CFG).text(), run(two.path(), CFG).text());
}

#[test]
fn the_order_files_were_written_in_changes_nothing() {
    let one = scratch::tempdir().unwrap();
    let two = scratch::tempdir().unwrap();
    write(one.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    write(one.path(), "reg/b.toml", "[[k]]\nid = \"b\"\n");
    write(two.path(), "reg/b.toml", "[[k]]\nid = \"b\"\n");
    write(two.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    assert_eq!(run(one.path(), CFG).text(), run(two.path(), CFG).text());
}

#[test]
fn the_lines_are_sorted_and_each_is_one_line() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    write(
        tmp.path(),
        "reg/c.toml",
        "[[k]]\nid = \"c\"\nwhat = \"two\\nlines\\tand a tab\"\n",
    );
    let all = lines(tmp.path(), CFG);
    let mut sorted = all.clone();
    sorted.sort();
    assert_eq!(all, sorted);
    assert!(all.iter().all(|l| !l.contains('\n')));
    assert!(all.iter().any(|l| l.contains("two\\nlines\\tand a tab")));
}

#[test]
fn a_changed_value_changes_the_bytes() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = run(tmp.path(), CFG).text();
    write(
        tmp.path(),
        "reg/b.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"second\"\n",
    );
    assert_ne!(before, run(tmp.path(), CFG).text());
}
