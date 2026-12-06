//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry index: what is derived from the registry's sources, an entry per source its store
//! vouches for, holding what its carrier read and the headers its text writes, kept through the
//! keeper a caller hands in, and the registry gathered from those entries and the sources read and
//! closed on every load.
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

use mockspace_store::Oid;
use mockspace_verdicts::VerdictCache;

use self::headers::Headers;
use crate::stores::{RegistrySource, RegistryStoreError, RegistryStores};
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

/// Load the registry of `stores` through its index: the rows of the kinds in `wanted`, or every
/// row where it is `None`, typed against `kinds`, with what the load read.
///
/// A source its store vouches for whose entry `kept` holds is gathered from the entry and not
/// opened; any other source is read, carried and gathered, and a vouched one is kept once its
/// store confirms the bytes read. With no keeper no id is asked for and nothing is kept.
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
    Pass::open(stores, kept)?.load(kinds, wanted)
}

/// One call's pass over the sources: listed once, each read at most once however many loads of
/// the call ask for it.
pub(crate) struct Pass<'a> {
    stores:  &'a RegistryStores,
    keeper:  Option<&'a dyn VerdictCache>,
    sources: Vec<RegistrySource>,
    bytes:   BTreeMap<String, Option<Vec<u8>>>,
}

/// A read of a vouched source waiting for its store to confirm it, and what it would keep.
struct Waiting {
    at:      usize,
    place:   String,
    headers: Headers,
    rows:    Option<Carried>,
}

impl<'a> Pass<'a> {
    /// List the sources of `stores`, with their ids where a keeper will be asked for entries.
    pub(crate) fn open(
        stores: &'a RegistryStores,
        keeper: Option<&'a dyn VerdictCache>,
    ) -> Result<Self, RegistryStoreError> {
        LOADS.fetch_add(1, Ordering::Relaxed);
        let sources = match keeper {
            Some(_) => stores.sources()?,
            None => {
                stores
                    .files()?
                    .into_iter()
                    .map(|path| {
                        RegistrySource {
                            path,
                            id: None,
                        }
                    })
                    .collect()
            },
        };
        Ok(Self {
            stores,
            keeper,
            sources,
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
            listed: self.sources.len(),
            read:   0,
            kept:   0,
            passed: 0,
        };
        let mut reg = Registry::new(kinds.clone());
        let mut waiting: Vec<Waiting> = Vec::new();
        for at in 0 .. self.sources.len() {
            let source = &self.sources[at];
            let place = self
                .stores
                .source_of(&source.path)
                .to_string_lossy()
                .into_owned();
            let vouched = self.keeper.zip(source.id.as_ref());
            if let Some((keeper, id)) = vouched
                && let Some(headers) = entry::kept_headers(keeper, form, &place, id)
            {
                if wanted.is_some_and(|w| !headers.name_any(w)) {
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
            let path = source.path.clone();
            if !self.bytes.contains_key(&path) {
                let read = self.stores.read(&path)?;
                if read.is_some() {
                    reads.read += 1;
                }
                self.bytes.insert(path.clone(), read);
            }
            let Some(Some(bytes)) = self.bytes.get(&path) else { continue };
            let headers = Headers::of(bytes);
            let carried = match wanted {
                Some(w) if !headers.name_any(w) => None,
                _ => Some(Table.read(&place, bytes)),
            };
            if let Some(c) = &carried {
                reg.gather_carried(&Origin::Own, c.clone());
            }
            let refused = carried.as_ref().is_some_and(|c| !c.refusals.is_empty());
            if vouched.is_some() && !refused {
                waiting.push(Waiting {
                    at,
                    place,
                    headers,
                    rows: carried,
                });
            }
        }
        self.keep(form, waiting)?;
        Ok((reg.close(), reads))
    }

    /// Keep every waiting read its store confirms as the content of the id it was listed with.
    fn keep(&self, form: &str, waiting: Vec<Waiting>) -> Result<(), RegistryStoreError> {
        let Some(keeper) = self.keeper else { return Ok(()) };
        let claims: Vec<(&str, &Oid, &[u8])> = waiting
            .iter()
            .filter_map(|w| {
                let source = &self.sources[w.at];
                let id = source.id.as_ref()?;
                let bytes = self.bytes.get(&source.path)?.as_deref()?;
                Some((source.path.as_str(), id, bytes))
            })
            .collect();
        if claims.len() != waiting.len() {
            return Ok(());
        }
        let confirmed = self.stores.confirm(&claims)?;
        for ((w, (_, id, _)), yes) in waiting.iter().zip(&claims).zip(confirmed) {
            if yes {
                entry::keep(keeper, form, &w.place, id, entry::Read {
                    headers: &w.headers,
                    rows:    w.rows.as_ref().map(|c| c.rows.as_slice()),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod cases_tests;
