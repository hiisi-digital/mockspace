//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a store vouches for, over a real repository: a commit vouches for every file of its tree,
//! and a directory, which is no commit, vouches for nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::commit_reader::CommitReader;
use crate::dir::DirStore;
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

fn staged_id(top: &Path, rel: &str) -> String {
    git(top, &["rev-parse", &format!(":reg/{rel}")])
}

#[test]
fn a_directory_vouches_for_nothing_whatever_git_holds_of_it() {
    let (_d, _top, store) = repo();
    assert_eq!(
        store.vouched("").unwrap(),
        None,
        "a staged, unchanged file of a work tree"
    );
    let outside = mockspace_manifest::scratch::tempdir().unwrap();
    std::fs::write(outside.path().join("a.toml"), "a = 1\n").unwrap();
    let store = DirStore::new(outside.path().to_path_buf());
    assert_eq!(store.vouched("").unwrap(), None, "outside any work tree");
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
