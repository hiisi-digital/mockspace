//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each kind of file a load meets, named: what it reads of it and what it keeps. A file git does
//! not vouch for is read on every load and kept nowhere; a file off the disk is absent; rows are
//! kept only under the id of the bytes read; one reading of the headers serves a load through the
//! index and a load from nothing; a partial load reads each source at most once a call.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mockspace_store::{
    Applied,
    DirStore,
    Edit,
    Freshness,
    MergeHook,
    Oid,
    Reader,
    Store,
    StoreError,
};

use super::load_registry_kept;
use super::tests::{KINDS, Keeper, git, kinds, load, load_from, put, tree};
use crate::{RegistryEnv as _, RegistryStores, RegistryWriter, TextView};

/// A load through `keeper` twice: the ids of the second, and how many sources it read.
fn twice(top: &Path, keeper: &Keeper) -> (Vec<String>, usize) {
    let k = kinds(KINDS);
    load(top, &k, Some(keeper));
    let (ids, _, reads) = load(top, &k, Some(keeper));
    (ids, reads.read())
}

/// The ids a load with no keeper gives, which is the load from nothing.
fn from_nothing(top: &Path) -> Vec<String> {
    load(top, &kinds(KINDS), None).0
}

#[test]
fn an_untracked_row_file_is_read_and_kept_nowhere() {
    let (_d, top) = tree();
    put(
        &top,
        "loose.toml",
        "[[k0]]\nid = \"loose\"\ntitle = \"L\"\n",
    );
    let (ids, read) = twice(&top, &Keeper::new("one"));
    assert!(ids.contains(&"k0::loose".to_string()), "{ids:?}");
    assert_eq!(read, 1, "read again on the second load");
}

#[test]
fn a_row_file_changed_since_staging_is_read_and_kept_nowhere() {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    load(&top, &kinds(KINDS), Some(&keeper));
    put(&top, "a.toml", "[[k0]]\nid = \"a2\"\ntitle = \"A\"\n");
    let (ids, read) = twice(&top, &keeper);
    assert!(ids.contains(&"k0::a2".to_string()), "{ids:?}");
    assert_eq!(read, 1);
}

fn flagged_and_edited(flag: &str) {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    load(&top, &kinds(KINDS), Some(&keeper));
    git(&top, &["update-index", flag, "mock/registry/a.toml"]);
    put(&top, "a.toml", "[[k0]]\nid = \"a2\"\ntitle = \"A\"\n");
    let (ids, read) = twice(&top, &keeper);
    assert_eq!(ids, from_nothing(&top));
    assert!(
        ids.contains(&"k0::a2".to_string()) && !ids.contains(&"k0::a".to_string()),
        "{ids:?}"
    );
    assert_eq!(read, 1, "a flagged file is vouched for by nothing");
}

#[test]
fn a_skip_worktree_row_file_edited_on_disk_is_read_as_it_stands() {
    flagged_and_edited("--skip-worktree");
}

#[test]
fn an_assume_unchanged_row_file_edited_on_disk_is_read_as_it_stands() {
    flagged_and_edited("--assume-unchanged");
}

#[test]
fn a_skip_worktree_row_file_off_disk_is_absent_as_from_nothing() {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    load(&top, &kinds(KINDS), Some(&keeper));
    git(&top, &[
        "update-index",
        "--skip-worktree",
        "mock/registry/a.toml",
    ]);
    std::fs::remove_file(top.join("mock/registry/a.toml")).unwrap();
    let (ids, _, reads) = load(&top, &kinds(KINDS), Some(&keeper));
    assert_eq!(ids, from_nothing(&top));
    assert!(!ids.contains(&"k0::a".to_string()), "{ids:?}");
    assert_eq!(reads.listed(), 2);
}

#[test]
fn a_deleted_row_file_is_absent() {
    let (_d, top) = tree();
    let keeper = Keeper::new("one");
    load(&top, &kinds(KINDS), Some(&keeper));
    std::fs::remove_file(top.join("mock/registry/a.toml")).unwrap();
    let (ids, _, reads) = load(&top, &kinds(KINDS), Some(&keeper));
    assert!(!ids.contains(&"k0::a".to_string()), "{ids:?}");
    assert_eq!((reads.listed(), reads.read()), (2, 0));
}

#[cfg(unix)]
#[test]
fn a_row_file_reached_through_a_link_is_read_and_kept_nowhere() {
    let (_d, top) = tree();
    std::fs::create_dir_all(top.join("outside")).unwrap();
    std::fs::write(
        top.join("outside/y.toml"),
        "[[k1]]\nid = \"y\"\ntitle = \"Y\"\n",
    )
    .unwrap();
    std::os::unix::fs::symlink("../../outside", top.join("mock/registry/l")).unwrap();
    git(&top, &["add", "-A"]);
    let (ids, read) = twice(&top, &Keeper::new("one"));
    assert!(ids.contains(&"k1::y".to_string()), "{ids:?}");
    assert_eq!(read, 1);
}

#[test]
fn a_row_file_inside_a_submodule_is_read_and_kept_nowhere() {
    let (_d, top) = tree();
    let inner = top.join("mock/registry/inner");
    std::fs::create_dir_all(&inner).unwrap();
    git(&inner, &["init", "-q", "-b", "dev"]);
    std::fs::write(inner.join("z.toml"), "[[k1]]\nid = \"z\"\ntitle = \"Z\"\n").unwrap();
    git(&inner, &["add", "z.toml"]);
    git(&inner, &["commit", "-q", "-m", "z"]);
    git(&top, &["add", "mock/registry/inner"]);
    let (ids, read) = twice(&top, &Keeper::new("one"));
    assert!(ids.contains(&"k1::z".to_string()), "{ids:?}");
    assert_eq!(read, 1);
}

#[test]
fn a_row_file_in_conflict_is_read_as_it_stands_and_kept_nowhere() {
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
    let keeper = Keeper::new("one");
    for read in [3, 1] {
        let (_, refused, reads) = load(&top, &kinds(KINDS), Some(&keeper));
        assert!(
            refused.contains(&"unreadable-source".to_string()),
            "{refused:?}"
        );
        assert_eq!(reads.read(), read, "{reads}");
    }
}

#[test]
fn an_ignored_row_file_is_read_and_a_dot_directory_holds_no_source() {
    let (_d, top) = tree();
    std::fs::write(top.join(".gitignore"), "mock/registry/ign.toml\n").unwrap();
    put(&top, "ign.toml", "[[k1]]\nid = \"ign\"\ntitle = \"I\"\n");
    put(&top, ".parked/p.toml", "[[k0]\nnot = ");
    put(&top, ".git-copy/q.toml", "[[k0]\nnot = ");
    let (ids, refused, reads) = load(&top, &kinds(KINDS), Some(&Keeper::new("one")));
    assert!(ids.contains(&"k1::ign".to_string()), "{ids:?}");
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(reads.listed(), 4);
}

/// A directory store whose reads are counted by path, and whose first read of one path first
/// does what a writer between the listing and the read would do.
struct Watched {
    inner:  DirStore,
    root:   PathBuf,
    reads:  Arc<Mutex<BTreeMap<String, usize>>>,
    before: Mutex<Option<(String, Option<String>)>>,
}

impl Watched {
    fn new(root: PathBuf) -> (Self, Arc<Mutex<BTreeMap<String, usize>>>) {
        let reads = Arc::new(Mutex::default());
        let store = Watched {
            inner: DirStore::new(root.clone()),
            root,
            reads: Arc::clone(&reads),
            before: Mutex::new(None),
        };
        (store, reads)
    }

    /// Before the first read of `path`, write `text` over it, or remove it where `text` is none.
    fn writing_before(self, path: &str, text: Option<&str>) -> Self {
        *self.before.lock().unwrap() = Some((path.to_string(), text.map(str::to_string)));
        self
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
        let mut before = self.before.lock().unwrap();
        if before.as_ref().is_some_and(|(p, _)| p == path) {
            let (_, text) = before.take().unwrap();
            match text {
                Some(t) => std::fs::write(self.root.join(path), t).unwrap(),
                None => std::fs::remove_file(self.root.join(path)).unwrap(),
            }
        }
        self.inner.read(path)
    }

    fn list(&self, prefix: &str) -> Result<Vec<String>, StoreError> {
        self.inner.list(prefix)
    }

    fn vouched(&self, prefix: &str) -> Result<Option<BTreeMap<String, Oid>>, StoreError> {
        self.inner.vouched(prefix)
    }

    fn confirm(&self, claims: &[(&Oid, &[u8])]) -> Result<Vec<bool>, StoreError> {
        self.inner.confirm(claims)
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

const X: &str = "[[k0]]\nid = \"x\"\ntitle = \"X\"\n";

#[test]
fn a_write_between_the_listing_and_the_read_keeps_nothing_under_the_listed_id() {
    let (_d, top) = tree();
    put(&top, "m/x.toml", X);
    git(&top, &["add", "-A"]);
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    let (store, _) = Watched::new(top.join("mock/registry/m"));
    let written = "[[k0]]\nid = \"written\"\ntitle = \"W\"\n";
    let stores = mounted(&top, store.writing_before("x.toml", Some(written)));
    let (ids, ..) = load_from(&stores, &k, Some(&keeper));
    assert!(ids.contains(&"k0::written".to_string()), "{ids:?}");
    // the file holds its listed bytes again, staged as they were
    put(&top, "m/x.toml", X);
    git(&top, &["add", "-A"]);
    let (store, _) = Watched::new(top.join("mock/registry/m"));
    let (ids, _, reads) = load_from(&mounted(&top, store), &k, Some(&keeper));
    assert!(
        ids.contains(&"k0::x".to_string()) && !ids.contains(&"k0::written".to_string()),
        "rows read after the listing were kept under the listed id: {ids:?}"
    );
    assert_eq!(reads.read(), 1, "{reads}");
}

#[test]
fn a_source_gone_between_the_listing_and_the_read_has_no_entry() {
    let (_d, top) = tree();
    put(&top, "m/x.toml", X);
    git(&top, &["add", "-A"]);
    let k = kinds(KINDS);
    let keeper = Keeper::new("one");
    let (store, _) = Watched::new(top.join("mock/registry/m"));
    let stores = mounted(&top, store.writing_before("x.toml", None));
    let (ids, ..) = load_from(&stores, &k, Some(&keeper));
    assert!(!ids.contains(&"k0::x".to_string()), "{ids:?}");
    assert!(
        !keeper
            .saved
            .lock()
            .unwrap()
            .keys()
            .any(|key| key.contains("m/x.toml")),
        "a source that could not be read has an entry"
    );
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
fn a_partial_load_takes_every_spelling_of_a_wanted_header_through_the_index_and_from_nothing() {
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
    let keeper = Keeper::new("one");
    let (full, _) = load_registry_kept(&stores, &k, None, None).unwrap();
    let want: Vec<String> = TextView::of(&full)
        .ids()
        .filter(|id| id.starts_with("k_zero::"))
        .map(String::from)
        .collect();
    assert_eq!(want.len(), spellings.len() + 1, "{want:?}");
    load_registry_kept(&stores, &k, None, Some(&keeper)).unwrap();
    let wanted: BTreeSet<String> = ["k_zero".to_string()].into();
    let partial = |kept: Option<&Keeper>| {
        let kept = kept.map(|k| k as &dyn mockspace_verdicts::VerdictCache);
        let (reg, _) = load_registry_kept(&stores, &k, Some(&wanted), kept).unwrap();
        TextView::of(&reg)
            .ids()
            .filter(|id| id.starts_with("k_zero::"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(partial(Some(&keeper)), want, "through the index");
    assert_eq!(partial(None), want, "from nothing");
    assert_eq!(
        partial(Some(&Keeper::new("fresh"))),
        want,
        "through a fresh keeper"
    );
}

#[test]
fn a_mounted_ref_is_read_once_and_then_from_the_index() {
    let w = crate::test_world::World::new();
    let cfg = w.env_of("a", true);
    let s = crate::test_world::stores(&cfg);
    RegistryWriter::new(&cfg, &s)
        .write(
            &crate::test_world::put("ticket/new.toml", &crate::test_world::row("fresh", "F")),
            "m",
        )
        .unwrap();
    let k = crate::Kinds::from_layers(&cfg.declarations()).0;
    let keeper = Keeper::new("one");
    let (ids, _, cold) = load_from(&crate::test_world::stores(&cfg), &k, Some(&keeper));
    assert!(ids.contains(&"ticket::fresh".to_string()), "{ids:?}");
    assert_eq!(cold.read(), 1, "{cold}");
    let (again, _, warm) = load_from(&crate::test_world::stores(&cfg), &k, Some(&keeper));
    assert_eq!(again, ids);
    assert_eq!((warm.read(), warm.kept()), (0, 1), "{warm}");
}
