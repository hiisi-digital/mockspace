//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a load reads, counted: every source on every load, a changed source, a changed schema, a
//! query over one kind, a refused read. The helpers here serve the tests of each kind of file as
//! well.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Reads, load_registry_kept};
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

/// What a load gave: the ids of its rows, the kinds of its refusals, and what it read.
pub(super) fn load(top: &Path, kinds: &Kinds) -> (Vec<String>, Vec<String>, Reads) {
    load_from(&RegistryStores::directory(&top.join("mock")), kinds)
}

pub(super) fn load_from(
    stores: &RegistryStores,
    kinds: &Kinds,
) -> (Vec<String>, Vec<String>, Reads) {
    let (reg, reads) = load_registry_kept(stores, kinds, None).unwrap();
    let ids = TextView::of(&reg).ids().map(String::from).collect();
    let refusals = reg
        .refusals()
        .iter()
        .map(|r| r.kind().to_string())
        .collect();
    (ids, refusals, reads)
}

#[test]
fn a_load_reads_every_source_each_time_and_takes_none_from_an_index() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let (first, _, one) = load(&top, &k);
    let (second, _, two) = load(&top, &k);
    for reads in [one, two] {
        assert_eq!(
            (reads.listed(), reads.read(), reads.kept(), reads.passed()),
            (3, 3, 0, 0),
            "{reads}"
        );
    }
    assert_eq!(first, second);
    assert_eq!(first, ["k0::a", "k0::b", "k1::c"]);
}

#[test]
fn a_changed_source_is_read_as_it_stands() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    load(&top, &k);
    put(&top, "sub/b.toml", "[[k0]]\nid = \"b2\"\ntitle = \"B\"\n");
    let (ids, _, reads) = load(&top, &k);
    assert_eq!(reads.read(), 3, "{reads}");
    assert!(
        ids.contains(&"k0::b2".to_string()) && !ids.contains(&"k0::b".to_string()),
        "{ids:?}"
    );
}

#[test]
fn a_changed_schema_types_the_rows_again() {
    let (_d, top) = tree();
    let (_, before, _) = load(&top, &kinds(KINDS));
    assert!(before.is_empty(), "{before:?}");
    let stricter = KINDS.replace("type = \"string\"\n", "type = \"integer\"\n");
    let (ids, after, _) = load(&top, &kinds(&stricter));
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
fn a_kind_declared_in_the_configuration_takes_its_rows() {
    let (_d, top) = tree();
    put(&top, "d.toml", "[[k2]]\nid = \"d\"\ntitle = \"D\"\n");
    git(&top, &["add", "-A"]);
    let (ids, refused, _) = load(&top, &kinds(KINDS));
    assert!(!ids.contains(&"k2::d".to_string()));
    assert!(
        refused.contains(&"undeclared-kind".to_string()),
        "{refused:?}"
    );
    let wider = format!(
        "{KINDS}\n[[registry.namespace]]\nkey = \"k2\"\ntitle = \"Two\"\n\n[[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\n"
    );
    let (ids, refused, _) = load(&top, &kinds(&wider));
    assert!(ids.contains(&"k2::d".to_string()), "{ids:?}");
    assert!(refused.is_empty(), "{refused:?}");
}

#[test]
fn a_query_naming_one_kind_carries_the_rows_of_that_kind_only() {
    let (_d, top) = tree();
    let k = kinds(KINDS);
    let stores = RegistryStores::directory(&top.join("mock"));
    let wanted: BTreeSet<String> = ["k1".to_string()].into();
    let (reg, reads) = load_registry_kept(&stores, &k, Some(&wanted)).unwrap();
    assert_eq!(
        (reads.listed(), reads.read(), reads.kept(), reads.passed()),
        (3, 3, 0, 0),
        "{reads}"
    );
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), ["k1::c"]);
}

#[test]
fn a_source_whose_read_was_refused_is_reported_on_every_load() {
    let (_d, top) = tree();
    put(&top, "bad.toml", "[[k0]\nid = ");
    git(&top, &["add", "-A"]);
    let k = kinds(KINDS);
    for _ in 0 .. 2 {
        let (_, refused, reads) = load(&top, &k);
        assert!(
            refused.contains(&"unreadable-source".to_string()),
            "{refused:?}"
        );
        assert_eq!((reads.read(), reads.kept()), (4, 0), "{reads}");
    }
}
