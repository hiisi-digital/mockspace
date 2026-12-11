//! The world the arms of `registry-cold` read: a project with a generated registry on disk, its row
//! files staged in a work tree, made once per point and process in the untimed setup, the same
//! registry kept on git refs, and the checks of both from nothing and through the registry index.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use mockspace_registry::{
    Env,
    IndexKeeper,
    Kinds,
    Reads,
    RegistryEnv,
    TextView,
    check,
    load_registry_for,
    load_registry_kept,
};
use verdicts::{DiskVerdicts, IndexStore};

/// The engine's store of the index, its own source compiled here, so the warm arms open and read
/// the store a run of the engine does. The files this module and the modules it names by `#[path]`
/// are, are build inputs of the bench tree: a change to any of them marks a run `-dirty` and
/// reruns the tree's tests.
#[path = "../../../../../../src/lint/verdicts.rs"]
pub mod verdicts;

pub mod ageing;
pub mod parts;

/// A generated project: its repository, its mock directory, where its index is kept, the
/// config's text, how many rows the registry holds, and how many files and bytes they are in.
pub struct World {
    pub repo:     PathBuf,
    pub mock_dir: PathBuf,
    pub store:    PathBuf,
    pub config:   String,
    pub rows:     usize,
    pub files:    usize,
    pub bytes:    usize,
}

const ROWS_A_FILE: usize = 50;

fn kinds_at(n: usize) -> usize {
    if n == 3000 { 15 } else { 3 }
}

/// The world of point `n`, made on first ask.
pub fn world(n: usize) -> &'static World {
    static WORLDS: OnceLock<Mutex<BTreeMap<usize, &'static World>>> = OnceLock::new();
    let mut worlds = WORLDS
        .get_or_init(Default::default)
        .lock()
        .expect("the worlds");
    worlds
        .entry(n)
        .or_insert_with(|| Box::leak(Box::new(make(n))))
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=w", "-c", "user.email=w@w", "-c", "commit.gpgsign=false"])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
}

fn make(n: usize) -> World {
    let kinds = kinds_at(n);
    let root = std::env::temp_dir().join(format!("registry-cold-world-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let mock_dir = repo.join("mock");
    let mut config = String::from("project_name = \"world\"\ncrate_prefix = \"world\"\n\n");
    for k in 0 .. kinds {
        config.push_str(&format!(
            "[[registry.namespace]]\nkey = \"k{k}\"\ntitle = \"Kind {k}\"\n\n\
             [[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\nrequired = true\n\n\
             [[registry.namespace.field]]\nname = \"n\"\ntype = \"integer\"\nmin = 0\nmax = 1000000\n\n\
             [[registry.namespace.field]]\nname = \"tags\"\ntype = \"string[]\"\n\n\
             [[registry.namespace.field]]\nname = \"when\"\ntype = \"date\"\n\n\
             [[registry.namespace.field]]\nname = \"link\"\ntype = \"k{k}\"\n\n"
        ));
    }
    std::fs::create_dir_all(&mock_dir).expect("the world's mock directory");
    std::fs::write(mock_dir.join("mockspace.toml"), &config).expect("the world's config");
    let mut by_kind: Vec<Vec<String>> = vec![Vec::new(); kinds];
    for i in 0 .. n {
        let k = i % kinds;
        by_kind[k].push(format!(
            "[[k{k}]]\nid = \"r{i}\"\ntitle = \"Row {i}, a title of some words\"\nn = {i}\ntags = [\"a\", \"b{}\"]\nwhen = \"2026-{:02}-{:02}\"\nlink = \"r{}\"\n\n",
            i % 7,
            1 + i % 12,
            1 + i % 28,
            (i / kinds) * kinds + k
        ));
    }
    let (mut files, mut bytes) = (0, 0);
    for (k, rows) in by_kind.iter().enumerate() {
        let dir = mock_dir.join("registry").join(format!("k{k}"));
        std::fs::create_dir_all(&dir).expect("the world's directory");
        for (f, chunk) in rows.chunks(ROWS_A_FILE).enumerate() {
            let text = chunk.concat();
            files += 1;
            bytes += text.len();
            std::fs::write(dir.join(format!("f{f}.toml")), text).expect("a file of the world");
        }
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    World {
        repo,
        mock_dir,
        store: DiskVerdicts::index_directory(&root.join("lints")),
        config,
        rows: n,
        files,
        bytes,
    }
}

/// The pack identity the lints' store of the world is opened under.
const PACK: &str = "lints";

/// Where a run of the lints keeps its own store, the one the registry index is kept beside: the
/// index's directory is named from it, as the engine names it.
fn lints_base(w: &World) -> PathBuf {
    let own = w
        .store
        .file_name()
        .expect("the index directory's name")
        .to_string_lossy();
    w.store
        .with_file_name(own.trim_end_matches("-registry-index"))
}

/// The directory of the lints' store with nothing in it, made in the untimed setup: the store
/// opened once so the executable is hashed for its identity out of any timed part, and its
/// directory then removed.
pub fn bare_lints(w: &World) -> PathBuf {
    let base = lints_base(w);
    drop(DiskVerdicts::open_in(&base, &w.repo, PACK));
    let _ = std::fs::remove_dir_all(&base);
    base
}

/// The open of the lints' store at `base`, as a run of the lints opens it.
pub fn open_lints(w: &World, base: &Path) -> Option<DiskVerdicts> {
    DiskVerdicts::open_in(base, &w.repo, PACK)
}

/// 1 where the lints' store opened sits in a directory apart from the index's, the one the index's
/// is named from, and left the index beside it as it was: a load through the index carries no
/// source.
pub fn lints_beside_index(w: &World, lints: &Option<DiskVerdicts>) -> u64 {
    let apart =
        lints_base(w) != w.store && DiskVerdicts::index_directory(&lints_base(w)) == w.store;
    u64::from(lints.is_some() && apart && registry_index_open(w, &open_store(w)) == 1)
}

/// The check of the registry from nothing: every file read, gathered, closed and checked. 1 where
/// it gave every row and found nothing.
pub fn registry_check(w: &World) -> u64 {
    let env = Env::from_dir(&w.mock_dir).expect("the world's config reads");
    let reg = load_registry_for(&env).expect("the world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(&w.config));
    u64::from(view.len() == w.rows && checked.findings.is_empty())
}

/// The registry index's store of the world, opened as a run of the engine opens it.
pub fn open_store(w: &World) -> Option<IndexStore> {
    IndexStore::open_in(&w.store, &w.repo)
}

/// The check through the registry index kept in `store`: the registry loaded through it, closed
/// and checked. Whether it gave every row and found nothing, and what the load did.
fn through(w: &World, store: Option<&IndexStore>) -> (bool, Reads) {
    through_env(&w.mock_dir, &w.config, w.rows, store)
}

fn through_env(
    mock_dir: &Path,
    config: &str,
    rows: usize,
    store: Option<&IndexStore>,
) -> (bool, Reads) {
    let env = Env::from_dir(mock_dir).expect("the world's config reads");
    let kinds = Kinds::from_layers(&env.declarations()).0;
    let stores = env.registry_stores().expect("the world's stores");
    let kept = store.map(|s| s as &dyn IndexKeeper);
    let (reg, reads) =
        load_registry_kept(&stores, &kinds, None, kept).expect("the world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(config));
    (view.len() == rows && checked.findings.is_empty(), reads)
}

/// The same check through the registry index the engine's store keeps: the store opened, the
/// registry loaded through it, closed and checked. 1 where it gave every row, found nothing, and
/// carried no source, which holds once a load has warmed the store.
pub fn registry_index_warm(w: &World) -> u64 {
    let store = open_store(w);
    let (ok, reads) = through(w, store.as_ref());
    u64::from(store.is_some() && ok && reads.carried() == 0)
}

/// The same check over a store already open, as a run of the engine holds it. 1 where it gave
/// every row, found nothing and carried no source.
pub fn registry_index_open(w: &World, store: &Option<IndexStore>) -> u64 {
    let (ok, reads) = through(w, store.as_ref());
    u64::from(store.is_some() && ok && reads.carried() == 0)
}

/// Makes the store of the world hold the index of its registry, and leaves it closed. The first
/// store opened in a process hashes the executable for its identity, which this takes out of any
/// timed part that follows.
pub fn warm(w: &World) {
    drop(open_store(w));
    registry_index_warm(w);
}

/// Empties the store of the world: its directory removed, so no entry of any kind is in it.
pub fn empty(w: &World) {
    drop(open_store(w));
    let _ = std::fs::remove_dir_all(&w.store);
}

/// The check through the registry index from an empty store: the store opened, every source
/// read and carried, the registry closed and checked, and what a first run writes kept. 1 where
/// it gave every row, found nothing, and carried every source, taking none from the index.
pub fn registry_index_cold(w: &World) -> u64 {
    cold_over(w, &open_store(w))
}

/// The same over a store already open and empty.
pub fn cold_over(w: &World, store: &Option<IndexStore>) -> u64 {
    let (ok, reads) = through(w, store.as_ref());
    u64::from(
        store.is_some()
            && ok
            && reads.listed() == w.files
            && reads.carried() == reads.listed()
            && reads.kept() == 0,
    )
}

/// The same registry kept on git refs: a remote holding each kind's directory as a branch, and a
/// project that mounts each, its config declaring the stores. Made once per point and process in
/// the untimed setup, from the files of the directory's world.
pub struct RefWorld {
    pub repo:     PathBuf,
    pub mock_dir: PathBuf,
    pub store:    PathBuf,
    pub config:   String,
    pub rows:     usize,
    pub files:    usize,
}

/// The ref world of point `n`, made on first ask.
pub fn ref_world(n: usize) -> &'static RefWorld {
    static WORLDS: OnceLock<Mutex<BTreeMap<usize, &'static RefWorld>>> = OnceLock::new();
    let mut worlds = WORLDS
        .get_or_init(Default::default)
        .lock()
        .expect("the ref worlds");
    worlds
        .entry(n)
        .or_insert_with(|| Box::leak(Box::new(make_ref(world(n), n))))
}

fn make_ref(w: &World, n: usize) -> RefWorld {
    let kinds = kinds_at(n);
    let root = std::env::temp_dir().join(format!("registry-cold-ref-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let remote = root.join("remote.git");
    std::fs::create_dir_all(&remote).expect("the remote's directory");
    git(&remote, &["init", "-q", "--bare"]);
    let repo = root.join("repo");
    let mock_dir = repo.join("mock");
    std::fs::create_dir_all(&mock_dir).expect("the ref world's mock directory");
    git(&repo, &["init", "-q"]);
    git(&repo, &[
        "remote",
        "add",
        "origin",
        &remote.to_string_lossy(),
    ]);
    let mut config = w.config.clone();
    for k in 0 .. kinds {
        config.push_str(&format!("[[registry.store]]\ndir = \"k{k}\"\n\n"));
    }
    std::fs::write(mock_dir.join("mockspace.toml"), &config).expect("the ref world's config");
    for k in 0 .. kinds {
        let scratch = root.join(format!("scratch-{k}"));
        std::fs::create_dir_all(&scratch).expect("a directory of the ref world");
        git(&scratch, &["init", "-q"]);
        let from = w.mock_dir.join("registry").join(format!("k{k}"));
        for entry in std::fs::read_dir(from)
            .expect("the world's directory")
            .flatten()
        {
            std::fs::copy(entry.path(), scratch.join(entry.file_name())).expect("a file copied");
        }
        git(&scratch, &["add", "-A"]);
        git(&scratch, &["commit", "-q", "-m", "kind"]);
        git(&scratch, &[
            "push",
            "-q",
            &remote.to_string_lossy(),
            &format!("HEAD:refs/heads/mock/registry/k{k}"),
        ]);
    }
    RefWorld {
        repo,
        mock_dir,
        store: root.join("index"),
        config,
        rows: w.rows,
        files: w.files,
    }
}

/// The check of the registry from nothing over the refs: each ref fetched, every file read from its
/// tip, gathered, closed and checked. 1 where it gave every row and found nothing.
pub fn ref_check(w: &RefWorld) -> u64 {
    let env = Env::from_dir(&w.mock_dir).expect("the ref world's config reads");
    let reg = load_registry_for(&env).expect("the ref world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(&w.config));
    u64::from(view.len() == w.rows && checked.findings.is_empty())
}

/// The registry index's store of the ref world.
pub fn open_ref_store(w: &RefWorld) -> Option<IndexStore> {
    IndexStore::open_in(&w.store, &w.repo)
}

/// The check over the refs through the index kept in `store`. Whether it gave every row and found
/// nothing, and what the load did.
fn ref_through(w: &RefWorld, store: Option<&IndexStore>) -> (bool, Reads) {
    through_env(&w.mock_dir, &w.config, w.rows, store)
}

/// The same check through the index, the store opened inside the timed run. 1 where it gave every
/// row, found nothing, and read and carried no source, which holds once a load has warmed the
/// store.
pub fn ref_index_warm(w: &RefWorld) -> u64 {
    let store = open_ref_store(w);
    let (ok, reads) = ref_through(w, store.as_ref());
    u64::from(store.is_some() && ok && reads.read() == 0 && reads.carried() == 0)
}

/// Makes the store of the ref world hold the index of its registry, and leaves it closed.
pub fn warm_ref(w: &RefWorld) {
    drop(open_ref_store(w));
    ref_index_warm(w);
}
