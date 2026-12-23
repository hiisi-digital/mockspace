//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a call of the verb that builds the registry index says it did, over a registry of three
//! files and a store of the index of its own.

use std::path::{Path, PathBuf};

use super::registry_index::index;
use crate::lint::verdicts::IndexStore;
use crate::registry::Env;

const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "ticket"
title = "Tickets"

[[registry.namespace.field]]
name = "title"
type = "string"
"#;

/// A project holding a registry of three files, its mock directory read as the engine reads it.
fn project() -> (tempfile::TempDir, PathBuf, Env) {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let mock = repo.join("mock");
    std::fs::create_dir_all(mock.join("registry/sub")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    for (name, id) in [("a.toml", "a"), ("sub/b.toml", "b"), ("c.toml", "c")] {
        write(&mock, name, id, "T");
    }
    let env = Env::from_dir(&mock).expect("the project's config reads");
    (dir, repo, env)
}

fn write(mock: &Path, name: &str, id: &str, title: &str) {
    std::fs::write(
        mock.join("registry").join(name),
        format!("[[ticket]]\nid = \"{id}\"\ntitle = \"{title}\"\n"),
    )
    .unwrap();
}

#[test]
fn a_first_call_carries_every_source() {
    let (dir, repo, env) = project();
    let store = IndexStore::open_in(&dir.path().join("index"), &repo).unwrap();
    let said = index(&env, Some(&store)).unwrap();
    assert_eq!(
        said,
        "registry index: carried 3 of 3 sources, 0 from the index"
    );
}

#[test]
fn a_second_call_carries_none_and_says_so() {
    let (dir, repo, env) = project();
    let store = IndexStore::open_in(&dir.path().join("index"), &repo).unwrap();
    index(&env, Some(&store)).unwrap();
    let said = index(&env, Some(&store)).unwrap();
    assert_eq!(
        said,
        "registry index: carried 0 of 3 sources, 3 from the index"
    );
    drop(store);
    let again = IndexStore::open_in(&dir.path().join("index"), &repo).unwrap();
    assert_eq!(
        index(&env, Some(&again)).unwrap(),
        "registry index: carried 0 of 3 sources, 3 from the index",
        "the index is kept in the store, not in the process"
    );
}

#[test]
fn a_call_after_one_source_changed_carries_that_one_and_says_so() {
    let (dir, repo, env) = project();
    let store = IndexStore::open_in(&dir.path().join("index"), &repo).unwrap();
    index(&env, Some(&store)).unwrap();
    write(&repo.join("mock"), "sub/b.toml", "b", "changed");
    let said = index(&env, Some(&store)).unwrap();
    assert_eq!(
        said,
        "registry index: carried 1 of 3 sources, 2 from the index"
    );
    let after = index(&env, Some(&store)).unwrap();
    assert_eq!(
        after,
        "registry index: carried 0 of 3 sources, 3 from the index"
    );
}

#[test]
fn a_call_with_no_store_carries_every_source_and_says_it_kept_none() {
    let (_dir, _repo, env) = project();
    let said = index(&env, None).unwrap();
    assert_eq!(
        said,
        "registry index: no store, carried 3 of 3 sources and kept none"
    );
}
