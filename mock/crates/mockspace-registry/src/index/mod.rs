//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry index: what is derived from the registry's sources, an entry per source holding
//! the raw rows its carrier read, found again only under the content the source had and kept
//! through the keeper a caller hands in, and the registry gathered from those entries and the
//! sources carried, typed and closed on every load.
//!
//! What does not build, each guarantee with its refusal.
//!
//! A count of what a load did is made only by a load.
//!
//! ```compile_fail,E0451
//! use mockspace_registry::Reads;
//! let forged = Reads { listed: 3, read: 0, carried: 0, kept: 3, passed: 0 };
//! ```
//!
//! The index's module is private to the crate, so nothing outside it reaches an entry, to make
//! one or to read one, but through a load.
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
//!     None,
//! )
//! .unwrap();
//! assert_eq!(reads.listed(), 0);
//! ```

mod entry;
mod headers;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

pub use self::entry::IndexKeeper;
use self::headers::Headers;
use crate::stores::{Listing, RegistryStoreError, RegistryStores};
use crate::typed::{Carried, Carrier, Closed, Kinds, Origin, Registry, Table};

/// What one load did with the sources of a registry: how many it listed, read from their store,
/// carried, took from the index, and passed over by the kinds they hold. Made only by a load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reads {
    listed:  usize,
    read:    usize,
    carried: usize,
    kept:    usize,
    passed:  usize,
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

    /// The sources carried: their text read into rows by their carrier.
    pub const fn carried(&self) -> usize {
        self.carried
    }

    /// The sources whose rows were taken from the index, not carried.
    pub const fn kept(&self) -> usize {
        self.kept
    }

    /// The sources passed over by the kinds they hold, none of them wanted.
    pub const fn passed(&self) -> usize {
        self.passed
    }
}

impl fmt::Display for Reads {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "carried {} of {} sources, {} from the index, {} read",
            self.carried, self.listed, self.kept, self.read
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
/// `None`, typed against `kinds`, with what the load did.
///
/// A source whose entry `keeper` holds under the content the load found is gathered from the entry
/// and not carried; any other is read, carried and typed, and its rows are kept once its carrier
/// refused nothing. A source on a mounted ref is found by the blob id its tree names, listed once
/// at one tip and read at that tip, and is not read where its entry is held; one on a directory is
/// found by the digest of the bytes read. A record that does not decode is no entry. With no
/// keeper every source is carried and nothing is kept. A caller that holds a keeper builds the
/// index whole by loading through it, and every load through it brings it current.
///
/// # Errors
///
/// A store that cannot be listed or read.
pub fn load_registry_kept(
    stores: &RegistryStores,
    kinds: &Kinds,
    wanted: Option<&BTreeSet<String>>,
    keeper: Option<&dyn IndexKeeper>,
) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
    Pass::open(stores, keeper)?.load(kinds, wanted)
}

/// One call's pass over the sources: listed once, each read at most once however many loads of
/// the call ask for it.
pub(crate) struct Pass<'a> {
    stores:  &'a RegistryStores,
    keeper:  Option<&'a dyn IndexKeeper>,
    listing: Listing,
    bytes:   BTreeMap<String, Option<Vec<u8>>>,
}

impl<'a> Pass<'a> {
    /// List the sources of `stores`, once.
    pub(crate) fn open(
        stores: &'a RegistryStores,
        keeper: Option<&'a dyn IndexKeeper>,
    ) -> Result<Self, RegistryStoreError> {
        LOADS.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            stores,
            keeper,
            listing: stores.listing()?,
            bytes: BTreeMap::new(),
        })
    }

    /// The registry of the kinds in `wanted`, or of every kind, from this pass's sources.
    pub(crate) fn load(
        &mut self,
        kinds: &Kinds,
        wanted: Option<&BTreeSet<String>>,
    ) -> Result<(Registry<Closed>, Reads), RegistryStoreError> {
        let form = Table.form();
        let mut reads = Reads {
            listed:  self.listing.sources.len(),
            read:    0,
            carried: 0,
            kept:    0,
            passed:  0,
        };
        let mut reg = Registry::new(kinds.clone());
        for listed in &self.listing.sources {
            let path = &listed.path;
            let place = self.stores.source_of(path).to_string_lossy().into_owned();
            // a source on a ref is found by the id its tree names, and not read where it is held
            let named = self
                .keeper
                .zip(listed.id.as_ref())
                .map(|(keeper, id)| (keeper, entry::tree_key(keeper, form, &place, id)));
            if let Some((keeper, key)) = &named
                && let Some(rows) = entry::kept_rows(*keeper, key)
            {
                if wanted.is_some_and(|w| !Headers::of_rows(&rows).name_any(w)) {
                    reads.passed += 1;
                } else {
                    reads.kept += 1;
                    reg.gather_carried(&Origin::Own, Carried {
                        rows,
                        refusals: Vec::new(),
                    });
                }
                continue;
            }
            if !self.bytes.contains_key(path) {
                let read = self.listing.read(self.stores, path)?;
                if read.is_some() {
                    reads.read += 1;
                }
                self.bytes.insert(path.clone(), read);
            }
            let Some(Some(bytes)) = self.bytes.get(path) else { continue };
            if wanted.is_some_and(|w| !Headers::of(bytes).name_any(w)) {
                reads.passed += 1;
                continue;
            }
            // a source on a directory is found by the digest of the bytes read
            let key = match (named, self.keeper) {
                (Some((_, key)), _) => key,
                (None, Some(keeper)) => entry::bytes_key(keeper, form, &place, bytes),
                (None, None) => String::new(),
            };
            let keeper = self.keeper;
            if let Some(keeper) = keeper
                && listed.id.is_none()
                && let Some(rows) = entry::kept_rows(keeper, &key)
            {
                reads.kept += 1;
                reg.gather_carried(&Origin::Own, Carried {
                    rows,
                    refusals: Vec::new(),
                });
                continue;
            }
            let carried = Table.read(&place, bytes);
            reads.carried += 1;
            if let Some(keeper) = keeper
                && carried.refusals.is_empty()
            {
                entry::keep(keeper, &key, &carried.rows);
            }
            reg.gather_carried(&Origin::Own, carried);
        }
        Ok((reg.close(), reads))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod cases_tests;
