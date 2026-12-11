//! Faults the store's own directory backend meets today through its public surface, run as any
//! user, root included.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};
use sketch_a_staged_directory_write_puts_back_removals_new_directories_and_both_swaps as model;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sketch-today-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A directory at the path of a put that holds only a file in flight: no listing shows it, so
/// `check_against` lets the put through, and the write fails after the check.
#[test]
fn a_directory_holding_only_a_file_in_flight_fails_a_put_after_the_check_today() {
    let root = scratch("in-flight");
    let store = DirStore::new(&root);
    store
        .apply(&Edit::new().put("a", "a0"), "m", &Reapply)
        .unwrap();
    fs::create_dir_all(root.join("c")).unwrap();
    fs::write(root.join("c/.mockspace-store-tmp-9-9"), "left by a crash").unwrap();
    assert_eq!(
        store.list("").unwrap(),
        ["a"],
        "the directory and its file are not listed"
    );
    let err = store
        .apply(&Edit::new().put("a", "a1").put("c", "c"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(err, StoreError::Io { .. }),
        "the fault is met after the check, not refused by it"
    );
    assert_eq!(
        store.read("a").unwrap().as_deref(),
        Some(&b"a1"[..]),
        "today the file before it stays written"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The same fixture under the designed write: the directory is taken away before the rename, its
/// file in flight refuses that, and the put before it is put back.
#[test]
fn the_same_fault_under_the_design_leaves_the_tree_as_it_was() {
    let root = scratch("in-flight-model");
    fs::write(root.join("a"), "a0").unwrap();
    fs::create_dir_all(root.join("c")).unwrap();
    fs::write(root.join("c/.mockspace-store-tmp-9-9"), "left by a crash").unwrap();
    let r = model::apply(
        &root,
        &model::Edit::new().put("a", "a1").put("c", "c"),
        &model::Clean,
    );
    assert!(
        matches!(&r, Err(model::ApplyError::Io { step: "rmdir", not_put_back }) if not_put_back.is_empty()),
        "{r:?}"
    );
    assert_eq!(
        fs::read(root.join("a")).unwrap(),
        b"a0",
        "the put before the fault was not put back"
    );
    assert!(root.join("c/.mockspace-store-tmp-9-9").exists());
    let _ = fs::remove_dir_all(&root);
}

/// A link to a directory that holds files is walked into by the listing, so a put over it is
/// refused before anything is written: it is no fault of the write.
#[test]
fn a_link_to_a_directory_holding_files_is_refused_before_anything_today() {
    let root = scratch("link-dir");
    let store = DirStore::new(&root);
    store
        .apply(&Edit::new().put("a", "a0").put("dir/x", "x"), "m", &Reapply)
        .unwrap();
    symlink(root.join("dir"), root.join("c")).unwrap();
    let err = store
        .apply(&Edit::new().put("a", "a1").put("c", "c"), "m", &Reapply)
        .unwrap_err();
    assert!(matches!(err, StoreError::InvalidPath {
        why: "it is a directory holding files",
        ..
    }));
    assert_eq!(store.read("a").unwrap().as_deref(), Some(&b"a0"[..]));
    let _ = fs::remove_dir_all(&root);
}
