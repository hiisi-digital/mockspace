//! A ref store gives a reader of the tip it has now, which reads that tip whatever is written
//! after; a directory has no such state and gives none.
#![allow(unused_imports)]
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use common::{MOCK_REF, World, git, store};
use mockspace_store::{DirStore, Edit, Reader, Reapply, Store};

#[test]
fn a_pinned_reader_reads_the_tip_it_was_taken_at() {
    let w = World::new();
    let s = store(&w, "a");
    s.apply(
        &Edit::new().put("a", "1").put("sub/b", "b"),
        "one",
        &Reapply,
    )
    .unwrap();
    let pinned = s.pinned().unwrap().expect("a ref pins its tip");
    s.apply(&Edit::new().put("a", "2").put("c", "3"), "two", &Reapply)
        .unwrap();
    assert_eq!(s.read("a").unwrap().as_deref(), Some(b"2".as_slice()));
    assert_eq!(pinned.read("a").unwrap().as_deref(), Some(b"1".as_slice()));
    assert_eq!(pinned.read("c").unwrap(), None, "a file written after");
    let ids = pinned.vouched("").unwrap().expect("a tree names its ids");
    assert_eq!(ids.keys().collect::<Vec<_>>(), ["a", "sub/b"]);
    let tip = git(&w.bare, &["rev-parse", &format!("{MOCK_REF}~1:a")]);
    assert_eq!(ids["a"].as_str(), tip);
    let under = pinned.vouched("sub").unwrap().unwrap();
    assert_eq!(under.keys().collect::<Vec<_>>(), ["sub/b"]);
}

#[test]
fn a_directory_pins_nothing() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let store = DirStore::new(dir.path().to_path_buf());
    assert!(store.pinned().unwrap().is_none());
}
