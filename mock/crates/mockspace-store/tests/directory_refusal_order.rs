//! The order in which the directory backend refuses an edit: a path is refused as invalid before
//! anything else is refused, and that includes a put over a directory that holds a name the edit
//! does not remove, which the plan finds by reading the disk.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::path::PathBuf;

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};

fn directory() -> (tempfile::TempDir, DirStore, PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    std::fs::create_dir_all(&root).unwrap();
    (d, DirStore::new(&root), root)
}

// Mutation: check the guards before the plan reads the directory, as the write did; the edit is
// then refused as moved.
#[test]
fn an_edit_with_a_moved_file_and_a_put_over_a_directory_in_the_way_is_refused_as_invalid() {
    let (_keep, store, root) = directory();
    std::fs::write(root.join("f"), "changed meanwhile").unwrap();
    std::fs::create_dir_all(root.join("c")).unwrap();
    std::fs::write(root.join("c/.mockspace-store-tmp-9-9"), "left by a crash").unwrap();
    let err = store
        .apply(
            &Edit::new()
                .replace("f", "read earlier", "new")
                .put("c", "file"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "c"),
        "refused as {err:?}, and not as invalid"
    );
    assert_eq!(
        store.read("f").unwrap().as_deref(),
        Some(&b"changed meanwhile"[..]),
        "the moved file was written"
    );
}

// Mutation: leave the guards out of the directory write; the control that a moved file is still
// refused as moved where nothing is in the way.
#[test]
fn a_moved_file_alone_is_still_refused_as_moved() {
    let (_keep, store, root) = directory();
    std::fs::write(root.join("f"), "changed meanwhile").unwrap();
    let err = store
        .apply(
            &Edit::new().replace("f", "read earlier", "new"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    assert!(matches!(err, StoreError::Moved { .. }), "{err:?}");
}
