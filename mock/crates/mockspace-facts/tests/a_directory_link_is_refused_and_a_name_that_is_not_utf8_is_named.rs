//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A directory that is a symbolic link is refused by name and never followed, a file that is a
//! link is read as the file, and a file name that is not UTF-8 is a refusal naming it.

#![cfg(unix)]

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;

use helper_run::run;
use helper_write::write;
use mockspace_manifest::scratch;

const REG: &str = "[[source]]\nunder = \"reg\"\n";

#[test]
fn a_link_to_a_parent_is_refused_and_makes_no_row_twice() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    fs::create_dir_all(tmp.path().join("reg/d")).unwrap();
    symlink("..", tmp.path().join("reg/d/loop")).unwrap();
    let run = run(tmp.path(), REG);
    let rows = run
        .facts
        .iter()
        .filter(|f| f.line().starts_with("row\tk::a\t"))
        .count();
    assert_eq!(rows, 1);
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    assert_eq!(run.refusals[0].file, "reg/d/loop");
    assert!(
        run.refusals[0].reason.contains("link"),
        "{}",
        run.refusals[0].reason
    );
    assert!(run.facts.iter().all(|f| !f.line().contains("loop/")));
}

#[test]
fn a_link_to_a_directory_that_is_no_cycle_is_refused_too() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    write(tmp.path(), "elsewhere/b.toml", "[[k]]\nid = \"b\"\n");
    symlink("../elsewhere", tmp.path().join("reg/linked")).unwrap();
    let run = run(tmp.path(), REG);
    assert_eq!(run.refusals.len(), 1);
    assert!(
        !run.facts
            .iter()
            .any(|f| f.line().starts_with("row\tk::b\t"))
    );
}

#[test]
fn a_link_to_a_file_is_read_as_the_file_it_points_at() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "other/o.toml", "[[k]]\nid = \"o\"\n");
    fs::create_dir_all(tmp.path().join("reg")).unwrap();
    symlink("../other/o.toml", tmp.path().join("reg/linked.toml")).unwrap();
    let run = run(tmp.path(), REG);
    assert!(run.refusals.is_empty(), "{:?}", run.refusals);
    assert!(
        run.facts
            .iter()
            .any(|f| f.line() == "file\tk::o\treg/linked.toml")
    );
}

#[test]
fn a_file_name_that_is_not_utf8_is_a_refusal_and_the_rest_is_read() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    fs::write(
        tmp.path()
            .join("reg")
            .join(OsStr::from_bytes(b"bad\xff.toml")),
        "[[k]]\nid = \"b\"\n",
    )
    .unwrap();
    let run = run(tmp.path(), REG);
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    assert!(run.refusals[0].reason.contains("UTF-8"));
    assert!(run.refusals[0].file.starts_with("reg/bad"));
    assert!(
        run.facts
            .iter()
            .any(|f| f.line().starts_with("row\tk::a\t"))
    );
}

#[test]
fn the_refusals_come_sorted_by_file_whatever_order_the_directory_lists_in() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    let names = ["k", "b", "z", "a", "m", "c", "y", "d", "x", "e", "w", "f", "q", "h", "u"];
    for name in names {
        symlink("..", tmp.path().join("reg").join(name)).unwrap();
    }
    let run = run(tmp.path(), REG);
    let files: Vec<&str> = run.refusals.iter().map(|r| r.file.as_str()).collect();
    assert_eq!(files.len(), names.len());
    let mut sorted = files.clone();
    sorted.sort_unstable();
    assert_eq!(files, sorted);
}
