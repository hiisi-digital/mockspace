//! What the directory backend refuses and writes that the ref backend has no case of: a directory
//! on disk holding names the store does not list.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::path::{Path, PathBuf};

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};

fn directory() -> (tempfile::TempDir, DirStore, PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    std::fs::create_dir_all(&root).unwrap();
    (d, DirStore::new(&root), root)
}

fn tree(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            out.push(
                path.strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned(),
            );
            if std::fs::symlink_metadata(&path).unwrap().is_dir() {
                walk(root, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

// Mutation: leave out the check of the directory in the way; the put before it in path order is
// then written and the put over the directory fails after it.
#[test]
fn a_put_over_a_directory_holding_a_name_the_edit_does_not_remove_is_refused_before_anything() {
    let (_keep, store, root) = directory();
    store
        .apply(&Edit::new().put("a", "a0"), "seed", &Reapply)
        .unwrap();
    std::fs::create_dir_all(root.join("c")).unwrap();
    std::fs::write(root.join("c/.mockspace-store-tmp-9-9"), "left by a crash").unwrap();
    let before = tree(&root);
    assert_eq!(
        store.list("").unwrap(),
        ["a"],
        "the name in flight is no part of the listing"
    );
    let err = store
        .apply(&Edit::new().put("a", "a1").put("c", "c"), "m", &Reapply)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::InvalidPath { path, .. } if path == "c"),
        "{err}"
    );
    assert_eq!(
        store.read("a").unwrap().as_deref(),
        Some(&b"a0"[..]),
        "a put before the refusal was written"
    );
    assert_eq!(
        tree(&root),
        before,
        "something of the refused edit is on the disk"
    );
}

// The control: the same directory, once the name in it is the edit's own removal, is made a file.
#[test]
fn a_put_over_a_directory_holding_only_names_the_edit_removes_is_written() {
    let (_keep, store, root) = directory();
    store
        .apply(&Edit::new().put("c/x", "x"), "seed", &Reapply)
        .unwrap();
    store
        .apply(
            &Edit::new().remove("c/x").put("c", "now a file"),
            "m",
            &Reapply,
        )
        .unwrap();
    assert_eq!(
        store.read("c").unwrap().as_deref(),
        Some(&b"now a file"[..])
    );
    assert_eq!(tree(&root), ["c"]);
}
