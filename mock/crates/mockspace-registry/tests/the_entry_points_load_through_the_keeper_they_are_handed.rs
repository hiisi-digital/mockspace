//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The query and the links of a registry load through the keeper they are handed, as any other load
//! does, and from nothing where they are handed none.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::collections::BTreeMap;
use std::sync::Mutex;

use mockspace_registry::{Env, IndexKeeper, cmd_links, cmd_query};

/// A keeper that holds every record in memory and counts the records kept.
#[derive(Default)]
struct Held {
    records: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl IndexKeeper for Held {
    fn digest(&self, parts: &[&[u8]]) -> String {
        parts
            .iter()
            .map(|p| format!("{}:{}", p.len(), String::from_utf8_lossy(p)))
            .collect::<Vec<_>>()
            .join("/")
    }

    fn replay(&self, key: &str) -> Option<Vec<u8>> {
        self.records.lock().unwrap().get(key).cloned()
    }

    fn keep(&self, key: &str, record: &[u8]) {
        self.records
            .lock()
            .unwrap()
            .insert(key.to_string(), record.to_vec());
    }
}

impl Held {
    fn kept(&self) -> usize {
        self.records.lock().unwrap().len()
    }
}

fn project() -> (tempfile::TempDir, Env) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = d.path().join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::write(
        mock.join("mockspace.toml"),
        "project_name = \"kept\"\n\n[[registry.namespace]]\nkey = \"k0\"\ntitle = \"Zero\"\n",
    )
    .unwrap();
    std::fs::write(mock.join("registry/a.toml"), "[[k0]]\nid = \"a\"\n").unwrap();
    let env = Env::from_dir(&mock).unwrap();
    (d, env)
}

#[test]
fn a_query_loads_through_the_keeper_it_is_handed() {
    let (_d, env) = project();
    let keeper = Held::default();
    cmd_query(&env, "k0", None);
    assert_eq!(
        keeper.kept(),
        0,
        "control: a query handed none keeps nothing"
    );
    cmd_query(&env, "k0", Some(&keeper));
    assert!(
        keeper.kept() > 0,
        "the query kept the record of the source it read"
    );
}

#[test]
fn links_load_through_the_keeper_they_are_handed() {
    let (_d, env) = project();
    let keeper = Held::default();
    cmd_links(&env, "k0::a", None);
    assert_eq!(keeper.kept(), 0, "control: links handed none keep nothing");
    cmd_links(&env, "k0::a", Some(&keeper));
    assert!(
        keeper.kept() > 0,
        "the links kept the record of the source they read"
    );
}
