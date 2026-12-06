//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The key directory one build is made in: named by the revisions it builds against, held locked,
//! its crate written for those revisions and its lock seeded.
//!
//! Every pin the manifest carries is in the key (`store::revision`), so a directory is only ever
//! written for one set of pins, and the `Cargo.lock` cargo keeps there is its resolution of those.
//! A moved pin is another directory, which cargo resolves with no lock from before.
//!
//! One directory rewritten for every revision kept the lock of the first: cargo re-resolves a pack
//! whose rev moved and keeps each branch dependency below it where the lock pinned it, so the pack
//! at its new rev was built against the old tip of a branch it had moved past, and failed in its
//! own code with nothing saying the lock was the cause.

use std::fs::File;
use std::path::{Path, PathBuf};

use super::{Content, seed, store, write_cdylib_crate};
use crate::config::Config;

/// A key directory written for one build, locked for the write, the build and the load.
pub(super) struct KeyDir {
    pub dir: PathBuf,
    /// Released when the `KeyDir` is dropped.
    _lock:   File,
}

impl KeyDir {
    /// Resolve `content`'s packs once with `resolve`, name the directory from the key the
    /// revision is part of, take its lock, write the generated crate and seed its lock.
    ///
    /// The packs are resolved once so that the key and the written manifest cannot disagree
    /// about a tip that moved between two reads.
    pub(super) fn write(
        base: &Path,
        cfg: &Config,
        content: &Content,
        lint_rules_dep: &str,
        scope: Option<&str>,
        resolve: &dyn Fn(&str, &str) -> Result<String, String>,
    ) -> Result<KeyDir, String> {
        std::fs::create_dir_all(base)
            .map_err(|e| format!("could not create {}: {e}", base.display()))?;
        let packs = store::resolve_packs(&content.packs, &base.join(".pack-pins"), resolve);
        let revision = store::revision(lint_rules_dep, &packs);
        let manifest = store::lints_manifest_path(base, cfg, scope, &revision);
        let dir = manifest
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("no directory for {}", manifest.display()))?;
        crate::build_dir::mark(base);
        // One crate, several worktrees: each run rewrites it to point at its own lint sources, so the
        // write, the build and the load are one critical section.
        let lock = store::lock_dir(&dir)?;
        write_cdylib_crate(
            &dir,
            &content.lints_dir,
            &content.lint_files,
            &packs,
            &content.tools,
            lint_rules_dep,
            cfg,
        )?;
        seed::follow_consumer_lock(&dir, &cfg.mock_dir.join("Cargo.lock"))?;
        Ok(KeyDir {
            dir,
            _lock: lock,
        })
    }
}

#[cfg(test)]
#[path = "key_dir_tests.rs"]
mod tests;
