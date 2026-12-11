//! `Reader::files_about`: the files at the paths it is given, at a parent of one, or under one, and
//! no other. Run on every backend from one body, since the check of an edit reads through it.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use std::collections::BTreeSet;

use common::World;
use mockspace_store::{DirStore, Edit, Reapply, RefPair, RefStore, RetryPolicy, Store};

fn body(store: &dyn Store) {
    store
        .apply(
            &Edit::new()
                .put("p", "p")
                .put("q/r", "r")
                .put("q/s/t", "t")
                .put("u/v", "v")
                .put("w", "w"),
            "seed",
            &Reapply,
        )
        .unwrap();
    let about =
        |paths: &[&str]| -> Vec<String> { store.files_about(paths).unwrap().into_iter().collect() };
    assert_eq!(about(&[]), Vec::<String>::new(), "no path, no file");
    assert_eq!(about(&["w"]), ["w"], "a path that is a file");
    assert_eq!(
        about(&["nothing"]),
        Vec::<String>::new(),
        "a path that is not there"
    );
    assert_eq!(
        about(&["q"]),
        ["q/r", "q/s/t"],
        "what lies under a directory"
    );
    assert_eq!(about(&["q/s"]), ["q/s/t"]);
    assert_eq!(about(&["q/r/new"]), ["q/r"], "the parent that is a file");
    assert_eq!(
        about(&["p/x/y"]),
        ["p"],
        "a parent two levels up that is a file"
    );
    assert_eq!(
        about(&["u/new"]),
        Vec::<String>::new(),
        "a parent that is a directory is no file"
    );
    assert_eq!(
        about(&["q/r/new", "q", "p/x/y", "w"]),
        ["p", "q/r", "q/s/t", "w"],
        "the files of every path, and none of u"
    );
    assert_eq!(
        about(&["q/r/new", "q", "p/x/y", "w"])
            .into_iter()
            .collect::<BTreeSet<_>>(),
        store
            .list("")
            .unwrap()
            .into_iter()
            .filter(|f| f != "u/v")
            .collect(),
        "what the listing of the whole store gives, less what no path asks about"
    );
}

#[test]
fn files_about_gives_the_paths_their_parents_and_what_lies_under_them_and_nothing_else() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    body(&DirStore::new(d.path().join("data")));

    let w = World::new();
    body(
        &RefStore::new(
            w.clone_dir("a"),
            w.remote(),
            RefPair::ref_form("registry/probe").unwrap(),
        )
        .with_retry(RetryPolicy::immediate(3)),
    );

    let w = World::new();
    body(
        &RefStore::new(
            w.clone_dir("a"),
            w.remote(),
            RefPair::branch_form("registry/probe").unwrap(),
        )
        .with_retry(RetryPolicy::immediate(3)),
    );
}
