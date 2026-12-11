//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::PathBuf;

use mockspace_lint_rules::verdict::VerdictCache;
use mockspace_registry::IndexKeeper;

use super::super::{DiskVerdicts, test_base};
use super::IndexStore;

/// Every packed file under `dir`, recursively.
fn packs_under(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|e| e == "pack") {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn a_record_of_the_index_is_kept_whole_whatever_bytes_it_holds() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let base = dir.path().join("store");
    let record: Vec<u8> = (0 ..= 255u8).chain([0xFF, b'v', b'r', b'1']).collect();
    test_base::with(base, || {
        let store = IndexStore::open(&repo).expect("the index's store opens");
        let key = store.digest(&[b"source"]);
        assert_eq!(store.replay(&key), None);
        store.keep(&key, &record);
        assert_eq!(store.replay(&key).as_deref(), Some(record.as_slice()));
        drop(store);
        let again = IndexStore::open(&repo).expect("the index's store opens");
        assert_eq!(again.replay(&key).as_deref(), Some(record.as_slice()));
    });
}

#[test]
fn the_first_open_of_a_new_generation_finds_the_records_and_writes_them_again() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let base = dir.path().join("store");
    let key;
    {
        let store = IndexStore::open_in(&base, &repo).expect("the index's store opens");
        key = store.digest(&[b"source"]);
        store.keep(&key, b"a record");
    }
    assert_eq!(packs_under(&base).len(), 1, "one generation's file");
    {
        let later = IndexStore::open_in_the_next_generation(&base, &repo)
            .expect("the store opens a generation on");
        assert_eq!(later.replay(&key).as_deref(), Some(b"a record".as_slice()));
    }
    assert_eq!(
        packs_under(&base).len(),
        2,
        "the record read from the generation before is written into the new one"
    );
    let again = IndexStore::open_in_the_next_generation(&base, &repo)
        .expect("the store opens a generation on");
    assert_eq!(again.replay(&key).as_deref(), Some(b"a record".as_slice()));
    assert_eq!(packs_under(&base).len(), 2, "and no third file is made");
}

#[test]
fn the_index_is_kept_in_a_directory_of_its_own_beside_the_verdict_store() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let base = dir.path().join("store");
    let own = DiskVerdicts::index_directory(&base);
    assert_ne!(own, base);
    assert_eq!(own.parent(), base.parent(), "beside it, not inside it");
    test_base::with(base.clone(), || {
        let verdicts = DiskVerdicts::open(&repo, "pack").expect("the verdict store opens");
        let vkey = verdicts.digest(&[b"verdict"]);
        verdicts.remember(&vkey, "a verdict");
        let index = IndexStore::open(&repo).expect("the index's store opens");
        let ikey = index.digest(&[b"source"]);
        index.keep(&ikey, b"a record");
        assert_eq!(packs_under(&base).len(), 1, "the verdict store's own file");
        assert_eq!(packs_under(&own).len(), 1, "the index's own file");
        assert_eq!(
            verdicts.replay(&ikey),
            None,
            "a run of the lints meets no record of the index"
        );
    });
}
