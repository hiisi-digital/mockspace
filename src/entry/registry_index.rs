//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock registry-index`: build the registry index whole, and bring it current.
//!
//! The verb loads the registry through the index and keeps every source it carries: its first call
//! carries every source, and every call after it carries only the sources whose content has no
//! entry in the store, and keeps those. It is gated by no bench: it builds the index, and what
//! reads it is another matter.

use std::process::ExitCode;

use crate::config::Config;
use crate::lint::verdicts::IndexStore;
use crate::registry::{IndexKeeper, Kinds, RegistryEnv, load_registry_kept};

/// Load the registry of `env` through `keeper`, or through none, and say what the load did.
///
/// With a keeper every source whose content has no entry is carried and kept, so the index is
/// built whole by the first call and brought current by each after it. With none every source is
/// carried and nothing is kept.
pub(crate) fn index(
    env: &dyn RegistryEnv,
    keeper: Option<&dyn IndexKeeper>,
) -> Result<String, String> {
    let kinds = Kinds::from_layers(&env.declarations()).0;
    let stores = env.registry_stores().map_err(|e| e.to_string())?;
    let (_, reads) =
        load_registry_kept(&stores, &kinds, None, keeper).map_err(|e| e.to_string())?;
    Ok(match keeper {
        Some(_) => {
            format!(
                "registry index: carried {} of {} sources, {} from the index",
                reads.carried(),
                reads.listed(),
                reads.kept()
            )
        },
        None => {
            format!(
                "registry index: no store, carried {} of {} sources and kept none",
                reads.carried(),
                reads.listed()
            )
        },
    })
}

/// The verb, over the project's config and the index's store of its own.
pub(crate) fn run(cfg: &Config, args: &[String]) -> ExitCode {
    if let Some(arg) = args.first() {
        eprintln!("error: `registry-index` takes no argument, got `{arg}`");
        return ExitCode::FAILURE;
    }
    let store = IndexStore::open(&cfg.repo_root);
    match index(cfg, store.as_ref().map(|s| s as &dyn IndexKeeper)) {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        },
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        },
    }
}
