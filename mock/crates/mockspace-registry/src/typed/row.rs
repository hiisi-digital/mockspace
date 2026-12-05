//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a row is: its identity, and the only way to it.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::carrier::Place;
use super::kinds::Kind;
use super::registry::{Closed, Registry};
use super::value::{Unresolved, Value};

/// The space a source belongs to, named by whoever gathers it and never written on a row.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// The space the registry is of.
    Own,
    /// Another space, by the name its caller gives it.
    Named(String),
}

/// What makes two rows one row: the origin it was read under, its kind and its key. Keys compare
/// name by name, so every key a key is a proper prefix of comes right after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowId {
    origin: Origin,
    kind:   String,
    key:    String,
}

impl Ord for RowId {
    fn cmp(&self, o: &Self) -> Ordering {
        (&self.origin, &self.kind)
            .cmp(&(&o.origin, &o.kind))
            .then_with(|| self.key.split("::").cmp(o.key.split("::")))
    }
}

impl PartialOrd for RowId {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl RowId {
    pub(crate) const fn new(origin: Origin, kind: String, key: String) -> RowId {
        RowId {
            origin,
            kind,
            key,
        }
    }

    pub const fn origin(&self) -> &Origin {
        &self.origin
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    /// The row's id as a path: its kind, then the names of its key.
    pub fn path(&self) -> crate::resolver::IdPath {
        crate::resolver::IdPath::of_row(&self.kind, &self.key)
    }

    /// Whether `self`'s key extends `o`'s, in the same origin and kind.
    pub(crate) fn extends(&self, o: &RowId) -> bool {
        self.origin == o.origin
            && self.kind == o.kind
            && self.key.len() > o.key.len()
            && self.key.starts_with(&o.key)
            && self.key[o.key.len() ..].starts_with("::")
    }
}

/// A row as a reader sees it: a borrow of the closed registry that holds it. Its fields are
/// private and only a closed registry makes one, so a row never leaves the registry that typed it.
#[derive(Clone, Copy, Debug)]
pub struct RowRef<'r> {
    registry: &'r Registry<Closed>,
    id:       &'r RowId,
    fields:   &'r BTreeMap<String, Value<Unresolved>>,
    place:    &'r Place,
}

impl<'r> RowRef<'r> {
    pub(crate) const fn new(
        registry: &'r Registry<Closed>,
        id: &'r RowId,
        fields: &'r BTreeMap<String, Value<Unresolved>>,
        place: &'r Place,
    ) -> Self {
        RowRef {
            registry,
            id,
            fields,
            place,
        }
    }

    pub const fn id(&self) -> &'r RowId {
        self.id
    }

    /// The kind the row was typed against, of the registry that holds it. `None` never comes back
    /// from a row of a closed registry, since a row of an undeclared kind is refused.
    pub fn kind(&self) -> Option<&'r Kind> {
        self.registry.kinds().get(&self.id.kind)
    }

    pub fn field(&self, name: &str) -> Option<&'r Value<Unresolved>> {
        self.fields.get(name)
    }

    pub const fn fields(&self) -> &'r BTreeMap<String, Value<Unresolved>> {
        self.fields
    }

    pub const fn place(&self) -> &'r Place {
        self.place
    }
}
