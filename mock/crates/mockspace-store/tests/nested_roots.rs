//! Two writers through the directory backend on roots one under the other are not ordered, and a
//! guarded write refuses a file the other changed since it was read.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use mockspace_store::{DirStore, Drift, Edit, Reader, Reapply, Store, StoreError};

/// The outer store, over `data`, and the inner one, over `data/inner`.
fn nested() -> (tempfile::TempDir, DirStore, DirStore) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let outer = d.path().join("data");
    let inner = outer.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    (d, DirStore::new(&outer), DirStore::new(&inner))
}

// Mutation: let the outer store keep what it read of a file and compare the guard with that, so
// a write by the inner store is not seen.
#[test]
fn a_guarded_write_refuses_a_file_the_writer_on_the_nested_root_changed_since_it_was_read() {
    let (_keep, outer, inner) = nested();
    inner
        .apply(&Edit::new().put("x", "read"), "m", &Reapply)
        .unwrap();
    let read = outer.read("inner/x").unwrap().unwrap();
    inner
        .apply(&Edit::new().put("x", "written by the inner"), "m", &Reapply)
        .unwrap();
    let err = outer
        .apply(
            &Edit::new().replace("inner/x", read, "computed from what was read"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    let StoreError::Moved {
        files,
    } = err
    else {
        panic!("refused as {err:?}, and not as moved");
    };
    assert_eq!(files, [("inner/x".to_owned(), Drift::Changed)]);
    assert_eq!(
        inner.read("x").unwrap().as_deref(),
        Some(&b"written by the inner"[..]),
        "the refused write changed the file"
    );
}

// Mutation: make the inner store write through the outer one, or the other way round, with a
// state of its own that the other does not see.
#[test]
fn two_stores_on_nested_roots_share_no_state_and_each_sees_the_other_s_write() {
    let (_keep, outer, inner) = nested();
    outer
        .apply(&Edit::new().put("a", "outer"), "m", &Reapply)
        .unwrap();
    inner
        .apply(&Edit::new().put("b", "inner"), "m", &Reapply)
        .unwrap();
    assert_eq!(outer.list("").unwrap(), ["a", "inner/b"]);
    assert_eq!(inner.list("").unwrap(), ["b"]);
    assert_eq!(
        outer.read("inner/b").unwrap().as_deref(),
        Some(&b"inner"[..])
    );
    // a guarded write by either, over what the other wrote, is judged by the files themselves
    inner
        .apply(
            &Edit::new().replace("b", "inner", "inner again"),
            "m",
            &Reapply,
        )
        .unwrap();
    outer
        .apply(
            &Edit::new().replace("inner/b", "inner again", "outer again"),
            "m",
            &Reapply,
        )
        .unwrap();
    assert_eq!(
        inner.read("b").unwrap().as_deref(),
        Some(&b"outer again"[..])
    );
}
