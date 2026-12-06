//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry of a space: it owns its kinds table and every row typed against it.

use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use super::carrier::{Carried, Carrier, Place};
use super::kinds::Kinds;
use super::refusal::Refusal;
use super::row::{Origin, RowId, RowRef};
use super::rowtype::{Fields, type_row};
use super::value::{Scalar, Value};

/// Every copy of one id that was read: its fields where it typed, and its place. A second copy is
/// kept whole.
#[derive(Debug, Default)]
struct Copies(Vec<(Option<Fields>, Place)>);

impl Copies {
    fn places(&self) -> Vec<Place> {
        self.0.iter().map(|(_, p)| p.clone()).collect()
    }
}

/// The state of a registry still taking sources. It gives no row.
#[derive(Debug)]
pub struct Gathering;

/// The state of a registry whose rules over the whole set have run. It takes no source.
#[derive(Debug)]
pub struct Closed;

/// The registry of one space. It owns its kinds table and every row.
#[derive(Debug)]
pub struct Registry<S> {
    kinds:    Kinds,
    entries:  BTreeMap<RowId, Copies>,
    withheld: BTreeMap<RowId, Copies>,
    refusals: Vec<Refusal>,
    state:    PhantomData<S>,
}

impl Registry<Gathering> {
    pub fn new(kinds: Kinds) -> Self {
        Registry {
            kinds,
            entries: BTreeMap::new(),
            withheld: BTreeMap::new(),
            refusals: Vec::new(),
            state: PhantomData,
        }
    }

    /// Read one source of `origin` through `carrier` and type every row it hands back. A row
    /// refused for a field keeps its id, which the rules over the whole set still count.
    pub fn gather(&mut self, origin: &Origin, carrier: &dyn Carrier, path: &str, bytes: &[u8]) {
        self.gather_carried(origin, carrier.read(path, bytes));
    }

    /// Type and take what a carrier already read of one source of `origin`, as [`Self::gather`]
    /// does with a read of its own, so rows kept from an earlier read type as a fresh read would.
    pub fn gather_carried(&mut self, origin: &Origin, carried: Carried) {
        self.refusals.extend(carried.refusals);
        for raw in carried.rows {
            let place = raw.place.clone();
            let mut typed = type_row(&self.kinds, raw);
            self.refusals.append(&mut typed.refusals);
            if let Some((kind, key)) = typed.id {
                let id = RowId::new(origin.clone(), kind, key);
                self.entries
                    .entry(id)
                    .or_default()
                    .0
                    .push((typed.fields, place));
            }
        }
    }

    /// Run the rules over the whole set: a second copy of one id, a key that is a proper prefix of
    /// another of its kind, and the keys folded into fields. One pass over the ids in order finds
    /// every branch, since a key's extensions come right after it.
    pub fn close(mut self) -> Registry<Closed> {
        let mut refused: BTreeSet<RowId> = BTreeSet::new();
        for (id, copies) in &self.entries {
            if copies.0.len() > 1 {
                self.refusals.push(Refusal::DuplicateId {
                    id:     id.clone(),
                    places: copies.places(),
                });
                refused.insert(id.clone());
            }
            if copies.0.iter().any(|(f, _)| f.is_none()) {
                refused.insert(id.clone());
            }
        }
        // The keys still open as prefixes, nearest last: a key's extensions come right after it, so
        // a key that extends none of them closes them, and one that extends one is a branch of the
        // nearest.
        let mut open: Vec<&RowId> = Vec::new();
        for b in self.entries.keys() {
            while open.last().is_some_and(|a| !b.extends(a)) {
                open.pop();
            }
            let nearest = open.last().copied();
            open.push(b);
            if let Some(a) = nearest {
                let mut places = self.entries[a].places();
                places.extend(self.entries[b].places());
                self.refusals.push(Refusal::IdIsABranch {
                    id: a.clone(),
                    of: b.clone(),
                    places,
                });
                refused.insert(a.clone());
                refused.insert(b.clone());
            }
        }
        refused.extend(self.fold_keys());
        for id in refused {
            if let Some(e) = self.entries.remove(&id) {
                self.withheld.insert(id, e);
            }
        }
        Registry {
            kinds:    self.kinds,
            entries:  self.entries,
            withheld: self.withheld,
            refusals: self.refusals,
            state:    PhantomData,
        }
    }

    /// The fields a kind's `path` names take their values from the leading names of a key, read
    /// against the keys of each field's target kind in the same origin, every key read counted
    /// whether its row typed or not.
    fn fold_keys(&mut self) -> Vec<RowId> {
        let mut keys: BTreeMap<(Origin, String), BTreeSet<String>> = BTreeMap::new();
        for id in self.entries.keys() {
            keys.entry((id.origin().clone(), id.kind().to_string()))
                .or_default()
                .insert(id.key().to_string());
        }
        let empty = BTreeSet::new();
        let mut sets = Vec::new();
        let mut refused = Vec::new();
        for (id, copies) in &self.entries {
            let Some(kind) = self.kinds.get(id.kind()) else { continue };
            if kind.path.is_empty() {
                continue;
            }
            let targets: Vec<(&str, &BTreeSet<String>)> = kind
                .path
                .iter()
                .map(|p| {
                    match kind.field(p).map(|f| &f.ty.scalar) {
                        Some(Scalar::Row(t)) => {
                            (
                                p.as_str(),
                                keys.get(&(id.origin().clone(), t.clone()))
                                    .unwrap_or(&empty),
                            )
                        },
                        _ => (p.as_str(), &empty),
                    }
                })
                .collect();
            let names: Vec<&str> = id.key().split("::").collect();
            let mut readings = Vec::new();
            readings_of(&names, &targets, &mut Vec::new(), &mut readings);
            match readings.as_slice() {
                [one] => sets.push((id.clone(), one.clone())),
                _ => {
                    let place = copies.0[0].1.clone();
                    self.refusals.push(Refusal::UnfoldableId {
                        id: id.clone(),
                        readings: readings.len(),
                        place,
                    });
                    refused.push(id.clone());
                },
            }
        }
        for (id, set) in sets {
            for (fields, _) in self
                .entries
                .get_mut(&id)
                .into_iter()
                .flat_map(|e| e.0.iter_mut())
            {
                if let Some(f) = fields {
                    for (field, value) in &set {
                        f.insert((*field).to_string(), Value::Row(value.clone()));
                    }
                }
            }
        }
        refused
    }
}

/// Every way the leading names of `names` fold into `targets` in order, each target taking a run
/// of names that is one of its keys, and one name left as the leaf.
fn readings_of<'a>(
    names: &[&str],
    targets: &[(&'a str, &BTreeSet<String>)],
    so_far: &mut Vec<(&'a str, String)>,
    out: &mut Vec<Vec<(&'a str, String)>>,
) {
    let Some(((field, keys), rest)) = targets.split_first() else {
        if names.len() == 1 {
            out.push(so_far.clone());
        }
        return;
    };
    for take in 1 .. names.len() {
        let head = names[.. take].join("::");
        if keys.contains(&head) {
            so_far.push((field, head));
            readings_of(&names[take ..], rest, so_far, out);
            so_far.pop();
        }
    }
}

impl Registry<Closed> {
    /// The row of `kind`, as declared or folded, and `key`, read under the registry's own origin.
    pub fn row(&self, kind: &str, key: &str) -> Option<RowRef<'_>> {
        self.row_of(&Origin::Own, kind, key)
    }

    pub fn row_of(&self, origin: &Origin, kind: &str, key: &str) -> Option<RowRef<'_>> {
        let id = RowId::new(
            origin.clone(),
            super::decl::fold_name(kind),
            key.to_string(),
        );
        self.entries
            .get_key_value(&id)
            .and_then(|(id, e)| self.row_ref(id, e))
    }

    /// Every row that passed every rule, in the order of its id.
    pub fn rows(&self) -> impl Iterator<Item = RowRef<'_>> {
        self.entries
            .iter()
            .filter_map(|(id, e)| self.row_ref(id, e))
    }

    fn row_ref<'r>(&'r self, id: &'r RowId, copies: &'r Copies) -> Option<RowRef<'r>> {
        match copies.0.as_slice() {
            [(Some(fields), place)] => Some(RowRef::new(self, id, fields, place)),
            _ => None,
        }
    }

    /// Every origin a row or a withheld id was gathered under, once each, in order.
    pub fn origins(&self) -> impl Iterator<Item = &Origin> {
        let mut seen: BTreeSet<&Origin> = BTreeSet::new();
        for id in self.entries.keys().chain(self.withheld.keys()) {
            seen.insert(id.origin());
        }
        seen.into_iter()
    }

    /// The ids a rule over the whole set refused, which give no row.
    pub fn withheld(&self) -> impl Iterator<Item = &RowId> {
        self.withheld.keys()
    }

    /// Every refusal of every carrier and of the registry, in the order they were made.
    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    pub const fn kinds(&self) -> &Kinds {
        &self.kinds
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
