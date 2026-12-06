//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tracked files of a store and their ids, over real repositories: what git's index holds, the
//! work tree's changes, a skipped file, a linked directory, and a commit's tree.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use crate::commit_reader::CommitReader;
use crate::{DirStore, Oid, Reader};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn repo() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d.path().join("repo");
    std::fs::create_dir_all(top.join("reg")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    (d, top)
}

fn write(top: &Path, rel: &str, text: &str) {
    let path = top.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The blob id git gives the bytes of `rel` as they stand on the disk.
fn hashed(top: &Path, rel: &str) -> Oid {
    Oid::parse(&git(top, &["hash-object", rel])).unwrap()
}

fn tracked(top: &Path) -> BTreeMap<String, Oid> {
    DirStore::new(top.join("reg"))
        .tracked("")
        .unwrap()
        .expect("a directory in a work tree tracks")
}

#[test]
fn a_directory_in_no_repository_tracks_nothing() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    std::fs::write(d.path().join("a.toml"), "x").unwrap();
    assert_eq!(DirStore::new(d.path()).tracked("").unwrap(), None);
}

#[test]
fn only_tracked_files_are_listed_each_with_the_id_of_its_content() {
    let (_d, top) = repo();
    write(&top, "reg/a.toml", "a = 1\n");
    write(&top, "reg/b.toml", "b = 1\n");
    write(&top, "reg/c.toml", "c = 1\n");
    git(&top, &["add", "reg/a.toml"]);
    git(&top, &["commit", "-q", "-m", "a"]);
    git(&top, &["add", "reg/b.toml"]);
    let got = tracked(&top);
    let want: BTreeMap<String, Oid> = [
        ("a.toml".to_string(), hashed(&top, "reg/a.toml")),
        ("b.toml".to_string(), hashed(&top, "reg/b.toml")),
    ]
    .into();
    assert_eq!(
        got, want,
        "a committed and a staged file, and not the untracked one"
    );
}

#[test]
fn a_file_the_work_tree_changed_carries_the_id_of_its_new_bytes() {
    let (_d, top) = repo();
    write(&top, "reg/a.toml", "a = 1\n");
    git(&top, &["add", "-A"]);
    git(&top, &["commit", "-q", "-m", "a"]);
    let before = tracked(&top)["a.toml"].clone();
    write(&top, "reg/a.toml", "a = 2\n");
    let after = tracked(&top)["a.toml"].clone();
    assert_ne!(before, after);
    assert_eq!(after, hashed(&top, "reg/a.toml"));
}

#[test]
fn a_file_deleted_from_the_work_tree_is_not_listed() {
    let (_d, top) = repo();
    write(&top, "reg/a.toml", "a = 1\n");
    write(&top, "reg/b.toml", "b = 1\n");
    git(&top, &["add", "-A"]);
    git(&top, &["commit", "-q", "-m", "ab"]);
    std::fs::remove_file(top.join("reg/a.toml")).unwrap();
    assert_eq!(tracked(&top).keys().collect::<Vec<_>>(), ["b.toml"]);
}

#[test]
fn a_file_kept_off_the_disk_keeps_the_id_its_index_holds() {
    let (_d, top) = repo();
    write(&top, "reg/a.toml", "a = 1\n");
    git(&top, &["add", "-A"]);
    git(&top, &["commit", "-q", "-m", "a"]);
    let id = hashed(&top, "reg/a.toml");
    git(&top, &["update-index", "--skip-worktree", "reg/a.toml"]);
    std::fs::remove_file(top.join("reg/a.toml")).unwrap();
    assert_eq!(tracked(&top).get("a.toml"), Some(&id));
}

#[cfg(unix)]
#[test]
fn a_file_reached_through_a_tracked_link_is_listed_with_the_id_of_its_bytes() {
    let (_d, top) = repo();
    write(&top, "other/deep/f.toml", "f = 1\n");
    std::os::unix::fs::symlink("../other", top.join("reg/linked")).unwrap();
    git(&top, &["add", "reg/linked"]);
    git(&top, &["commit", "-q", "-m", "link"]);
    let got = tracked(&top);
    assert_eq!(got.keys().collect::<Vec<_>>(), ["linked/deep/f.toml"]);
    assert_eq!(got["linked/deep/f.toml"], hashed(&top, "other/deep/f.toml"));
}

#[test]
fn a_prefix_names_whole_components() {
    let (_d, top) = repo();
    write(&top, "reg/a/x.toml", "x = 1\n");
    write(&top, "reg/ab/y.toml", "y = 1\n");
    git(&top, &["add", "-A"]);
    let got = DirStore::new(top.join("reg"))
        .tracked("a")
        .unwrap()
        .unwrap();
    assert_eq!(got.keys().collect::<Vec<_>>(), ["a/x.toml"]);
}

#[test]
fn a_commit_answers_from_its_tree() {
    let (_d, top) = repo();
    write(&top, "x.toml", "x = 1\n");
    write(&top, "d/y.toml", "y = 1\n");
    git(&top, &["add", "-A"]);
    git(&top, &["commit", "-q", "-m", "xy"]);
    let tip = git(&top, &["rev-parse", "HEAD"]);
    write(&top, "x.toml", "x = 2\n");
    let reader = CommitReader::new(top.clone(), Some(tip));
    let got = reader
        .tracked("")
        .unwrap()
        .expect("a commit tracks what it holds");
    let want: BTreeMap<String, Oid> = [
        (
            "d/y.toml".to_string(),
            Oid::parse(&git(&top, &["rev-parse", "HEAD:d/y.toml"])).unwrap(),
        ),
        (
            "x.toml".to_string(),
            Oid::parse(&git(&top, &["rev-parse", "HEAD:x.toml"])).unwrap(),
        ),
    ]
    .into();
    assert_eq!(got, want, "the commit's ids, not the work tree's");
    let empty = CommitReader::new(top, None);
    assert_eq!(empty.tracked("").unwrap(), Some(BTreeMap::new()));
}
