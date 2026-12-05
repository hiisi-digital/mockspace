//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two runs print equal bytes: the facts of a tree in the declared shape, and the difference of
//! two trees, whatever order the files of a tree were made in.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/declared_tree.rs"]
mod helper_declared_tree;

#[path = "common/differ.rs"]
mod helper_differ;

#[path = "common/today_tree.rs"]
mod helper_today_tree;

use std::fs;
use std::path::Path;
use std::process::Command;

use helper_declared_tree::declared_tree;
use helper_differ::differ;
use helper_today_tree::today_tree;
use mockspace_manifest::scratch;

const BIN: &str = env!("CARGO_BIN_EXE_mockspace-facts");

fn facts(root: &Path) -> Vec<u8> {
    Command::new(BIN)
        .arg(root)
        .arg("--config")
        .arg(root.join("cfg.toml"))
        .output()
        .unwrap()
        .stdout
}

/// The files of a tree made again in the reverse of the order they were first made in.
fn made_again_reversed(root: &Path, rels: &[&str]) {
    let kept: Vec<(String, Vec<u8>)> = rels
        .iter()
        .map(|r| ((*r).to_string(), fs::read(root.join(r)).unwrap()))
        .collect();
    for (rel, _) in &kept {
        fs::remove_file(root.join(rel)).unwrap();
    }
    for (rel, bytes) in kept.iter().rev() {
        fs::write(root.join(rel), bytes).unwrap();
    }
}

#[test]
fn two_runs_over_a_declared_tree_print_equal_bytes() {
    let tmp = scratch::tempdir().unwrap();
    declared_tree(tmp.path());
    let first = facts(tmp.path());
    assert!(!first.is_empty());
    assert_eq!(first, facts(tmp.path()));
}

#[test]
fn a_declared_tree_prints_the_same_bytes_whatever_order_its_files_were_made_in() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    declared_tree(a.path());
    declared_tree(b.path());
    made_again_reversed(b.path(), &["registry/tenets.toml", "registry/tickets.toml"]);
    assert_eq!(facts(a.path()), facts(b.path()));
}

#[test]
fn two_runs_of_the_difference_print_equal_bytes_whatever_order_the_files_were_made_in() {
    let (a, b, b2) = (
        scratch::tempdir().unwrap(),
        scratch::tempdir().unwrap(),
        scratch::tempdir().unwrap(),
    );
    today_tree(a.path());
    declared_tree(b.path());
    declared_tree(b2.path());
    made_again_reversed(b2.path(), &[
        "registry/tenets.toml",
        "registry/tickets.toml",
    ]);
    let first = differ(a.path(), b.path());
    assert_eq!(first.0, Some(1));
    assert!(!first.1.is_empty());
    assert_eq!(first, differ(a.path(), b.path()));
    assert_eq!(first, differ(a.path(), b2.path()));
}
