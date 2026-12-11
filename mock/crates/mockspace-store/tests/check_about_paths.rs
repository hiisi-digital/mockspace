//! What the check of an edit against the state it is written on asks of that state: its own paths,
//! the parents of them and what lies under a path a put replaces, and nothing of the rest of the
//! store.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};

fn directory() -> (tempfile::TempDir, DirStore, PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    std::fs::create_dir_all(&root).unwrap();
    (d, DirStore::new(&root), root)
}

/// A file whose name is not text, which a store cannot name.
fn not_text(dir: &std::path::Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join(OsStr::from_bytes(b"caf\xe9\xff"));
    std::fs::write(&file, "x").unwrap();
    file
}

// Mutation: ask the state for its whole listing, as the check did.
#[test]
fn a_name_that_is_not_text_outside_the_edit_does_not_refuse_it() {
    let (_keep, store, root) = directory();
    not_text(&root.join("elsewhere/deep"));
    assert!(
        store.list("").is_err(),
        "the listing of the whole store still refuses a name that is not text"
    );
    let r = store
        .apply(&Edit::new().put("a/b", "1").put("c", "2"), "m", &Reapply)
        .unwrap();
    assert!(r.changed);
    assert_eq!(store.read("a/b").unwrap().as_deref(), Some(&b"1"[..]));
    assert_eq!(store.read("c").unwrap().as_deref(), Some(&b"2"[..]));
}

// Mutation: leave out the walk under a path a put replaces; the name is then never met and the
// put over its directory fails part way instead of being refused.
#[test]
fn a_name_that_is_not_text_under_a_path_the_edit_replaces_still_refuses_it() {
    let (_keep, store, root) = directory();
    not_text(&root.join("d"));
    let err = store
        .apply(&Edit::new().put("ok", "1").put("d", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(matches!(err, StoreError::InvalidPath { .. }), "{err}");
    assert_eq!(
        store.read("ok").unwrap(),
        None,
        "the valid half was written"
    );
}

// Mutation: read a link leading nowhere as no entry, as the walk of a directory does for a name
// it cannot open; the put then goes on to fail where it makes the directory.
#[test]
fn an_ancestor_that_is_a_link_leading_nowhere_is_refused_before_anything_is_written() {
    let (_keep, store, root) = directory();
    symlink("nowhere", root.join("lnk")).unwrap();
    let err = store
        .apply(&Edit::new().put("ok", "1").put("lnk/x", "2"), "m", &Reapply)
        .unwrap_err();
    assert!(matches!(err, StoreError::InvalidPath { .. }), "{err}");
    assert_eq!(
        store.read("ok").unwrap(),
        None,
        "the valid half was written"
    );
    assert!(
        !root.join("nowhere").exists(),
        "nothing was made where the link leads"
    );
    // an edit that removes the link makes way for the put, as it does for a file
    store
        .apply(&Edit::new().remove("lnk").put("lnk/x", "2"), "m", &Reapply)
        .unwrap();
    assert_eq!(store.read("lnk/x").unwrap().as_deref(), Some(&b"2"[..]));
}

// Mutation: take a link to a directory for a file where it is a parent.
#[test]
fn an_ancestor_that_is_a_link_to_a_directory_is_no_refusal() {
    let (_keep, store, root) = directory();
    std::fs::create_dir_all(root.join("real")).unwrap();
    symlink("real", root.join("lnk")).unwrap();
    store
        .apply(&Edit::new().put("lnk/new", "n"), "m", &Reapply)
        .unwrap();
    assert_eq!(std::fs::read(root.join("real/new")).unwrap(), b"n");
}
