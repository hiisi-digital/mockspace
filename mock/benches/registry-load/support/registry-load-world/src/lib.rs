//! The world the arms of `registry-load` read: a generated registry on disk, made once per point
//! and process in the untimed setup, and the two loaders over it.
//!
//! Points 100, 1000 and 10000 are registries of three kinds. Point 3000 is shaped like the
//! largest registry a consumer keeps, fifteen kinds over 3000 rows. Every kind has the same five
//! fields, rows go to the kinds in turn and fifty to a file, each file holding one kind. The
//! partial load reads the kind `k0` alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use mockspace_registry::typed::{Kinds, Layer, Origin, Registry, Table};
use mockspace_registry::{RegistryNamespace, RegistryStores, load_registry_from};

/// One generated registry.
pub struct World {
    pub mock_dir: PathBuf,
    pub config:   String,
    /// Every row, and the rows of `k0`.
    pub rows:     usize,
    pub rows_one: usize,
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
    let mock_dir =
        std::env::temp_dir().join(format!("registry-load-world-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&mock_dir);
    let mut config = String::new();
    for k in 0 .. kinds {
        config.push_str(&format!(
            "[[registry.namespace]]\nkey = \"k{k}\"\ntitle = \"Kind {k}\"\n\n\
             [[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\nrequired = true\n\n\
             [[registry.namespace.field]]\nname = \"n\"\ntype = \"integer\"\nmin = 0\nmax = 1000000\n\n\
             [[registry.namespace.field]]\nname = \"tags\"\ntype = \"string[]\"\n\n\
             [[registry.namespace.field]]\nname = \"when\"\ntype = \"date\"\n\n\
             [[registry.namespace.field]]\nname = \"link\"\ntype = \"k0\"\n\n"
        ));
    }
    let mut by_kind: Vec<Vec<String>> = vec![Vec::new(); kinds];
    for i in 0 .. n {
        by_kind[i % kinds].push(format!(
            "[[k{}]]\nid = \"r{i}\"\ntitle = \"Row {i}, a title of some words\"\nn = {i}\ntags = [\"a\", \"b{}\"]\nwhen = \"2026-{:02}-{:02}\"\nlink = \"r{}\"\n\n",
            i % kinds,
            i % 7,
            1 + i % 12,
            1 + i % 28,
            (i / kinds) * kinds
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
    World {
        mock_dir,
        config,
        rows: n,
        rows_one: by_kind[0].len(),
    }
}

#[derive(serde::Deserialize)]
struct Config {
    registry: Declared,
}

#[derive(serde::Deserialize)]
struct Declared {
    namespace: Vec<RegistryNamespace>,
}

/// Today's loader: the declarations read from the config, every file read and its rows loaded as
/// text. 1 where it loaded every row it should.
pub fn today(w: &World, one: bool) -> u64 {
    let declared: Config = toml_edit::de::from_str(&w.config).expect("the world's config");
    let stores = RegistryStores::directory(&w.mock_dir);
    let wanted: BTreeSet<String> = ["k0".to_string()].into();
    let reg = load_registry_from(
        &stores,
        &declared.registry.namespace,
        one.then_some(&wanted),
    )
    .expect("a load");
    u64::from(reg.rows.len() == if one { w.rows_one } else { w.rows })
}

/// The table carrier: the declarations folded into the kinds, every file read through the carrier
/// and gathered, and the registry closed. The partial load passes over a file whose text names no
/// header of the wanted kind before it reaches the carrier. 1 where every row it should passed.
pub fn table(w: &World, one: bool) -> u64 {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "config",
        text:  &w.config,
    }]);
    assert!(refused.is_empty(), "{refused:?}");
    let stores = RegistryStores::directory(&w.mock_dir);
    let mut reg = Registry::new(kinds);
    for rel in stores.files().expect("the world's files") {
        let Some(bytes) = stores.read(&rel).expect("a file") else { continue };
        if one && !bytes.windows(6).any(|h| h == b"[[k0]]") {
            continue;
        }
        reg.gather(&Origin::Own, &Table, &rel, &bytes);
    }
    let reg = reg.close();
    let rows = reg.rows().count();
    u64::from(reg.refusals().is_empty() && rows == if one { w.rows_one } else { w.rows })
}
