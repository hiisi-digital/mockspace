//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a load of the engine is handed a keeper, and that where it is not it opens no store.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::Env;
use super::keeper::{
    KEEPER_RUN,
    KeeperRun,
    Mount,
    asked,
    handed,
    keeper_for_run,
    links_for_run,
    load_for_run,
    query_for_run,
};
use crate::entry::registry_index::index;
use crate::lint::verdicts::{DiskVerdicts, IndexStore, test_base};

const RUN_OF_THE_DIRECTORY: KeeperRun = KeeperRun {
    name:           "run",
    holds_ref_arms: false,
};

const RUN_OF_BOTH: KeeperRun = KeeperRun {
    name:           "run",
    holds_ref_arms: true,
};

#[test]
fn no_keeper_is_handed_where_no_run_is_named_and_none_is_opened() {
    for mount in [Mount::Directory, Mount::Ref] {
        let mut opened = false;
        let got = handed(None, mount, || {
            opened = true;
            Some(1)
        });
        assert_eq!((got, opened), (None, false), "{mount:?}");
    }
}

#[test]
fn a_named_run_hands_a_keeper_to_a_directory() {
    assert_eq!(
        handed(Some(RUN_OF_THE_DIRECTORY), Mount::Directory, || Some(1)),
        Some(1)
    );
    assert_eq!(
        handed(Some(RUN_OF_BOTH), Mount::Directory, || Some(1)),
        Some(1)
    );
}

#[test]
fn a_load_over_a_ref_is_handed_a_keeper_only_where_the_run_holds_the_ref_arms() {
    assert_eq!(
        handed(Some(RUN_OF_THE_DIRECTORY), Mount::Ref, || Some(1)),
        None
    );
    assert_eq!(handed(Some(RUN_OF_BOTH), Mount::Ref, || Some(1)), Some(1));
}

#[test]
fn the_keeper_a_load_is_handed_follows_the_constant() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    test_base::with(dir.path().join("store"), || {
        assert_eq!(
            keeper_for_run(&repo, Mount::Directory).is_some(),
            KEEPER_RUN.is_some(),
            "the constant names a run exactly where a keeper is handed"
        );
    });
}

/// A project of one row, whose engine-side environment the query and the links are run over.
fn project(dir: &Path) -> (PathBuf, Env) {
    let repo = dir.join("repo");
    let mock = repo.join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    write(&mock, "a.toml", "T");
    (repo, Env::from_dir(&mock).unwrap())
}

#[test]
fn a_query_takes_its_keeper_from_the_one_function() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let (repo, env) = project(dir.path());
    test_base::with(dir.path().join("store"), || {
        let before = asked::count();
        query_for_run(&env, &repo, "ticket");
        assert_eq!(asked::count(), before + 1);
    });
}

#[test]
fn links_take_their_keeper_from_the_one_function() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let (repo, env) = project(dir.path());
    test_base::with(dir.path().join("store"), || {
        let before = asked::count();
        links_for_run(&env, &repo, "ticket::a.toml");
        assert_eq!(asked::count(), before + 1);
    });
}

#[test]
fn a_load_takes_its_keeper_from_the_one_function() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let (repo, env) = project(dir.path());
    test_base::with(dir.path().join("store"), || {
        let before = asked::count();
        load_for_run(&env, &repo).unwrap();
        assert_eq!(asked::count(), before + 1);
    });
}

/// The files of the engine's source, less the tests, with their text.
fn engine_sources() -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut todo = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && !p.to_string_lossy().ends_with("_tests.rs")
            {
                let text = std::fs::read_to_string(&p).unwrap();
                out.push((p, text));
            }
        }
    }
    out
}

/// The entry points of the engine that load a registry each call the one function's wrapper, and
/// no other file of the engine calls a loader of the registry crate: `query` and `links` are shown
/// above to ask it, and a run, the rows gate and a tool are shown here to be the callers that do,
/// since each is a whole process or a git repository of its own.
#[test]
fn every_entry_point_of_the_engine_that_loads_calls_the_one_function() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let text_of = |rel: &str| std::fs::read_to_string(src.join(rel)).unwrap();
    for (file, call) in [
        ("entry/dispatch.rs", "registry::load_for_run(&cfg"),
        ("entry/dispatch.rs", "registry::query_for_run(&cfg"),
        ("entry/dispatch.rs", "registry::links_for_run(&cfg"),
        ("entry/rows_gate.rs", "registry::load_for_run(cfg"),
        ("entry/tool.rs", "registry::load_for_run(cfg"),
    ] {
        assert!(text_of(file).contains(call), "{file} calls `{call}`");
    }
    const LOADERS: [&str; 7] = [
        "load_registry_for(",
        "load_registry_from(",
        "load_registry_in_dir(",
        "load_registry_kept(",
        "load_registry_for_expr_from(",
        "cmd_query(",
        "cmd_links(",
    ];
    let mut found = Vec::new();
    for (file, text) in engine_sources() {
        let name = file
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        // The verb that builds the index loads through the keeper it opens itself, whatever the
        // constant says; the keeper's own file is the one place that hands one to a load.
        if name == "registry/keeper.rs" || name == "entry/registry_index.rs" {
            continue;
        }
        for l in LOADERS {
            if text.contains(l) {
                found.push(format!("{name}: {l}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "these files of the engine load a registry without asking the one function: {found:?}"
    );
}

const CONFIG: &str = "project_name = \"fixture\"\ncrate_prefix = \"fixture\"\n\n\
    [[registry.namespace]]\nkey = \"ticket\"\ntitle = \"Tickets\"\n\n\
    [[registry.namespace.field]]\nname = \"title\"\ntype = \"string\"\n";

fn write(mock: &Path, name: &str, title: &str) {
    std::fs::write(
        mock.join("registry").join(name),
        format!("[[ticket]]\nid = \"{name}\"\ntitle = \"{title}\"\n"),
    )
    .unwrap();
}

/// Every file under `dir` with its bytes.
fn held(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    out
}

/// A run of the engine over a project whose index was built by the verb and whose one source then
/// changed leaves the index's store as it found it where the constant names no run, and keeps the
/// changed source where it names one.
#[test]
fn a_load_of_the_engine_leaves_the_index_as_the_constant_says() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let mock = repo.join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    for name in ["a.toml", "b.toml"] {
        write(&mock, name, "T");
    }
    let env = Env::from_dir(&mock).unwrap();
    let base = dir.path().join("store");
    test_base::with(base.clone(), || {
        let store = IndexStore::open(&repo).unwrap();
        index(&env, Some(&store)).unwrap();
        drop(store);
        let own = DiskVerdicts::index_directory(&base);
        let before = held(&own);
        assert!(!before.is_empty(), "the verb built the index");
        write(&mock, "b.toml", "changed");
        let registry = load_for_run(&env, &repo).expect("the registry loads");
        drop(registry);
        let after = held(&own);
        if KEEPER_RUN.is_none() {
            assert_eq!(
                before, after,
                "a load of the engine read and wrote no index"
            );
        } else {
            assert_ne!(
                before, after,
                "a load through the index kept the changed source"
            );
        }
    });
}
