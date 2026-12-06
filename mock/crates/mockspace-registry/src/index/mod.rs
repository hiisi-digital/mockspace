//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry index: what is derived from the registry's sources, an entry per source holding
//! what its carrier read, kept through the keeper a caller hands in, and the registry gathered from
//! those entries and closed on every load.
//!
//! What does not build, each guarantee with its refusal.
//!
//! A count of what a load read is made only by a load.
//!
//! ```compile_fail,E0451
//! use mockspace_registry::Reads;
//! let forged = Reads { listed: 3, read: 0, kept: 3, passed: 0 };
//! ```
//!
//! An entry of the index is made only by a carrier's read: nothing outside the crate names one.
//!
//! ```compile_fail,E0603
//! use mockspace_registry::index::entry::keep;
//! ```
//!
//! The control, reaching a count the one way there is.
//!
//! ```
//! use mockspace_registry::{Kinds, RegistryStores, load_registry_kept};
//! let dir = std::env::temp_dir().join("mockspace-registry-index-doc-control");
//! let (_, reads) = load_registry_kept(
//!     &RegistryStores::directory(&dir),
//!     &Kinds::from_layers(&[]).0,
//!     None,
//!     None,
//! )
//! .unwrap();
//! assert_eq!(reads.listed(), 0);
//! ```

mod entry;
mod memo;

use std::collections::BTreeSet;
use std::fmt;

use mockspace_verdicts::VerdictCache;

pub(crate) use self::memo::Memo;
use crate::stores::{RegistryStoreError, RegistryStores};
use crate::typed::{Carried, Carrier, Closed, Kinds, Origin, Registry, Table};

/// What one load did with the sources of a registry: how many it listed, read from their store,
/// took from the index, and passed over unopened. Made only by a load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reads {
    listed: usize,
    read:   usize,
    kept:   usize,
    passed: usize,
}

impl Reads {
    /// The sources the load listed.
    pub const fn listed(&self) -> usize {
        self.listed
    }

    /// The sources read from their store.
    pub const fn read(&self) -> usize {
        self.read
    }

    /// The sources taken from the index, unopened.
    pub const fn kept(&self) -> usize {
        self.kept
    }

    /// The sources the index passed over by their kinds, unopened and undecoded.
    pub const fn passed(&self) -> usize {
        self.passed
    }
}

impl fmt::Display for Reads {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "read {} of {} sources, {} from the index",
            self.read, self.listed, self.kept
        )?;
        if self.passed > 0 {
            write!(f, ", {} passed over", self.passed)?;
        }
        Ok(())
    }
}

/// Load the registry of `stores` through its index: the rows of the kinds in `wanted`, or every
/// row where it is `None`, typed against `kinds`, with what the load read.
///
/// A source with a content id whose entry `kept` holds is gathered from the entry and not opened;
/// any other source is read, carried, gathered, and kept where it has an id. With no keeper the
/// entries last for this one call.
///
/// # Errors
///
/// A store that cannot be listed or read.
pub fn load_registry_kept(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
    kept: Option<&dyn VerdictCache>,
) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
    let memo = Memo::default();
    load_through(stores, kinds, wanted, kept.unwrap_or(&memo))
}

/// [`load_registry_kept`] with the keeper settled.
pub(crate) fn load_through(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
    keeper: &dyn VerdictCache,
) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
    let sources = stores.sources()?;
    let form = Table.form();
    let mut reads = Reads {
        listed: sources.len(),
        read:   0,
        kept:   0,
        passed: 0,
    };
    let mut reg = Registry::new(kinds.clone());
    for source in sources {
        let place = stores
            .source_of(&source.path)
            .to_string_lossy()
            .into_owned();
        if let Some(id) = &source.id
            && let Some(names) = entry::kept_kinds(keeper, form, &place, id)
        {
            if wanted.is_some_and(|w| names.is_disjoint(w)) {
                reads.passed += 1;
                continue;
            }
            if let Some(rows) = entry::kept_rows(keeper, form, &place, id) {
                reads.kept += 1;
                reg.gather_carried(&Origin::Own, Carried {
                    rows,
                    refusals: Vec::new(),
                });
                continue;
            }
        }
        let Some(bytes) = stores.read(&source.path)? else { continue };
        reads.read += 1;
        if let Some(w) = wanted
            && !names_a_wanted_header(&bytes, w)
        {
            continue;
        }
        let carried = Table.read(&place, &bytes);
        if let Some(id) = &source.id {
            entry::keep(keeper, form, &place, id, &carried);
        }
        reg.gather_carried(&Origin::Own, carried);
    }
    Ok((reg.close(), reads))
}

/// Whether the text of `bytes` writes a `[[key]]` header of a kind in `wanted`, folded as a kind
/// is. A header written with inner spaces (`[[ key ]]`) is valid TOML that the needle does not
/// find, so such a text is taken as naming one.
fn names_a_wanted_header(bytes: &[u8], wanted: &BTreeSet<String>) -> bool {
    let folded = String::from_utf8_lossy(bytes).replace('-', "_");
    folded.contains("[[ ") || wanted.iter().any(|k| folded.contains(&format!("[[{k}]]")))
}

#[cfg(test)]
mod tests;
