//! What the directory backend does with a put whose own path is a link to a directory, and with a
//! put whose bytes land inside a directory the same edit makes a file of: it refuses both as
//! invalid, before anything is written, kept or staged.

#![cfg(unix)]

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};

/// A scratch directory holding the store's root, `data`, beside room for what a link leads to.
fn directory() -> (tempfile::TempDir, DirStore, PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    std::fs::create_dir_all(&root).unwrap();
    (d, DirStore::new(&root), root)
}

/// Every name under `dir`, a link and a name in flight among them, links not followed.
fn tree(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&path).unwrap();
            let mut name = path
                .strip_prefix(base)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            if kind.file_type().is_symlink() {
                name.push_str(" -> link");
            }
            out.push(name);
            if kind.is_dir() {
                walk(base, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn is_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

// Mutation: take away the directory a link leads to, as the plan did, and stage the bytes beside
// it; the put is then written over the directory the link pointed at.
#[test]
fn a_put_at_a_link_to_an_empty_directory_in_the_root_is_refused_before_anything() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(root.join("real")).unwrap();
    symlink("real", root.join("lnk")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(&Edit::new().put("ok", "1").put("lnk", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "lnk"),
        "{err}"
    );
    assert_eq!(
        store.read("ok").unwrap(),
        None,
        "the valid half was written"
    );
    assert!(
        is_dir(&root.join("real")),
        "the directory the link leads to was taken away"
    );
    assert_eq!(
        tree(keep.path()),
        before,
        "something was written, made or left in flight"
    );
}

// Mutation: as above, with the directory outside the root, where nothing of the store's reaches.
#[test]
fn a_put_at_a_link_to_a_directory_outside_the_root_leaves_it_standing() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(keep.path().join("outside")).unwrap();
    symlink("../outside", root.join("lnk")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(&Edit::new().put("ok", "1").put("lnk", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "lnk"),
        "{err}"
    );
    assert!(
        is_dir(&keep.path().join("outside")),
        "the directory outside the root was taken away"
    );
    assert_eq!(
        tree(keep.path()),
        before,
        "something was staged beside the directory outside, or written in the root"
    );
}

// Mutation: look only at the last part of the path for a link, as the refusal first did; the
// directory a link earlier in the path leads to, outside the root, is then taken away and the
// bytes are staged beside it.
#[test]
fn a_put_over_a_directory_reached_through_a_link_out_of_the_root_is_refused_before_anything() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(keep.path().join("outside/sub")).unwrap();
    symlink("../outside", root.join("l")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(&Edit::new().put("ok", "1").put("l/sub", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "l/sub"),
        "{err:?}"
    );
    assert!(
        is_dir(&keep.path().join("outside/sub")),
        "the directory outside the root was taken away"
    );
    assert_eq!(
        tree(keep.path()),
        before,
        "something was staged beside the directory outside, or written in the root"
    );
}

// Mutation: as above, with the directory inside the root.
#[test]
fn a_put_over_a_directory_reached_through_a_link_in_the_root_is_refused_before_anything() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(root.join("real/sub")).unwrap();
    symlink("real", root.join("l")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(&Edit::new().put("ok", "1").put("l/sub", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "l/sub"),
        "{err:?}"
    );
    assert_eq!(tree(keep.path()), before, "something was written or staged");
}

// Mutation: compare where bytes land by the paths as given, which see no link; the put through
// the link is then staged and renamed into a directory the same edit has taken away, and the write
// fails in its renames after the first put.
#[test]
fn bytes_that_land_inside_a_directory_the_edit_makes_a_file_of_are_refused_before_anything() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(root.join("d")).unwrap();
    symlink("d", root.join("l")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(
            &Edit::new().put("a", "1").put("d", "2").put("l/x", "3"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "l/x"),
        "{err:?}"
    );
    assert_eq!(
        tree(keep.path()),
        before,
        "something was written, made or left in flight"
    );
}

// Mutation: leave out the refusal of a put over a directory reached through a link, and the look
// for bytes that land inside a directory the edit takes away; the put through the link is then
// staged inside that directory and the write fails in its renames.
#[test]
fn bytes_that_land_under_a_directory_the_edit_takes_away_by_a_link_are_refused_before_anything() {
    let (keep, store, root) = directory();
    std::fs::create_dir_all(root.join("d/sub")).unwrap();
    symlink("d", root.join("l")).unwrap();
    let before = tree(keep.path());
    let err = store
        .apply(
            &Edit::new().put("a", "1").put("d", "2").put("l/sub", "3"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "l/sub"),
        "{err:?}"
    );
    assert_eq!(
        tree(keep.path()),
        before,
        "something was written, made or left in flight"
    );
}

// Mutation: refuse every put through a link to a directory, which is written where the link
// leads where the edit does not make a file of that directory.
#[test]
fn bytes_that_land_in_a_directory_the_edit_leaves_are_written_through_the_link() {
    let (_keep, store, root) = directory();
    std::fs::create_dir_all(root.join("d")).unwrap();
    symlink("d", root.join("l")).unwrap();
    store
        .apply(&Edit::new().put("a", "1").put("l/x", "3"), "m", &Reapply)
        .unwrap();
    assert_eq!(std::fs::read(root.join("d/x")).unwrap(), b"3");
}

// Mutation: refuse every put at a link, which a link to a file must not be.
#[test]
fn a_put_at_a_link_to_a_file_is_still_written_through() {
    let (keep, store, root) = directory();
    std::fs::write(keep.path().join("target"), "old").unwrap();
    symlink("../target", root.join("lnk")).unwrap();
    store
        .apply(&Edit::new().put("lnk", "new"), "m", &Reapply)
        .unwrap();
    assert_eq!(std::fs::read(keep.path().join("target")).unwrap(), b"new");
    assert!(
        std::fs::symlink_metadata(root.join("lnk"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link was replaced by a file of its own"
    );
}
