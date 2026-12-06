//! The world the arms of `registry-cold` read: a project with a generated registry on disk, made
//! once per point and process in the untimed setup, and the two cold builds over its row files.
//!
//! The project is in no repository, so the registry's store tracks nothing and today's check reads
//! every file, as it does on every run; muisti's repository index walks the same files.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use mockspace_registry::{Env, TextView, check, load_registry_for};
use muisti::repo::{DocClass, RepoIndex, Root};

/// A generated project: its mock directory, the config's text, and how many rows and files the
/// registry holds.
pub struct World {
    pub mock_dir: PathBuf,
    pub config:   String,
    pub rows:     usize,
    pub files:    usize,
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

fn make(n: usize) -> World {
    let kinds = kinds_at(n);
    let root = std::env::temp_dir().join(format!("registry-cold-world-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mock_dir = root.join("mock");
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
    let mut files = 0;
    for (k, rows) in by_kind.iter().enumerate() {
        let dir = mock_dir.join("registry").join(format!("k{k}"));
        std::fs::create_dir_all(&dir).expect("the world's directory");
        for (f, chunk) in rows.chunks(ROWS_A_FILE).enumerate() {
            std::fs::write(dir.join(format!("f{f}.toml")), chunk.concat())
                .expect("a file of the world");
            files += 1;
        }
    }
    World {
        mock_dir,
        config,
        rows: n,
        files,
    }
}

/// Today's check of the registry, cold: every file read, gathered, closed and checked, with no
/// index kept. 1 where it gave every row and found nothing.
pub fn registry_check(w: &World) -> u64 {
    let env = Env::from_dir(&w.mock_dir).expect("the world's config reads");
    let reg = load_registry_for(&env).expect("the world's registry loads");
    let view = TextView::of(&reg);
    let checked = check(&env, &reg, &view, &[], Some(&w.config));
    u64::from(view.len() == w.rows && checked.findings.is_empty())
}

/// muisti's repository index, cold: a new index file, the registry's directory walked into it with
/// the word-only ranking. 1 where every file was added.
pub fn muisti_repo_index(w: &World) -> u64 {
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let dir = w.mock_dir.with_file_name("index");
    let db = dir.join(format!("{}.sqlite", RUN.fetch_add(1, Ordering::Relaxed)));
    let mut index = RepoIndex::open(&db).expect("the index opens");
    let root = Root::walked(w.mock_dir.join("registry"), "", DocClass::Canon);
    let refreshed = index.refresh(&[root], None).expect("the index refreshes");
    drop(index);
    let _ = std::fs::remove_dir_all(&dir);
    u64::from(refreshed.added == w.files)
}
