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

/// The run of the registry bench the keeper is handed for, as the run's directory is named,
/// `<UTC start>-<commit>`. None where no run passes the gate on cells that are committed: every
/// load then reads from nothing, as before, and neither reads nor writes the index.
pub(crate) const KEEPER_RUN: Option<&str> = None;

/// Whether the run [`KEEPER_RUN`] names also holds `ref_check` and `ref_index_warm` and they
/// passed, so a load over a mounted ref is handed the keeper too.
pub(crate) const KEEPER_RUN_HOLDS_REF_ARMS: bool = false;

/// `keeper` where `run` names a run and, for a project that mounts a ref, the run's ref arms
/// passed; none otherwise, without opening anything.
pub(crate) fn handed<K>(
    run: Option<&str>,
    ref_arms: bool,
    mounts_ref: bool,
    keeper: impl FnOnce() -> Option<K>,
) -> Option<K> {
    match run {
        Some(_) if ref_arms || !mounts_ref => keeper(),
        _ => None,
    }
}

/// The keeper for a load of the project at `repo`: its index's store where the constant names a
/// run, else none.
pub(crate) fn keeper_for_run(repo: &Path, mounts_ref: bool) -> Option<IndexStore> {
    handed(KEEPER_RUN, KEEPER_RUN_HOLDS_REF_ARMS, mounts_ref, || {
        IndexStore::open(repo)
    })
}

/// The registry of the project at `repo`, loaded as every load of the engine is: through the
/// keeper [`keeper_for_run`] gives, or from nothing.
pub(crate) fn load_for_run(
    cfg: &dyn RegistryEnv,
    repo: &Path,
) -> Result<Registry<Closed>, RegistryStoreError> {
    let (kinds, _) = Kinds::from_layers(&cfg.declarations());
    let stores = cfg.registry_stores()?;
    let keeper = keeper_for_run(repo, !cfg.stores().is_empty());
    let (registry, _) = load_registry_kept(
        &stores,
        &kinds,
        None,
        keeper.as_ref().map(|k| k as &dyn IndexKeeper),
    )?;
    Ok(registry)
}
