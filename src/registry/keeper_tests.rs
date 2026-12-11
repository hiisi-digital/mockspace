//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a load of the engine is handed a keeper, and that where it is not it opens no store.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::Env;
use super::keeper::{KEEPER_RUN, handed, keeper_for_run, load_for_run};
use crate::entry::registry_index::index;
use crate::lint::verdicts::{DiskVerdicts, IndexStore, test_base};

#[test]
fn no_keeper_is_handed_where_no_run_is_named_and_none_is_opened() {
    let mut opened = false;
    let got = handed(None, true, false, || {
        opened = true;
        Some(1)
    });
    assert_eq!((got, opened), (None, false));
    assert_eq!(handed(None, false, false, || Some(1)), None);
}

#[test]
fn a_named_run_hands_a_keeper_to_a_directory() {
    assert_eq!(handed(Some("run"), false, false, || Some(1)), Some(1));
}

#[test]
fn a_load_over_a_ref_is_handed_a_keeper_only_where_the_run_holds_the_ref_arms() {
    assert_eq!(handed(Some("run"), false, true, || Some(1)), None);
    assert_eq!(handed(Some("run"), true, true, || Some(1)), Some(1));
}

#[test]
fn the_keeper_a_load_is_handed_follows_the_constant() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    test_base::with(dir.path().join("store"), || {
        assert_eq!(
            keeper_for_run(&repo, false).is_some(),
            KEEPER_RUN.is_some(),
            "the constant names a run exactly where a keeper is handed"
        );
    });
}

const CONFIG: &str = "project_name = \"fixture\"\ncrate_prefix = \"fixture\"\n\n\
    [[registry.namespace]]\nkey = \"ticket\"\ntitle = \"Tickets\"\n\n\
    [[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\n";

fn write(mock: &Path, name: &str, title: &str) {
    std::fs::write(
        mock.join("registry").join(name),
        format!("[[ticket]]\nid = \"{name}\"\ntitle = \"{title}\"\n"),
    )
    .unwrap();
}

/// Every file under `dir` with its bytes.
fn held(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    out
}

/// A run of the engine over a project whose index was built by the verb and whose one source then
/// changed leaves the index's store as it found it where the constant names no run, and keeps the
/// changed source where it names one.
#[test]
fn a_load_of_the_engine_leaves_the_index_as_the_constant_says() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let mock = repo.join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    for name in ["a.toml", "b.toml"] {
        write(&mock, name, "T");
    }
    let env = Env::from_dir(&mock).unwrap();
    let base = dir.path().join("store");
    test_base::with(base.clone(), || {
        let store = IndexStore::open(&repo).unwrap();
        index(&env, Some(&store)).unwrap();
        drop(store);
        let own = DiskVerdicts::index_directory(&base);
        let before = held(&own);
        assert!(!before.is_empty(), "the verb built the index");
        write(&mock, "b.toml", "changed");
        let registry = load_for_run(&env, &repo).expect("the registry loads");
        drop(registry);
        let after = held(&own);
        if KEEPER_RUN.is_none() {
            assert_eq!(
                before, after,
                "a load of the engine read and wrote no index"
            );
        } else {
            assert_ne!(
                before, after,
                "a load through the index kept the changed source"
            );
        }
    });
}
