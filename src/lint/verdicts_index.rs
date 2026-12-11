//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The keeper of the registry index: the code of the store of saved verdicts, opened in a
//! directory of its own beside the lints' (see [`DiskVerdicts::index_directory`]), so a run of the
//! lints opens no record of the index. A record is bytes and the store keeps it whole, as it keeps
//! any value.

use std::path::Path;

use mockspace_lint_rules::verdict::VerdictCache;
use mockspace_registry::IndexKeeper;

use super::DiskVerdicts;

/// The registry index's store, the keeper a load of the registry is handed.
pub struct IndexStore(DiskVerdicts);

impl IndexStore {
    /// The store for the repository at `repo`, in the index's own directory, or `None` where the
    /// run is not to use one: switched off, or nowhere to put it.
    #[must_use]
    pub fn open(repo: &Path) -> Option<Self> {
        DiskVerdicts::open_beside(repo, "").map(Self)
    }

    /// The store for `repo` in `directory`, which is the index's own: where a caller keeps it.
    #[must_use]
    pub fn open_in(directory: &Path, repo: &Path) -> Option<Self> {
        DiskVerdicts::open_in(directory, repo, "").map(Self)
    }

    /// [`Self::open_in`] as the store opens once the generation has turned, where every record the
    /// generation before holds is written again as a load finds it.
    #[must_use]
    pub fn open_in_the_next_generation(directory: &Path, repo: &Path) -> Option<Self> {
        DiskVerdicts::open_in_the_next_generation(directory, repo, "").map(Self)
    }
}

impl IndexKeeper for IndexStore {
    fn digest(&self, parts: &[&[u8]]) -> String {
        VerdictCache::digest(&self.0, parts)
    }

    fn replay(&self, key: &str) -> Option<Vec<u8>> {
        self.0.replay_bytes(key)
    }

    fn keep(&self, key: &str, record: &[u8]) {
        self.0.remember_bytes(key, record);
    }
}

#[cfg(test)]
#[path = "verdicts_index_tests.rs"]
mod tests;
