//! The fault the store's own directory backend meets today through its public surface, as any
//! user, root included, which the design refuses before anything is written.

use std::fs;
use std::path::PathBuf;

use mockspace_store::{DirStore, Edit, Reader, Reapply, Store, StoreError};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sketch-norecord-today-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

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
