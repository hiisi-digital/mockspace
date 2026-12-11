//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a load did, counted: with no keeper every source carried each time; through one, a second
//! load over unchanged sources carrying none, each thing that makes an entry not found, the two
//! that do not, a query over one kind, a refused read, a record that does not decode. The helpers
//! here serve the tests of each kind of file as well.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use super::{IndexKeeper, Reads, load_registry_kept};
use crate::{Kinds, Layer, RegistryStores, TextView};

pub(super) const KINDS: &str = r#"
[[registry.namespace]]
key = "k0"
title = "Kind zero"

[[registry.namespace.field]]
name = "title"
type = "string"

[[registry.namespace]]
key = "k1"
title = "Kind one"

[[registry.namespace.field]]
name = "title"
type = "string"
"#;

/// A keeper in memory, its digest the parts as written under a salt that stands for the code
/// that made an entry. Two keepers may share one map, as two builds of one engine share a store.
pub(super) struct Keeper {
    salt:             String,
    pub(super) saved: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
}

impl Keeper {
    pub(super) fn new(salt: &str) -> Self {
        Keeper {
            salt:  salt.to_string(),
            saved: Arc::default(),
        }
    }

    fn rebuilt(&self, salt: &str) -> Self {
        Keeper {
            salt:  salt.to_string(),
            saved: Arc::clone(&self.saved),
        }
    }
}

impl IndexKeeper for Keeper {
    fn digest(&self, parts: &[&[u8]]) -> String {
        let mut out = format!("{}:{}", self.salt.len(), self.salt);
        for p in parts {
            out.push_str(&format!("|{}:{}", p.len(), String::from_utf8_lossy(p)));
        }
        out
    }

    fn replay(&self, key: &str) -> Option<Vec<u8>> {
        self.saved.lock().unwrap().get(key).cloned()
    }

    fn keep(&self, key: &str, record: &[u8]) {
        self.saved
            .lock()
            .unwrap()
            .insert(key.to_string(), record.to_vec());
    }
}

pub(super) fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A work tree whose registry holds three files, two of `k0` and one of `k1`, all staged.
pub(super) fn tree() -> (tempfile::TempDir, PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d.path().join("repo");
    std::fs::create_dir_all(top.join("mock/registry/sub")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    put(&top, "a.toml", "[[k0]]\nid = \"a\"\ntitle = \"A\"\n");
    put(&top, "sub/b.toml", "[[k0]]\nid = \"b\"\ntitle = \"B\"\n");
    put(&top, "c.toml", "[[k1]]\nid = \"c\"\ntitle = \"C\"\n");
    git(&top, &["add", "-A"]);
    (d, top)
}

pub(super) fn put(top: &Path, rel: &str, text: &str) {
    let path = top.join("mock/registry").join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn kinds(text: &str) -> Kinds {
    Kinds::from_layers(&[Layer {
        label: "config",
        text,
    }])
    .0
}

/// What a load gave: the ids of its rows, the kinds of its refusals, and what it did.
pub(super) fn load(
    top: &Path,
    kinds: &Kinds,
    keeper: Option<&dyn IndexKeeper>,
) -> (Vec<String>, Vec<String>, Reads) {
    load_from(&RegistryStores::directory(&top.join("mock")), kinds, keeper)
}

pub(super) fn load_from(
    stores: &RegistryStores,
    kinds: &Kinds,
    keeper: Option<&dyn IndexKeeper>,
) -> (Vec<String>, Vec<String>, Reads) {
    let (reg, reads) = load_registry_kept(stores, kinds, None, keeper).unwrap();
    let ids = TextView::of(&reg).ids().map(String::from).collect();
    let refusals = reg
        .refusals()
        .iter()
        .map(|r| r.kind().to_string())
        .collect();
    (ids, refusals, reads)
}

/// The counts of a load: listed, read, carried, taken from the index, passed over.
pub(super) fn counts(r: &Reads) -> (usize, usize, usize, usize, usize) {
    (r.listed(), r.read(), r.carried(), r.kept(), r.passed())
}

#[test]
fn with_no_keeper_a_load_carries_every_source_each_time() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let (first, _, one) = load(&top, &k, None);
    let (second, _, two) = load(&top, &k, None);
    assert_eq!(counts(&one), (3, 3, 3, 0, 0), "{one}");
    assert_eq!(counts(&two), (3, 3, 3, 0, 0), "{two}");
    assert_eq!(first, second);
    assert_eq!(first, ["k0::a", "k0::b", "k1::c"]);
}

#[test]
fn a_second_load_over_unchanged_sources_carries_none() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    let (first, _, cold) = load(&top, &k, Some(&keeper));
    assert_eq!(counts(&cold), (3, 3, 3, 0, 0), "{cold}");
    let (second, _, warm) = load(&top, &k, Some(&keeper));
    assert_eq!(
        counts(&warm),
        (3, 3, 0, 3, 0),
        "a directory is read on every load, and carried on none that finds its entry: {warm}"
    );
    assert_eq!(first, second);
    assert_eq!(keeper.saved.lock().unwrap().len(), 3, "one record a source");
}

#[test]
fn a_changed_source_is_the_one_carried_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    put(&top, "sub/b.toml", "[[k0]]\nid = \"b2\"\ntitle = \"B\"\n");
    let (ids, _, reads) = load(&top, &k, Some(&keeper));
    assert_eq!((reads.carried(), reads.kept()), (1, 2), "{reads}");
    assert!(
        ids.contains(&"k0::b2".to_string()) && !ids.contains(&"k0::b".to_string()),
        "{ids:?}"
    );
    let (_, _, again) = load(&top, &k, Some(&keeper));
    assert_eq!((again.carried(), again.kept()), (0, 3), "{again}");
}

/// A file rewritten with other bytes of the same length and the same time is carried again: what
/// an entry is found under is the bytes the load read.
#[test]
fn an_entry_is_found_only_under_the_bytes_read() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let file = top.join("mock/registry/a.toml");
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    let rewritten = text.replace("\"A\"", "\"Z\"");
    assert_eq!(text.len(), rewritten.len());
    std::fs::write(&file, rewritten).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(before)
        .unwrap();
    let (_, _, reads) = load(&top, &k, Some(&keeper));
    assert_eq!((reads.carried(), reads.kept()), (1, 2), "{reads}");
}

#[test]
fn a_source_at_another_path_is_carried_again() {
    let (d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let moved = d.path().join("moved");
    std::fs::rename(&top, &moved).unwrap();
    let (_, _, reads) = load(&moved, &k, Some(&keeper));
    assert_eq!(
        reads.carried(),
        3,
        "a row's place points at its path, so the path keys its entry"
    );
}

#[test]
fn another_build_of_the_code_carries_every_source_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let (_, _, reads) = load(&top, &k, Some(&keeper.rebuilt("two")));
    assert_eq!(reads.carried(), 3);
}

#[test]
fn the_kind_of_key_the_form_and_the_path_are_part_of_what_an_entry_is_kept_under() {
    let keeper = Keeper::new("one");
    let id = mockspace_store::Oid::parse(&"a".repeat(40)).unwrap();
    let by_tree = super::entry::tree_key(&keeper, "table", "x.toml", &id);
    let by_bytes = super::entry::bytes_key(&keeper, "table", "x.toml", id.as_str().as_bytes());
    assert_ne!(by_tree, by_bytes, "the two kinds of key are told apart");
    assert_ne!(
        by_tree,
        super::entry::tree_key(&keeper, "header", "x.toml", &id)
    );
    assert_ne!(
        by_tree,
        super::entry::tree_key(&keeper, "table", "y.toml", &id)
    );
    assert_ne!(
        by_bytes,
        super::entry::bytes_key(&keeper, "table", "x.toml", b"other")
    );
}

#[test]
fn a_changed_schema_carries_none_and_types_the_kept_rows_again() {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    let (_, before, _) = load(&top, &kinds(KINDS), Some(&keeper));
    assert!(before.is_empty(), "{before:?}");
    let stricter = KINDS.replace("type = \"string\"\n", "type = \"integer\"\n");
    let (ids, after, reads) = load(&top, &kinds(&stricter), Some(&keeper));
    assert_eq!(
        reads.carried(),
        0,
        "a schema cannot change what a carrier reads"
    );
    assert_eq!(
        after.iter().filter(|k| *k == "wrong-type").count(),
        3,
        "{after:?}"
    );
    assert!(
        ids.is_empty(),
        "a row refused for a field gives no row: {ids:?}"
    );
}

#[test]
fn a_kind_declared_in_the_configuration_carries_none_and_takes_its_rows() {
    let (_d, top) = tree();
    put(&top, "d.toml", "[[k2]]\nid = \"d\"\ntitle = \"D\"\n");
    git(&top, &["add", "-A"]);
    let keeper = Keeper::new("one");
    let (ids, refused, _) = load(&top, &kinds(KINDS), Some(&keeper));
    assert!(!ids.contains(&"k2::d".to_string()));
    assert!(
        refused.contains(&"undeclared-kind".to_string()),
        "{refused:?}"
    );
    let wider = format!(
        "{KINDS}\n[[registry.namespace]]\nkey = \"k2\"\ntitle = \"Two\"\n\n[[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\n"
    );
    let (ids, refused, reads) = load(&top, &kinds(&wider), Some(&keeper));
    assert_eq!(reads.carried(), 0);
    assert!(ids.contains(&"k2::d".to_string()), "{ids:?}");
    assert!(refused.is_empty(), "{refused:?}");
}

#[test]
fn a_query_naming_one_kind_carries_the_rows_of_that_kind_only() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let stores = RegistryStores::directory(&top.join("mock"));
    let wanted: BTreeSet<String> = ["k1".to_string()].into();
    let (reg, reads) = load_registry_kept(&stores, &k, Some(&wanted), None).unwrap();
    assert_eq!(counts(&reads), (3, 3, 1, 0, 2), "{reads}");
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), ["k1::c"]);
}

#[test]
fn a_query_naming_one_kind_on_a_warm_index_carries_none_and_passes_over_the_others() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let stores = RegistryStores::directory(&top.join("mock"));
    let wanted: BTreeSet<String> = ["k1".to_string()].into();
    let (reg, reads) = load_registry_kept(&stores, &k, Some(&wanted), Some(&keeper)).unwrap();
    assert_eq!(counts(&reads), (3, 3, 0, 1, 2), "{reads}");
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), ["k1::c"]);
}

#[test]
fn a_source_whose_read_was_refused_is_carried_on_every_load() {
    let (_d, top) = tree();
    put(&top, "bad.toml", "[[k0]\nid = ");
    git(&top, &["add", "-A"]);
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    for kept in [0, 3] {
        let (_, refused, reads) = load(&top, &k, Some(&keeper));
        assert!(
            refused.contains(&"unreadable-source".to_string()),
            "{refused:?}"
        );
        assert_eq!((reads.carried(), reads.kept()), (4 - kept, kept), "{reads}");
    }
}

#[test]
fn a_record_that_does_not_decode_is_carried_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    for v in keeper.saved.lock().unwrap().values_mut() {
        *v = vec![0xFF, 0xFF, 0xFF];
    }
    let (ids, _, reads) = load(&top, &k, Some(&keeper));
    assert_eq!((reads.carried(), reads.kept()), (3, 0), "{reads}");
    assert_eq!(ids.len(), 3);
    let (_, _, healed) = load(&top, &k, Some(&keeper));
    assert_eq!((healed.carried(), healed.kept()), (0, 3), "{healed}");
}
