//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A load of the registry: its sources listed, each read, carried and typed, and the registry
//! gathered from them and closed. A load carries every source it opens and keeps nothing.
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
//! The index's module is private to the crate, so nothing outside it reaches a load's parts but
//! through a load.
//!
//! ```compile_fail,E0603
//! use mockspace_registry::index;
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
//! )
//! .unwrap();
//! assert_eq!(reads.listed(), 0);
//! ```

mod headers;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

use self::headers::Headers;
use crate::stores::{RegistryStoreError, RegistryStores};
use crate::typed::{Carrier, Closed, Kinds, Origin, Registry, Table};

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

    /// The sources the index passed over by their headers, unopened and undecoded.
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

/// The loads this process has made, each counted once when it lists the registry's sources.
static LOADS: AtomicUsize = AtomicUsize::new(0);

/// How many loads of a registry this process has made, through any function.
pub fn loads() -> usize {
    LOADS.load(Ordering::Relaxed)
}

/// Load the registry of `stores`: the rows of the kinds in `wanted`, or every row where it is
/// `None`, typed against `kinds`, with what the load read.
///
/// Every source is listed, read and carried; a source whose headers name none of `wanted` is read
/// and not carried.
///
/// # Errors
///
/// A store that cannot be listed or read.
pub fn load_registry_kept(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
    Pass::open(stores)?.load(kinds, wanted)
}

/// One call's pass over the sources: listed once, each read at most once however many loads of
/// the call ask for it.
pub(crate) struct Pass<'a> {
    stores:  &'a RegistryStores,
    sources: Vec<String>,
    bytes:   BTreeMap<String, Option<Vec<u8>>>,
}

impl<'a> Pass<'a> {
    /// List the sources of `stores`.
    pub(crate) fn open(stores: &'a RegistryStores) -> Result<Self, RegistryStoreError> {
        LOADS.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            stores,
            sources: stores.files()?,
            bytes: BTreeMap::new(),
        })
    }

    /// The registry of the kinds in `wanted`, or of every kind, from this pass's sources.
    pub(crate) fn load(
        &mut self,
        kinds: &Kinds,
        wanted: Option<&BTreeSet<String>>,
    ) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
        let mut reads = Reads {
            listed: self.sources.len(),
            read:   0,
            kept:   0,
            passed: 0,
        };
        let mut reg = Registry::new(kinds.clone());
        for path in &self.sources {
            if !self.bytes.contains_key(path) {
                let read = self.stores.read(path)?;
                if read.is_some() {
                    reads.read += 1;
                }
                self.bytes.insert(path.clone(), read);
            }
            let Some(Some(bytes)) = self.bytes.get(path) else { continue };
            if wanted.is_some_and(|w| !Headers::of(bytes).name_any(w)) {
                continue;
            }
            let place = self.stores.source_of(path).to_string_lossy().into_owned();
            reg.gather_carried(&Origin::Own, Table.read(&place, bytes));
        }
        Ok((reg.close(), reads))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod cases_tests;
