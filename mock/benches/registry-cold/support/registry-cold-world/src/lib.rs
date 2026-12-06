//! The world the arms of `registry-cold` read: a project with a generated registry on disk, its row
//! files staged in a work tree, made once per point and process in the untimed setup, and the two
//! checks of it, from nothing and through a warm index.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// The engine's verdict store, its own source compiled here, so the warm arm opens and reads the
/// store a run of the engine does. The bench tree is rerun when the files of a crate a bench
/// manifest takes by path move, and the engine's file named below is in none of them: a change to the engine's store alone
/// does not rerun the bench tree, and `cargo mock test --benches` asks for it.
#[path = "../../../../../../src/lint/verdicts.rs"]
pub mod verdicts;

use mockspace_registry::{
    Env,
    Kinds,
    RegistryEnv,
    TextView,
    check,
    load_registry_for,
    load_registry_kept,
};
use mockspace_verdicts::VerdictCache;
use verdicts::DiskVerdicts;

/// A generated project: its repository, its mock directory, where its verdict store is kept, the
/// config's text, and how many rows the registry holds.
pub struct World {
    pub repo:     PathBuf,
    pub mock_dir: PathBuf,
    pub store:    PathBuf,
    pub config:   String,
    pub rows:     usize,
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
    for (k, rows) in by_kind.iter().enumerate() {
        let dir = mock_dir.join("registry").join(format!("k{k}"));
        std::fs::create_dir_all(&dir).expect("the world's directory");
        for (f, chunk) in rows.chunks(ROWS_A_FILE).enumerate() {
            std::fs::write(dir.join(format!("f{f}.toml")), chunk.concat())
                .expect("a file of the world");
        }
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    World {
        repo,
        mock_dir,
        store: root.join("verdicts"),
        config,
        rows: n,
    }
}

/// The check of the registry from nothing: every file read, gathered, closed and checked, with no
/// index kept. 1 where it gave every row and found nothing.
pub fn registry_check(w: &World) -> u64 {
    let env = Env::from_dir(&w.mock_dir).expect("the world's config reads");
    let reg = load_registry_for(&env).expect("the world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(&w.config));
    u64::from(view.len() == w.rows && checked.findings.is_empty())
}

/// The same check through the registry index the engine's verdict store keeps: the store opened,
/// the registry loaded through it, closed and checked. 1 where it gave every row, found nothing,
/// and read no source, which holds once a load has warmed the store.
pub fn registry_index_warm(w: &World) -> u64 {
    let store = DiskVerdicts::open_in(&w.store, &w.repo, "registry-cold");
    let env = Env::from_dir(&w.mock_dir).expect("the world's config reads");
    let kinds = Kinds::from_layers(&env.declarations()).0;
    let stores = env.registry_stores().expect("the world's stores");
    let kept = store.as_ref().map(|s| s as &dyn VerdictCache);
    let (reg, reads) =
        load_registry_kept(&stores, &kinds, None, kept).expect("the world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(&w.config));
    u64::from(view.len() == w.rows && checked.findings.is_empty() && reads.read() == 0)
}
