//! The guard of an edit, run on every backend from one body: a guarded entry holds where the file
//! holds the bytes it was computed from, and where it does not the write is refused, names the
//! file and writes nothing.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use common::World;
use mockspace_store::{
    DirStore,
    Drift,
    Edit,
    Reader,
    Reapply,
    RefPair,
    RefStore,
    RetryPolicy,
    Store,
    StoreError,
};

/// Runs `body` on a directory, on a ref and on a branch, each empty, and says which when it fails.
fn on_every_backend(body: impl Fn(&str, &dyn Store)) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    body("directory", &DirStore::new(d.path().join("data")));
    for (name, pair) in [
        ("ref", RefPair::ref_form("registry/probe").unwrap()),
        ("branch", RefPair::branch_form("registry/probe").unwrap()),
    ] {
        let w = World::new();
        let store =
            RefStore::new(w.clone_dir("a"), w.remote(), pair).with_retry(RetryPolicy::immediate(3));
        body(name, &store);
    }
}

fn seed(store: &dyn Store, files: &[(&str, &str)]) {
    let mut edit = Edit::new();
    for (path, bytes) in files {
        edit = edit.put(*path, *bytes);
    }
    store.apply(&edit, "seed", &Reapply).unwrap();
}

fn read(store: &dyn Store, path: &str) -> Option<String> {
    store
        .read(path)
        .unwrap()
        .map(|b| String::from_utf8(b).unwrap())
}

fn moved(err: StoreError) -> Vec<(String, Drift)> {
    match err {
        StoreError::Moved {
            files,
        } => files,
        other => panic!("not Moved: {other}"),
    }
}

// Mutation: leave the guards out of the comparison, or write the files that did not move before
// the refusal.
#[test]
fn a_guarded_edit_over_a_file_that_changed_writes_nothing_and_names_it() {
    on_every_backend(|name, store| {
        seed(store, &[("a", "a0"), ("b", "b0"), ("c", "c0")]);
        let edit = Edit::new()
            .replace("a", "a0", "a1")
            .replace("b", "b0", "b1")
            .replace("c", "c0", "c1");
        seed(store, &[("b", "changed by another")]);
        let err = store.apply(&edit, "m", &Reapply).unwrap_err();
        assert_eq!(moved(err), [("b".to_owned(), Drift::Changed)], "{name}");
        assert_eq!(read(store, "a").as_deref(), Some("a0"), "{name}");
        assert_eq!(
            read(store, "b").as_deref(),
            Some("changed by another"),
            "{name}"
        );
        assert_eq!(read(store, "c").as_deref(), Some("c0"), "{name}");
    });
}

// Mutation: refuse a guard that holds, or write only some of the entries.
#[test]
fn a_guarded_edit_over_unchanged_files_writes_all_of_them() {
    on_every_backend(|name, store| {
        seed(store, &[("a", "a0"), ("b", "b0"), ("gone", "g0")]);
        let applied = store
            .apply(
                &Edit::new()
                    .replace("a", "a0", "a1")
                    .replace("b", "b0", "b1")
                    .create("new/c", "c1")
                    .remove_holding("gone", "g0"),
                "m",
                &Reapply,
            )
            .unwrap();
        assert!(applied.changed, "{name}");
        assert_eq!(read(store, "a").as_deref(), Some("a1"), "{name}");
        assert_eq!(read(store, "b").as_deref(), Some("b1"), "{name}");
        assert_eq!(read(store, "new/c").as_deref(), Some("c1"), "{name}");
        assert_eq!(read(store, "gone"), None, "{name}");
    });
}

// Mutation: name every drift as changed, or leave the guard of a create or a removal unchecked.
#[test]
fn a_guard_over_a_file_that_is_gone_or_has_appeared_is_named_as_such() {
    on_every_backend(|name, store| {
        seed(store, &[("b", "b0"), ("c", "c0")]);
        let edit = Edit::new()
            .replace("a", "a0", "a1")
            .create("b", "b1")
            .remove_holding("c", "other")
            .remove_holding("d", "d0");
        let err = store.apply(&edit, "m", &Reapply).unwrap_err();
        assert_eq!(
            moved(err),
            [
                ("a".to_owned(), Drift::Gone),
                ("b".to_owned(), Drift::Appeared),
                ("c".to_owned(), Drift::Changed),
                ("d".to_owned(), Drift::Gone),
            ],
            "{name}"
        );
        assert_eq!(read(store, "b").as_deref(), Some("b0"), "{name}");
        assert_eq!(read(store, "c").as_deref(), Some("c0"), "{name}");
    });
}

// Mutation: stop at the first file that moved.
#[test]
fn every_moved_file_is_named_not_only_the_first() {
    on_every_backend(|name, store| {
        seed(store, &[("a", "a0"), ("b", "b0"), ("c", "c0"), ("d", "d0")]);
        let edit = Edit::new()
            .replace("a", "a0", "a1")
            .replace("b", "b0", "b1")
            .replace("c", "c0", "c1")
            .replace("d", "d0", "d1");
        seed(store, &[("a", "x"), ("c", "x"), ("d", "x")]);
        let err = store.apply(&edit, "m", &Reapply).unwrap_err();
        assert_eq!(
            moved(err),
            [
                ("a".to_owned(), Drift::Changed),
                ("c".to_owned(), Drift::Changed),
                ("d".to_owned(), Drift::Changed),
            ],
            "{name}"
        );
    });
}

// Mutation: compare the guards before the paths are checked, or before the shape of the edit is.
#[test]
fn a_path_that_is_invalid_is_refused_as_invalid_before_it_is_refused_as_moved() {
    on_every_backend(|name, store| {
        seed(store, &[("moved", "m0"), ("file", "f")]);
        seed(store, &[("moved", "m1")]);
        for (what, edit) in [
            (
                "a path that leaves the store",
                Edit::new()
                    .replace("moved", "m0", "m2")
                    .put("../escape", "x"),
            ),
            (
                "a put below a file",
                Edit::new()
                    .replace("moved", "m0", "m2")
                    .put("file/under", "x"),
            ),
            (
                "a path given twice, one guarded",
                Edit::new()
                    .replace("moved", "m0", "m2")
                    .put("twice", "x")
                    .create("twice", "y"),
            ),
        ] {
            let err = store.apply(&edit, "m", &Reapply).unwrap_err();
            assert!(
                matches!(err, StoreError::InvalidPath { .. }),
                "{name}, {what}: {err}"
            );
        }
        assert_eq!(read(store, "moved").as_deref(), Some("m1"), "{name}");
        assert_eq!(read(store, "twice"), None, "{name}");
    });
}

// Mutation: skip the guard of an entry whose result is the bytes it replaces, or write a commit or
// a file for it.
#[test]
fn a_guarded_edit_whose_result_is_the_bytes_it_replaced_changes_nothing_and_still_refuses_a_moved_file()
 {
    on_every_backend(|name, store| {
        seed(store, &[("a", "a0")]);
        let still = Edit::new().replace("a", "a0", "a0");
        let applied = store.apply(&still, "m", &Reapply).unwrap();
        assert!(!applied.changed, "{name}: the same bytes change nothing");
        seed(store, &[("a", "a1")]);
        let err = store.apply(&still, "m", &Reapply).unwrap_err();
        assert_eq!(moved(err), [("a".to_owned(), Drift::Changed)], "{name}");
        assert_eq!(read(store, "a").as_deref(), Some("a1"), "{name}");
    });
}

// Mutation: let a guard reach an entry that has none, or refuse an edit of put and remove over a file
// that another writer changed.
#[test]
fn an_edit_without_a_guard_is_written_as_before() {
    on_every_backend(|name, store| {
        seed(store, &[("a", "a0"), ("b", "b0")]);
        let edit = Edit::new().put("a", "a1").remove("b").put("c", "c1");
        seed(store, &[("a", "changed"), ("b", "changed")]);
        let applied = store.apply(&edit, "m", &Reapply).unwrap();
        assert!(applied.changed, "{name}");
        assert_eq!(read(store, "a").as_deref(), Some("a1"), "{name}");
        assert_eq!(read(store, "b"), None, "{name}");
        assert_eq!(read(store, "c").as_deref(), Some("c1"), "{name}");
    });
}
