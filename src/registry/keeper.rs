//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The keeper a load of the engine is handed: none, until a run of the registry bench is named
//! that the gate test accepts. Every load of a run, a query, the rows gate and a tool takes its
//! keeper from [`keeper_for_run`], so what the gate holds back is held back in one place.

use std::path::Path;

use mockspace_registry::{
    Closed,
    IndexKeeper,
    Kinds,
    Registry,
    RegistryEnv,
    RegistryStoreError,
    load_registry_kept,
};

use crate::lint::verdicts::IndexStore;

/// A run of the registry bench the keeper is handed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeeperRun {
    /// The run's directory name, `<UTC start>-<commit>`.
    pub name:           &'static str,
    /// Whether the run also holds `ref_check` and `ref_index_warm` and they passed, so a load over
    /// a mounted ref is handed the keeper too.
    pub holds_ref_arms: bool,
}

/// The run the keeper is handed for. None where no run passes the gate on cells that are
/// committed: every load then reads from nothing, as before, and neither reads nor writes the
/// index.
pub(crate) const KEEPER_RUN: Option<KeeperRun> = None;

/// Where a project's registry is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mount {
    /// In a directory of the tree.
    Directory,
    /// On a ref of a remote the project mounts.
    Ref,
}

impl Mount {
    /// A project that declares a store mounts a ref.
    fn of(cfg: &dyn RegistryEnv) -> Self {
        if cfg.stores().is_empty() { Self::Directory } else { Self::Ref }
    }
}

/// `keeper` where `run` names a run and, for a project that mounts a ref, the run holds the ref
/// arms; none otherwise, without opening anything.
pub(crate) fn handed<K>(
    run: Option<KeeperRun>,
    mount: Mount,
    keeper: impl FnOnce() -> Option<K>,
) -> Option<K> {
    match (run, mount) {
        (Some(_), Mount::Directory) => keeper(),
        (Some(r), Mount::Ref) if r.holds_ref_arms => keeper(),
        _ => None,
    }
}

/// The keeper for a load of the project at `repo`: its index's store where the constant names a
/// run, else none.
pub(crate) fn keeper_for_run(repo: &Path, mount: Mount) -> Option<IndexStore> {
    #[cfg(test)]
    asked::note();
    handed(KEEPER_RUN, mount, || IndexStore::open(repo))
}

/// The keeper of a load of the project `cfg` describes, at `repo`: [`keeper_for_run`]'s answer for
/// the stores it declares.
fn keeper_of(cfg: &dyn RegistryEnv, repo: &Path) -> Option<IndexStore> {
    keeper_for_run(repo, Mount::of(cfg))
}

/// The registry of the project at `repo`, loaded as every load of the engine is: through the
/// keeper [`keeper_for_run`] gives, or from nothing.
pub(crate) fn load_for_run(
    cfg: &dyn RegistryEnv,
    repo: &Path,
) -> Result<Registry<Closed>, RegistryStoreError> {
    let (kinds, _) = Kinds::from_layers(&cfg.declarations());
    let stores = cfg.registry_stores()?;
    let keeper = keeper_of(cfg, repo);
    let (registry, _) = load_registry_kept(
        &stores,
        &kinds,
        None,
        keeper.as_ref().map(|k| k as &dyn IndexKeeper),
    )?;
    Ok(registry)
}

/// `mock query`, over a registry loaded as every load of the engine is. The registry crate's
/// entry point takes the keeper as a parameter, since the crate cannot reach the engine's
/// function; this is the engine's call of it.
pub(crate) fn query_for_run(
    cfg: &dyn RegistryEnv,
    repo: &Path,
    expr: &str,
) -> std::process::ExitCode {
    let keeper = keeper_of(cfg, repo);
    mockspace_registry::cmd_query(cfg, expr, keeper.as_ref().map(|k| k as &dyn IndexKeeper))
}

/// `mock links`, over a registry loaded as every load of the engine is, as [`query_for_run`] is.
pub(crate) fn links_for_run(
    cfg: &dyn RegistryEnv,
    repo: &Path,
    id: &str,
) -> std::process::ExitCode {
    let keeper = keeper_of(cfg, repo);
    mockspace_registry::cmd_links(cfg, id, keeper.as_ref().map(|k| k as &dyn IndexKeeper))
}

/// How many times [`keeper_for_run`] was asked on this thread, so a test can show that a load asked
/// it and no other way of getting a keeper was taken.
#[cfg(test)]
pub(crate) mod asked {
    use std::cell::Cell;

    thread_local! {
        static ASKED: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn note() {
        ASKED.with(|a| a.set(a.get() + 1));
    }

    /// The number of questions asked so far on this thread.
    pub(crate) fn count() -> usize {
        ASKED.with(Cell::get)
    }
}
