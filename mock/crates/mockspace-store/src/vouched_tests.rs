//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a store vouches for, one case a test, over a real repository: only a file staged whole,
//! regular, unflagged and unchanged in the work tree; and the check of bytes against an id.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::commit_reader::CommitReader;
use crate::dir::DirStore;
use crate::ids::Oid;
use crate::reader::Reader;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A repository whose `reg/a.toml` is staged, and the store of `reg`.
fn repo() -> (tempfile::TempDir, PathBuf, DirStore) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d.path().join("repo");
    std::fs::create_dir_all(top.join("reg")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    put(&top, "a.toml", "a = 1\n");
    git(&top, &["add", "reg/a.toml"]);
    let store = DirStore::new(top.join("reg"));
    (d, top, store)
}

fn put(top: &Path, rel: &str, text: &str) {
    let p = top.join("reg").join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn vouched(store: &DirStore) -> BTreeMap<String, Oid> {
    store
        .vouched("")
        .unwrap()
        .expect("a directory of a work tree vouches")
}

fn staged_id(top: &Path, rel: &str) -> String {
    git(top, &["rev-parse", &format!(":reg/{rel}")])
}

#[test]
fn a_staged_unchanged_file_is_vouched_for_by_its_index_id() {
    let (_d, top, store) = repo();
    let ids = vouched(&store);
    assert_eq!(ids.len(), 1, "{ids:?}");
    assert_eq!(ids["a.toml"].as_str(), staged_id(&top, "a.toml"));
}

#[test]
fn an_untracked_file_is_not_vouched_for() {
    let (_d, top, store) = repo();
    put(&top, "b.toml", "b = 1\n");
    assert!(!vouched(&store).contains_key("b.toml"));
    assert!(store.list("").unwrap().contains(&"b.toml".to_string()));
}

#[test]
fn an_ignored_file_is_not_vouched_for() {
    let (_d, top, store) = repo();
    std::fs::write(top.join(".gitignore"), "reg/i.toml\n").unwrap();
    put(&top, "i.toml", "i = 1\n");
    assert!(!vouched(&store).contains_key("i.toml"));
}

#[test]
fn a_file_changed_since_staging_is_not_vouched_for() {
    let (_d, top, store) = repo();
    put(&top, "a.toml", "a = 2\n");
    assert!(vouched(&store).is_empty());
}

#[test]
fn a_skip_worktree_file_is_not_vouched_for_on_disk_or_off_it() {
    let (_d, top, store) = repo();
    git(&top, &["update-index", "--skip-worktree", "reg/a.toml"]);
    assert!(vouched(&store).is_empty(), "on the disk");
    std::fs::remove_file(top.join("reg/a.toml")).unwrap();
    assert!(vouched(&store).is_empty(), "off the disk");
}

#[test]
fn an_assume_unchanged_file_is_not_vouched_for() {
    let (_d, top, store) = repo();
    git(&top, &["update-index", "--assume-unchanged", "reg/a.toml"]);
    assert!(vouched(&store).is_empty(), "unedited");
    put(&top, "a.toml", "a = 3\n");
    assert!(vouched(&store).is_empty(), "edited");
}

#[test]
fn a_file_deleted_from_the_work_tree_is_not_vouched_for() {
    let (_d, top, store) = repo();
    std::fs::remove_file(top.join("reg/a.toml")).unwrap();
    assert!(vouched(&store).is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_and_the_files_reached_through_it_are_not_vouched_for() {
    let (_d, top, store) = repo();
    std::fs::create_dir_all(top.join("outside")).unwrap();
    std::fs::write(top.join("outside/x.toml"), "x = 1\n").unwrap();
    std::os::unix::fs::symlink("../outside", top.join("reg/d")).unwrap();
    std::os::unix::fs::symlink("a.toml", top.join("reg/l.toml")).unwrap();
    git(&top, &["add", "-A"]);
    let ids = vouched(&store);
    assert_eq!(ids.keys().collect::<Vec<_>>(), ["a.toml"], "{ids:?}");
    assert!(store.list("").unwrap().contains(&"d/x.toml".to_string()));
}

#[test]
fn the_files_of_a_submodule_are_not_vouched_for() {
    let (_d, top, store) = repo();
    let inner = top.join("reg/inner");
    std::fs::create_dir_all(&inner).unwrap();
    git(&inner, &["init", "-q", "-b", "dev"]);
    std::fs::write(inner.join("x.toml"), "x = 1\n").unwrap();
    git(&inner, &["add", "x.toml"]);
    git(&inner, &["commit", "-q", "-m", "x"]);
    git(&top, &["add", "reg/inner"]);
    let ids = vouched(&store);
    assert_eq!(ids.keys().collect::<Vec<_>>(), ["a.toml"], "{ids:?}");
    assert!(
        store
            .list("")
            .unwrap()
            .contains(&"inner/x.toml".to_string())
    );
}

#[test]
fn a_path_in_conflict_is_not_vouched_for() {
    let (_d, top, store) = repo();
    git(&top, &["commit", "-q", "-m", "a"]);
    git(&top, &["checkout", "-q", "-b", "side"]);
    put(&top, "a.toml", "a = \"side\"\n");
    git(&top, &["commit", "-q", "-am", "side"]);
    git(&top, &["checkout", "-q", "dev"]);
    put(&top, "a.toml", "a = \"dev\"\n");
    git(&top, &["commit", "-q", "-am", "dev"]);
    let merged = Command::new("git")
        .arg("-C")
        .arg(&top)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "merge", "side"])
        .output()
        .unwrap();
    assert!(!merged.status.success(), "the merge conflicts");
    assert!(vouched(&store).is_empty());
}

#[test]
fn a_directory_outside_any_work_tree_vouches_for_nothing() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    std::fs::write(d.path().join("a.toml"), "a = 1\n").unwrap();
    let store = DirStore::new(d.path().to_path_buf());
    assert_eq!(store.vouched("").unwrap(), None);
    let id = Oid::parse(&"a".repeat(40)).unwrap();
    assert_eq!(store.confirm(&[(&id, b"a = 1\n")]).unwrap(), [false]);
}

#[test]
fn a_commit_vouches_for_every_file_of_its_tree() {
    let (_d, top, _) = repo();
    put(&top, "s/b.toml", "b = 1\n");
    git(&top, &["add", "-A"]);
    git(&top, &["commit", "-q", "-m", "two"]);
    let tip = git(&top, &["rev-parse", "HEAD"]);
    let reader = CommitReader::new(top.clone(), Some(tip));
    let ids = reader.vouched("reg").unwrap().unwrap();
    assert_eq!(ids.keys().collect::<Vec<_>>(), [
        "reg/a.toml",
        "reg/s/b.toml"
    ]);
    assert_eq!(ids["reg/s/b.toml"].as_str(), staged_id(&top, "s/b.toml"));
    let empty = CommitReader::new(top, None);
    assert_eq!(empty.vouched("").unwrap(), Some(BTreeMap::new()));
}

#[test]
fn the_object_store_confirms_only_the_bytes_of_an_id() {
    let (_d, top, store) = repo();
    let id = Oid::parse(&staged_id(&top, "a.toml")).unwrap();
    let missing = Oid::parse(&"0".repeat(40)).unwrap();
    let tree = Oid::parse(&git(&top, &["write-tree"])).unwrap();
    let answers = store
        .confirm(&[
            (&id, b"a = 1\n"),
            (&id, b"a = 2\n"),
            (&missing, b"a = 1\n"),
            (&tree, b""),
            (&id, b"a = 1\n"),
        ])
        .unwrap();
    assert_eq!(answers, [true, false, false, false, true]);
    let reader = CommitReader::new(top, None);
    assert_eq!(reader.confirm(&[(&id, b"a = 1\n")]).unwrap(), [true]);
}
