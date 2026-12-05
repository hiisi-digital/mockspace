//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run changes nothing: not a file, not a directory, not a byte of what it reads, not a
//! modification time, and it leaves nothing beside the tree.
//!
//! Every path of the fixture is given a modification time long past before the run, so a write of
//! any kind, a touch included, moves a time to now whoever runs the test. A read-only flag would
//! prove nothing as root, which ignores it.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/sample.rs"]
mod helper_sample;

#[path = "common/write.rs"]
mod helper_write;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

use helper_run::run;
use helper_sample::{CFG, sample};
use helper_write::write;
use mockspace_manifest::scratch;

/// What a path holds and when it was last modified: the bytes for a file, nothing for a directory.
type Seen = (Vec<u8>, SystemTime);

fn long_past() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)
}

/// Every path under `root`, files first and directories after, set to a time long past.
fn age(root: &Path) {
    fn walk(dir: &Path, dirs: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, dirs);
                dirs.push(path);
            } else {
                File::open(&path)
                    .unwrap()
                    .set_modified(long_past())
                    .unwrap();
            }
        }
    }
    let mut dirs = Vec::new();
    walk(root, &mut dirs);
    dirs.push(root.to_path_buf());
    for dir in dirs {
        File::open(&dir).unwrap().set_modified(long_past()).unwrap();
    }
}

fn snapshot(root: &Path) -> BTreeMap<String, Seen> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Seen>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let time = fs::metadata(&path).unwrap().modified().unwrap();
            if path.is_dir() {
                out.insert(format!("{rel}/"), (Vec::new(), time));
                walk(root, &path, out);
            } else {
                out.insert(rel, (fs::read(&path).unwrap(), time));
            }
        }
    }
    let mut out = BTreeMap::new();
    out.insert(
        "/".to_string(),
        (Vec::new(), fs::metadata(root).unwrap().modified().unwrap()),
    );
    walk(root, root, &mut out);
    out
}

/// The sample tree, a file that is refused, and every path of it aged.
fn prepare(root: &Path) {
    sample(root);
    write(root, "reg/bad.toml", "[[k]]\nid = \"a\n");
    age(root);
}

#[test]
fn a_run_over_a_tree_leaves_the_tree_and_its_times_as_it_found_them() {
    let tmp = scratch::tempdir().unwrap();
    prepare(tmp.path());
    let before = snapshot(tmp.path());
    let first = run(tmp.path(), CFG);
    let second = run(tmp.path(), CFG);
    assert!(!first.refusals.is_empty());
    assert_eq!(first.text(), second.text());
    assert_eq!(before, snapshot(tmp.path()));
}

#[test]
fn the_binary_leaves_the_tree_and_its_times_as_it_found_them() {
    let tmp = scratch::tempdir().unwrap();
    prepare(tmp.path());
    let before = snapshot(tmp.path());
    let out = Command::new(env!("CARGO_BIN_EXE_mockspace-facts"))
        .arg(tmp.path())
        .output()
        .unwrap();
    assert!(!out.stdout.is_empty());
    assert_eq!(before, snapshot(tmp.path()));
}

#[test]
fn a_snapshot_sees_a_touch_a_rewrite_a_new_file_and_a_removal() {
    let tmp = scratch::tempdir().unwrap();
    prepare(tmp.path());
    let before = snapshot(tmp.path());
    let a = tmp.path().join("reg/a.toml");
    let keep = fs::read(&a).unwrap();

    File::options()
        .append(true)
        .open(&a)
        .unwrap()
        .set_modified(SystemTime::now())
        .unwrap();
    assert_ne!(before, snapshot(tmp.path()), "a touch is seen");
    File::open(&a).unwrap().set_modified(long_past()).unwrap();
    assert_eq!(before, snapshot(tmp.path()));

    fs::write(&a, &keep).unwrap();
    assert_ne!(
        before,
        snapshot(tmp.path()),
        "a rewrite with the same bytes is seen by its time"
    );
    File::open(&a).unwrap().set_modified(long_past()).unwrap();

    write(tmp.path(), "reg/new.toml", "");
    assert_ne!(before, snapshot(tmp.path()), "a new file is seen");
    fs::remove_file(tmp.path().join("reg/new.toml")).unwrap();
    assert_ne!(
        before,
        snapshot(tmp.path()),
        "the directory time shows a created and removed file"
    );
}
