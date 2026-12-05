//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry as text, which every renderer and lint view reads until values are resolved.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::registry::{Closed, Registry};
use super::row::Origin;

/// One row as text: its kind, its key, the file it was read from, and every field through the
/// one projection, `Value::text`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextRow {
    pub kind:   String,
    pub key:    String,
    /// Where it was read, so a finding can point at a file.
    pub source: PathBuf,
    pub fields: BTreeMap<String, String>,
}

impl TextRow {
    /// `kind::key`, the form a reference selects and a page anchors.
    pub fn qualified(&self) -> String {
        format!("{}::{}", self.kind, self.key)
    }

    /// The anchor for this row on its kind's page.
    pub fn anchor(&self) -> String {
        self.key.replace('_', "-")
    }
}

/// Every row of a closed registry's own origin as text, keyed `kind::key`, and the keys of each
/// kind in the order of their ids. Nothing here is typed again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextView {
    pub rows:    BTreeMap<String, TextRow>,
    pub by_kind: BTreeMap<String, Vec<String>>,
}

impl TextView {
    pub fn of(registry: &Registry<Closed>) -> TextView {
        let mut view = TextView::default();
        for r in registry.rows().filter(|r| *r.id().origin() == Origin::Own) {
            let row = TextRow {
                kind:   r.id().kind().to_string(),
                key:    r.id().key().to_string(),
                source: PathBuf::from(r.place().file()),
                fields: r
                    .fields()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.text()))
                    .collect(),
            };
            let q = row.qualified();
            view.by_kind
                .entry(row.kind.clone())
                .or_default()
                .push(q.clone());
            view.rows.insert(q, row);
        }
        view
    }

    pub fn get(&self, qualified: &str) -> Option<&TextRow> {
        self.rows.get(qualified)
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}
