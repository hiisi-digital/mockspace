//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::Path;
use std::process::Command;

use super::reference_files::tracked;

/// A tracked file whose path is not UTF-8 is named, never passed over, and the files beside it
/// are listed as before. The control is the file beside it.
#[test]
fn a_path_that_is_not_utf8_is_named_and_not_dropped() {
    use std::os::unix::ffi::OsStrExt;
    let d = repo();
    let root = d.path();
    std::fs::create_dir_all(root.join("mock")).unwrap();
    let odd = root
        .join("mock")
        .join(std::ffi::OsStr::from_bytes(b"odd-\xff.md"));
    std::fs::write(&odd, "x").unwrap();
    std::fs::write(root.join("mock/plain.md"), "x").unwrap();
    git(root, &["add", "mock"]);
    let listed = tracked(root, &[&root.join("mock")], None).unwrap();
    assert_eq!(names(root, listed.files), ["mock/plain.md"]);
    assert_eq!(listed.not_utf8.len(), 1, "{:?}", listed.not_utf8);
    assert!(
        listed.not_utf8[0].starts_with("mock/odd-"),
        "{:?}",
        listed.not_utf8
    );
}

fn git(dir: &Path, args: &[&str]) {
    let s = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap();
    assert!(s.success(), "git {args:?}");
}

fn repo() -> tempfile::TempDir {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    d
}

fn names(root: &Path, files: Vec<std::path::PathBuf>) -> Vec<String> {
    files
        .iter()
        .map(|f| f.strip_prefix(root).unwrap().to_string_lossy().into_owned())
        .collect()
}

/// Staged files and links are listed, a link to be read as what it reaches, and untracked and
/// ignored files are not. The control is the staged file, which is listed.
#[test]
fn what_git_tracks_is_listed_and_nothing_else() {
    let d = repo();
    let root = d.path();
    std::fs::create_dir_all(root.join("mock/notes")).unwrap();
    std::fs::write(root.join(".gitignore"), "mock/notes/ignored.md\n").unwrap();
    std::fs::write(root.join("mock/notes/staged.md"), "x").unwrap();
    std::fs::write(root.join("mock/notes/untracked.md"), "x").unwrap();
    std::fs::write(root.join("mock/notes/ignored.md"), "x").unwrap();
    std::os::unix::fs::symlink("../..", root.join("mock/notes/up")).unwrap();
    std::os::unix::fs::symlink("staged.md", root.join("mock/notes/copy.md")).unwrap();
    git(root, &[
        "add",
        ".gitignore",
        "mock/notes/staged.md",
        "mock/notes/up",
        "mock/notes/copy.md",
    ]);
    let listed = tracked(root, &[&root.join("mock")], None).unwrap().files;
    assert_eq!(names(root, listed), [
        "mock/notes/copy.md",
        "mock/notes/staged.md",
        "mock/notes/up"
    ]);
}

/// A listing git cannot make is an error and not an empty list, so a run says so.
#[test]
fn a_directory_in_no_repository_cannot_be_listed() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let why = tracked(d.path(), &[d.path()], None).unwrap_err();
    assert!(why.contains("git does not list"), "{why}");
}

/// `git commit <path>` commits a temporary index and leaves `.git/index` as it was, so only the
/// index the hook was handed lists the file it adds. The control is the same call without it.
#[test]
fn the_index_the_hook_was_given_is_the_one_listed() {
    let d = repo();
    let root = d.path();
    std::fs::create_dir_all(root.join("mock")).unwrap();
    std::fs::write(root.join("mock/base.md"), "x").unwrap();
    git(root, &["add", "mock/base.md"]);
    git(root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("mock/added.md"), "x").unwrap();
    std::fs::copy(root.join(".git/index"), root.join(".git/next-index")).unwrap();
    let s = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["add", "mock/added.md"])
        .env("GIT_INDEX_FILE", root.join(".git/next-index"))
        .status()
        .unwrap();
    assert!(s.success());
    let with = tracked(
        root,
        &[&root.join("mock")],
        Some(&root.join(".git/next-index")),
    )
    .unwrap()
    .files;
    assert_eq!(names(root, with), ["mock/added.md", "mock/base.md"]);
    let without = tracked(root, &[&root.join("mock")], None).unwrap().files;
    assert_eq!(names(root, without), ["mock/base.md"]);
}
