//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run changes nothing: not a file, not a directory, not a byte of what it reads, and it leaves
//! nothing beside the tree.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use common::{CFG, run, sample, write};
use mockspace_manifest::scratch;

/// Every path under `root` with its length, and for a file its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                out.insert(format!("{rel}/"), Vec::new());
                walk(root, &path, out);
            } else {
                out.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn a_run_over_a_tree_leaves_the_tree_as_it_found_it() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    write(tmp.path(), "reg/bad.toml", "[[k]]\nid = \"a\n");
    let before = snapshot(tmp.path());
    let first = run(tmp.path(), CFG);
    let second = run(tmp.path(), CFG);
    assert!(!first.refusals.is_empty());
    assert_eq!(first.text(), second.text());
    assert_eq!(before, snapshot(tmp.path()));
}

#[test]
fn the_binary_leaves_the_tree_and_its_own_directory_as_it_found_them() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = snapshot(tmp.path());
    let out = Command::new(env!("CARGO_BIN_EXE_mockspace-facts"))
        .arg(tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(!out.stdout.is_empty());
    assert_eq!(before, snapshot(tmp.path()));
}

#[test]
fn a_tree_whose_every_file_is_read_only_is_read() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    for entry in snapshot(tmp.path()).keys().filter(|k| !k.ends_with('/')) {
        let path = tmp.path().join(entry);
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms).unwrap();
    }
    let run = run(tmp.path(), CFG);
    assert!(run.refusals.is_empty());
    assert!(!run.facts.is_empty());
}
