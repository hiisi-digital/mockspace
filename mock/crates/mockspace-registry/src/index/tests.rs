//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a load reads, counted: a second load over unchanged sources, each thing that stales an
//! entry, the two that do not, a query naming one kind, a refused read, an untracked file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use mockspace_verdicts::VerdictCache;

use super::{Reads, load_registry_kept};
use crate::{Kinds, Layer, RegistryStores, TextView};

const KINDS: &str = r#"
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
struct Keeper {
    salt:  String,
    saved: std::sync::Arc<Mutex<BTreeMap<String, String>>>,
}

impl Keeper {
    fn new(salt: &str) -> Self {
        Keeper {
            salt:  salt.to_string(),
            saved: Default::default(),
        }
    }

    fn rebuilt(&self, salt: &str) -> Self {
        Keeper {
            salt:  salt.to_string(),
            saved: std::sync::Arc::clone(&self.saved),
        }
    }
}

impl VerdictCache for Keeper {
    fn digest(&self, parts: &[&[u8]]) -> String {
        let mut out = format!("{}:{}", self.salt.len(), self.salt);
        for p in parts {
            out.push_str(&format!("|{}:{}", p.len(), String::from_utf8_lossy(p)));
        }
        out
    }

    fn replay(&self, key: &str) -> Option<String> {
        self.saved.lock().unwrap().get(key).cloned()
    }

    fn remember(&self, key: &str, encoded: &str) {
        self.saved
            .lock()
            .unwrap()
            .insert(key.to_string(), encoded.to_string());
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A work tree whose registry holds three files, two of `k0` and one of `k1`, all tracked.
fn tree() -> (tempfile::TempDir, PathBuf) {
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

fn put(top: &Path, rel: &str, text: &str) {
    let path = top.join("mock/registry").join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn kinds(text: &str) -> Kinds {
    Kinds::from_layers(&[Layer {
        label: "config",
        text,
    }])
    .0
}

fn load(
    top: &Path,
    kinds: &Kinds,
    keeper: Option<&dyn VerdictCache>,
) -> (Vec<String>, Vec<String>, Reads) {
    let stores = RegistryStores::directory(&top.join("mock"));
    let (reg, reads) = load_registry_kept(&stores, kinds, None, keeper).unwrap();
    let ids = TextView::of(&reg).ids().map(String::from).collect();
    let refusals = reg
        .refusals()
        .iter()
        .map(|r| r.kind().to_string())
        .collect();
    (ids, refusals, reads)
}

#[test]
fn a_second_load_over_unchanged_sources_reads_none() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    let (first, _, cold) = load(&top, &k, Some(&keeper));
    assert_eq!((cold.listed(), cold.read(), cold.kept()), (3, 3, 0));
    let (second, _, warm) = load(&top, &k, Some(&keeper));
    assert_eq!(
        (warm.listed(), warm.read(), warm.kept()),
        (3, 0, 3),
        "{warm}"
    );
    assert_eq!(first, second);
}

#[test]
fn with_no_keeper_a_load_reads_every_source_each_time() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let (_, _, one) = load(&top, &k, None);
    let (_, _, two) = load(&top, &k, None);
    assert_eq!((one.read(), two.read()), (3, 3));
}

#[test]
fn a_changed_source_is_the_one_read_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    put(&top, "sub/b.toml", "[[k0]]\nid = \"b2\"\ntitle = \"B\"\n");
    let (ids, _, reads) = load(&top, &k, Some(&keeper));
    assert_eq!((reads.read(), reads.kept()), (1, 2), "{reads}");
    assert!(
        ids.contains(&"k0::b2".to_string()) && !ids.contains(&"k0::b".to_string()),
        "{ids:?}"
    );
}

#[test]
fn a_source_at_another_path_is_read_again() {
    let (d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let moved = d.path().join("moved");
    std::fs::rename(&top, &moved).unwrap();
    let (_, _, reads) = load(&moved, &k, Some(&keeper));
    assert_eq!(
        reads.read(),
        3,
        "a row's place points at its path, so the path keys its entry"
    );
}

#[test]
fn another_build_of_the_code_reads_every_source_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let (_, _, reads) = load(&top, &k, Some(&keeper.rebuilt("two")));
    assert_eq!(reads.read(), 3);
}

#[test]
fn the_form_is_part_of_what_an_entry_is_kept_under() {
    let keeper = Keeper::new("one");
    let id = mockspace_store::Oid::parse(&"a".repeat(40)).unwrap();
    let table = super::entry::key(&keeper, "rows", "table", "x.toml", &id);
    let other = super::entry::key(&keeper, "rows", "header", "x.toml", &id);
    let kinds = super::entry::key(&keeper, "kinds", "table", "x.toml", &id);
    assert_ne!(table, other);
    assert_ne!(table, kinds);
}

#[test]
fn a_changed_schema_reads_none_and_types_the_kept_rows_again() {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    let (_, before, _) = load(&top, &kinds(KINDS), Some(&keeper));
    assert!(before.is_empty(), "{before:?}");
    let stricter = KINDS.replace("type = \"string\"\n", "type = \"integer\"\n");
    let (ids, after, reads) = load(&top, &kinds(&stricter), Some(&keeper));
    assert_eq!(
        reads.read(),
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
fn a_kind_declared_in_the_configuration_reads_none_and_takes_its_rows() {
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
    assert_eq!(reads.read(), 0);
    assert!(ids.contains(&"k2::d".to_string()), "{ids:?}");
    assert!(refused.is_empty(), "{refused:?}");
}

#[test]
fn a_query_naming_one_kind_opens_only_the_sources_holding_it() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    let stores = RegistryStores::directory(&top.join("mock"));
    let wanted: BTreeSet<String> = ["k1".to_string()].into();
    let (reg, reads) = load_registry_kept(&stores, &k, Some(&wanted), Some(&keeper)).unwrap();
    assert_eq!(
        (reads.read(), reads.kept(), reads.passed()),
        (0, 1, 2),
        "{reads}"
    );
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), ["k1::c"]);
}

#[test]
fn a_source_whose_read_was_refused_is_read_on_every_load() {
    let (_d, top) = tree();
    put(&top, "bad.toml", "[[k0]\nid = ");
    git(&top, &["add", "-A"]);
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    let (_, refused, _) = load(&top, &k, Some(&keeper));
    assert!(
        refused.contains(&"unreadable-source".to_string()),
        "{refused:?}"
    );
    let (_, refused, reads) = load(&top, &k, Some(&keeper));
    assert_eq!((reads.read(), reads.kept()), (1, 3), "{reads}");
    assert!(
        refused.contains(&"unreadable-source".to_string()),
        "reported again: {refused:?}"
    );
}

#[test]
fn an_untracked_file_is_no_source() {
    let (_d, top) = tree();
    put(
        &top,
        "loose.toml",
        "[[k0]]\nid = \"loose\"\ntitle = \"L\"\n",
    );
    let (ids, _, reads) = load(&top, &kinds(KINDS), None);
    assert_eq!(reads.listed(), 3);
    assert!(!ids.contains(&"k0::loose".to_string()), "{ids:?}");
}

#[test]
fn a_kept_entry_that_does_not_decode_is_read_again() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    load(&top, &k, Some(&keeper));
    for v in keeper.saved.lock().unwrap().values_mut() {
        *v = "not an entry".to_string();
    }
    let (ids, _, reads) = load(&top, &k, Some(&keeper));
    assert_eq!(reads.read(), 3);
    assert_eq!(ids.len(), 3);
}
