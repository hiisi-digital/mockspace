//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each kind of file a load meets, named: what it makes of it. A file off the disk is absent; a
//! file reached through a link, one of a submodule and an ignored one are sources like any other;
//! a file in conflict is refused by its carrier; a partial load reads each source at most once a
//! call, and takes every spelling of a wanted header.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mockspace_store::{Applied, DirStore, Edit, Freshness, MergeHook, Reader, Store, StoreError};

use super::load_registry_kept;
use super::tests::{KINDS, git, kinds, load, put, tree};
use crate::{RegistryStores, TextView};

#[test]
fn a_deleted_row_file_is_absent() {
    let (_d, top) = tree();
    std::fs::remove_file(top.join("mock/registry/a.toml")).unwrap();
    let (ids, _, reads) = load(&top, &kinds(KINDS));
    assert!(!ids.contains(&"k0::a".to_string()), "{ids:?}");
    assert_eq!((reads.listed(), reads.read()), (2, 2));
}

#[cfg(unix)]
#[test]
fn a_row_file_reached_through_a_link_is_read_on_every_load() {
    let (_d, top) = tree();
    std::fs::create_dir_all(top.join("outside")).unwrap();
    std::fs::write(
        top.join("outside/y.toml"),
        "[[k1]]\nid = \"y\"\ntitle = \"Y\"\n",
    )
    .unwrap();
    std::os::unix::fs::symlink("../../outside", top.join("mock/registry/l")).unwrap();
    git(&top, &["add", "-A"]);
    for _ in 0 .. 2 {
        let (ids, _, reads) = load(&top, &kinds(KINDS));
        assert!(ids.contains(&"k1::y".to_string()), "{ids:?}");
        assert_eq!((reads.listed(), reads.read()), (4, 4));
    }
}

#[test]
fn a_row_file_inside_a_submodule_is_read_on_every_load() {
    let (_d, top) = tree();
    let inner = top.join("mock/registry/inner");
    std::fs::create_dir_all(&inner).unwrap();
    git(&inner, &["init", "-q", "-b", "dev"]);
    std::fs::write(inner.join("z.toml"), "[[k1]]\nid = \"z\"\ntitle = \"Z\"\n").unwrap();
    git(&inner, &["add", "z.toml"]);
    git(&inner, &["commit", "-q", "-m", "z"]);
    git(&top, &["add", "mock/registry/inner"]);
    for _ in 0 .. 2 {
        let (ids, _, reads) = load(&top, &kinds(KINDS));
        assert!(ids.contains(&"k1::z".to_string()), "{ids:?}");
        assert_eq!((reads.listed(), reads.read()), (4, 4));
    }
}

#[test]
fn a_row_file_in_conflict_is_refused_as_unreadable_on_every_load() {
    let (_d, top) = tree();
    git(&top, &["commit", "-q", "-m", "base"]);
    git(&top, &["checkout", "-q", "-b", "side"]);
    put(&top, "a.toml", "[[k0]]\nid = \"a\"\ntitle = \"side\"\n");
    git(&top, &["commit", "-q", "-am", "side"]);
    git(&top, &["checkout", "-q", "dev"]);
    put(&top, "a.toml", "[[k0]]\nid = \"a\"\ntitle = \"dev\"\n");
    git(&top, &["commit", "-q", "-am", "dev"]);
    let merged = std::process::Command::new("git")
        .arg("-C")
        .arg(&top)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "merge", "side"])
        .output()
        .unwrap();
    assert!(!merged.status.success(), "the merge conflicts");
    for _ in 0 .. 2 {
        let (_, refused, reads) = load(&top, &kinds(KINDS));
        assert!(
            refused.contains(&"unreadable-source".to_string()),
            "{refused:?}"
        );
        assert_eq!(reads.read(), 3, "{reads}");
    }
}

#[test]
fn an_ignored_row_file_is_read_and_a_dot_directory_holds_no_source() {
    let (_d, top) = tree();
    std::fs::write(top.join(".gitignore"), "mock/registry/ign.toml\n").unwrap();
    put(&top, "ign.toml", "[[k1]]\nid = \"ign\"\ntitle = \"I\"\n");
    put(&top, ".parked/p.toml", "[[k0]\nnot = ");
    put(&top, ".git-copy/q.toml", "[[k0]\nnot = ");
    let (ids, refused, reads) = load(&top, &kinds(KINDS));
    assert!(ids.contains(&"k1::ign".to_string()), "{ids:?}");
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(reads.listed(), 4);
}

/// A directory store whose reads are counted by path.
struct Watched {
    inner: DirStore,
    reads: Arc<Mutex<BTreeMap<String, usize>>>,
}

impl Watched {
    fn new(root: PathBuf) -> (Self, Arc<Mutex<BTreeMap<String, usize>>>) {
        let reads = Arc::new(Mutex::default());
        let store = Watched {
            inner: DirStore::new(root),
            reads: Arc::clone(&reads),
        };
        (store, reads)
    }
}

impl Reader for Watched {
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        *self
            .reads
            .lock()
            .unwrap()
            .entry(path.to_string())
            .or_default() += 1;
        self.inner.read(path)
    }

    fn list(&self, prefix: &str) -> Result<Vec<String>, StoreError> {
        self.inner.list(prefix)
    }
}

impl Store for Watched {
    fn refresh(&self) -> Result<Freshness, StoreError> {
        self.inner.refresh()
    }

    fn apply(
        &self,
        edit: &Edit,
        message: &str,
        hook: &dyn MergeHook,
    ) -> Result<Applied, StoreError> {
        self.inner.apply(edit, message, hook)
    }
}

/// The registry of `top` with its directory `m` held by `store`.
fn mounted(top: &Path, store: Watched) -> RegistryStores {
    RegistryStores::directory(&top.join("mock"))
        .mount("m", Box::new(store))
        .unwrap()
}

#[test]
fn a_partial_load_reads_each_source_at_most_once_a_call() {
    let (_d, top) = tree();
    let k = kinds(&format!(
        "{KINDS}\n[[registry.namespace]]\nkey = \"k2\"\ntitle = \"Two\"\n\n[[registry.namespace.field]]\nname = \"follows\"\ntype = \"k1\"\n"
    ));
    put(&top, "m/two.toml", "[[k2]]\nid = \"t\"\nfollows = \"c\"\n");
    put(&top, "m/one.toml", "[[k1]]\nid = \"o\"\ntitle = \"O\"\n");
    put(&top, "m/zero.toml", "[[k0]]\nid = \"z\"\ntitle = \"Z\"\n");
    git(&top, &["add", "-A"]);
    let (store, reads) = Watched::new(top.join("mock/registry/m"));
    let stores = mounted(&top, store);
    let reg = crate::load_registry_for_expr_from(&stores, &k, "k2").unwrap();
    let ids: Vec<String> = TextView::of(&reg).ids().map(String::from).collect();
    assert!(ids.contains(&"k1::o".to_string()), "{ids:?}");
    let reads = reads.lock().unwrap().clone();
    assert!(
        reads.values().all(|n| *n == 1),
        "a source read twice in one call: {reads:?}"
    );
    assert_eq!(reads.len(), 3, "{reads:?}");
}

/// Kinds whose keys an underscore spells, so a header may spell them with a hyphen.
const SPELLED: &str = r#"
[[registry.namespace]]
key = "k_zero"
title = "Kind zero"

[[registry.namespace.field]]
name = "title"
type = "string"

[[registry.namespace]]
key = "k_one"
title = "Kind one"

[[registry.namespace.field]]
name = "title"
type = "string"
"#;

#[test]
fn a_partial_load_takes_every_spelling_of_a_wanted_header() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let top = d.path().join("repo");
    std::fs::create_dir_all(top.join("mock/registry")).unwrap();
    git(&top, &["init", "-q", "-b", "dev"]);
    let spellings =
        ["k_zero", "K_ZERO", "k-zero", " k_zero ", "\"k_zero\"", "'K-Zero'", "\tk_zero"];
    for (i, s) in spellings.iter().enumerate() {
        put(
            &top,
            &format!("z{i}.toml"),
            &format!("[[{s}]]\nid = \"z{i}\"\ntitle = \"Z\"\n"),
        );
    }
    // a first header after a byte order mark, which the carrier's parser skips
    put(
        &top,
        "marked.toml",
        "\u{feff}[[k_zero]]\nid = \"marked\"\ntitle = \"M\"\n",
    );
    put(&top, "one.toml", "[[k_one]]\nid = \"o\"\ntitle = \"O\"\n");
    git(&top, &["add", "-A"]);
    let k = kinds(SPELLED);
    let stores = RegistryStores::directory(&top.join("mock"));
    let ids_of = |wanted: Option<&BTreeSet<String>>| {
        let (reg, _) = load_registry_kept(&stores, &k, wanted).unwrap();
        TextView::of(&reg)
            .ids()
            .filter(|id| id.starts_with("k_zero::"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let want = ids_of(None);
    assert_eq!(want.len(), spellings.len() + 1, "{want:?}");
    let wanted: BTreeSet<String> = ["k_zero".to_string()].into();
    assert_eq!(ids_of(Some(&wanted)), want);
}
