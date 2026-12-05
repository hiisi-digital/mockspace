//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry as text, which every renderer and lint view reads until values are resolved.

use std::borrow::Cow;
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
    /// The line of `source` its row starts on, so a finding can point at the row.
    pub line:   u32,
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
///
/// The rows and the index of kinds are the view's own: a reader asks for a row by `get`, for a
/// kind's rows by `rows_of`, and both fold the kind they are handed, so no reader indexes by a kind
/// it has not folded.
///
/// ```compile_fail
/// let view = mockspace_registry::TextView::default();
/// let _ = &view.rows;
/// ```
///
/// ```compile_fail
/// let view = mockspace_registry::TextView::default();
/// let _ = &view.by_kind;
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextView {
    rows:    BTreeMap<String, TextRow>,
    by_kind: BTreeMap<String, Vec<String>>,
}

/// `name` folded as a kind's name is, borrowed where the fold leaves it as it is, so a lookup of a
/// name already folded builds nothing.
fn folded(name: &str) -> Cow<'_, str> {
    match mockspace_refnames::fold(name) {
        Some(f) if f != *name => Cow::Owned(f.to_string()),
        _ => Cow::Borrowed(name),
    }
}

impl TextView {
    pub fn of(registry: &Registry<Closed>) -> TextView {
        let mut view = TextView::default();
        for r in registry.rows().filter(|r| *r.id().origin() == Origin::Own) {
            view.insert(TextRow {
                kind:   r.id().kind().to_string(),
                key:    r.id().key().to_string(),
                source: PathBuf::from(r.place().file()),
                line:   r.place().line(),
                fields: r
                    .fields()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.text()))
                    .collect(),
            });
        }
        view
    }

    /// Puts `row` in under its `kind::key`, its kind folded as a lookup folds it, and at the end of
    /// its kind's keys. A row of an id already in the view replaces it and keeps its place among
    /// its kind's keys.
    pub fn insert(&mut self, mut row: TextRow) {
        if let Cow::Owned(kind) = folded(&row.kind) {
            row.kind = kind;
        }
        let q = row.qualified();
        let kind = row.kind.clone();
        if self.rows.insert(q.clone(), row).is_none() {
            self.by_kind.entry(kind).or_default().push(q);
        }
    }

    /// The row of `kind::key`, its kind as declared or folded. Every reader of the text looks a row
    /// up here, so the kind is folded in this one place.
    pub fn get(&self, qualified: &str) -> Option<&TextRow> {
        self.rows.get(&*key_of(qualified))
    }

    /// The ids of `kind`'s rows, as declared or folded, in the order of their ids.
    pub fn rows_of(&self, kind: &str) -> &[String] {
        self.by_kind.get(&*folded(kind)).map_or(&[], Vec::as_slice)
    }

    /// Every row, in the order of their `kind::key`.
    pub fn rows(&self) -> impl Iterator<Item = &TextRow> {
        self.rows.values()
    }

    /// The `kind::key` of every row, in order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.rows.keys().map(String::as_str)
    }

    /// Every row with its `kind::key`, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &TextRow)> {
        self.rows.iter().map(|(q, r)| (q.as_str(), r))
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Every kind that has a row in the view, with the ids of its rows in the order of their ids.
    pub fn kinds(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.by_kind
            .iter()
            .map(|(k, ids)| (k.as_str(), ids.as_slice()))
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The kinds' index of this view and no row: what a resolver reads of the namespaces while it
    /// lends rows to a view one at a time.
    pub fn index_only(&self) -> TextView {
        TextView {
            rows:    BTreeMap::new(),
            by_kind: self.by_kind.clone(),
        }
    }

    /// Takes every row out and leaves the index of kinds as it is.
    pub fn clear_rows(&mut self) {
        self.rows.clear();
    }

    /// Lends `row` under `qualified`, its kind folded as a lookup folds it, without touching the
    /// index of kinds, to a view made by `index_only`.
    pub fn lend_row(&mut self, qualified: String, mut row: TextRow) {
        if let Cow::Owned(kind) = folded(&row.kind) {
            row.kind = kind;
        }
        let key = match key_of(&qualified) {
            Cow::Owned(k) => k,
            Cow::Borrowed(_) => qualified,
        };
        self.rows.insert(key, row);
    }

    /// Puts `fields` in place of those of the row of `qualified`, its kind as declared or folded,
    /// where the view holds one.
    pub fn set_fields(&mut self, qualified: &str, fields: BTreeMap<String, String>) {
        if let Some(row) = self.rows.get_mut(&*key_of(qualified)) {
            row.fields = fields;
        }
    }
}

/// `kind::key` with its kind folded, or a bare kind folded; borrowed where the fold leaves it as it
/// is, so a key already folded builds nothing.
fn key_of(qualified: &str) -> Cow<'_, str> {
    match qualified.split_once("::") {
        Some((kind, key)) => {
            match folded(kind) {
                Cow::Borrowed(_) => Cow::Borrowed(qualified),
                Cow::Owned(kind) => Cow::Owned(format!("{kind}::{key}")),
            }
        },
        None => folded(qualified),
    }
}
