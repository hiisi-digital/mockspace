//! The registry of a space: it owns its kinds table and every row typed against it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use crate::carrier::{Carrier, Place};
use crate::decl::{Kind, Kinds};
use crate::typing::{Outcome, type_row};
use crate::value::{Scalar, Unresolved, Value};

/// Every refusal of a carrier, of the declarations and of the registry: one vocabulary, each
/// with the finding kind it is reported as and everything it names.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    Unreadable {
        place: Place,
        why:   String,
    },
    NotRows {
        name:  String,
        place: Place,
    },
    DeclarationUnread {
        layer: String,
        why:   String,
    },
    UnknownKey {
        layer: String,
        kind:  String,
        field: Option<String>,
        key:   String,
    },
    DuplicateKindKey {
        key:   String,
        layer: String,
    },
    Declaration {
        kind: String,
        what: String,
    },
    UndeclaredKind {
        kind:    String,
        nearest: Option<String>,
        place:   Place,
    },
    MissingId {
        kind:  String,
        place: Place,
    },
    MalformedKey {
        kind:  String,
        key:   String,
        place: Place,
    },
    UndeclaredField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    DuplicateField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    FoldedFieldWritten {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    WrongType {
        kind:     String,
        key:      String,
        field:    String,
        declared: String,
        written:  String,
        place:    Place,
    },
    MissingField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    NotInSet {
        kind:  String,
        key:   String,
        field: String,
        value: String,
        place: Place,
    },
    OutOfBounds {
        kind:  String,
        key:   String,
        field: String,
        value: i64,
        place: Place,
    },
    MalformedExpression {
        kind:  String,
        key:   String,
        field: String,
        why:   String,
        place: Place,
    },
    DuplicateId {
        id:     String,
        places: Vec<Place>,
    },
    IdIsABranch {
        id:     String,
        of:     String,
        places: Vec<Place>,
    },
    UnfoldableId {
        id:       String,
        readings: usize,
        place:    Place,
    },
}

impl Refusal {
    /// The finding kind a refusal is reported as.
    pub fn kind(&self) -> &'static str {
        match self {
            Refusal::Unreadable {
                ..
            } => "unreadable-source",
            Refusal::NotRows {
                ..
            } => "not-rows",
            Refusal::DeclarationUnread {
                ..
            } => "unread-declaration",
            Refusal::UnknownKey {
                ..
            } => "unknown-config-key",
            Refusal::DuplicateKindKey {
                ..
            } => "duplicate-namespace-key",
            Refusal::Declaration {
                ..
            } => "unfit-declaration",
            Refusal::UndeclaredKind {
                ..
            } => "undeclared-kind",
            Refusal::MissingId {
                ..
            } => "missing-id",
            Refusal::MalformedKey {
                ..
            } => "malformed-key",
            Refusal::UndeclaredField {
                ..
            } => "undeclared-field",
            Refusal::DuplicateField {
                ..
            } => "duplicate-field",
            Refusal::FoldedFieldWritten {
                ..
            } => "folded-field-written",
            Refusal::WrongType {
                ..
            } => "wrong-type",
            Refusal::MissingField {
                ..
            } => "missing-field",
            Refusal::NotInSet {
                ..
            } => "value-not-in-set",
            Refusal::OutOfBounds {
                ..
            } => "value-out-of-bounds",
            Refusal::MalformedExpression {
                ..
            } => "malformed-expression",
            Refusal::DuplicateId {
                ..
            } => "duplicate-id",
            Refusal::IdIsABranch {
                ..
            } => "id-is-a-branch",
            Refusal::UnfoldableId {
                ..
            } => "unfoldable-id",
        }
    }
}

/// Which space a source belongs to, given by whoever gathers, never written on a row.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    Own,
    Repo(String),
}

/// What makes two rows one row: the space it was read from, its kind and its key. Keys
/// compare name by name, so every key a key is a proper prefix of comes right after it.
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
            .then_with(|| {
                if cfg!(feature = "string_order") {
                    self.key.cmp(&o.key)
                } else {
                    self.key.split("::").cmp(o.key.split("::"))
                }
            })
    }
}

impl PartialOrd for RowId {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl RowId {
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    fn extends(&self, o: &RowId) -> bool {
        self.origin == o.origin
            && self.kind == o.kind
            && self.key.starts_with(&format!("{}::", o.key))
    }

    /// How a refusal names the id. A stand-in: how a reference spells a repository's prefix
    /// is not settled here.
    fn spelled(&self) -> String {
        match &self.origin {
            Origin::Own => format!("{}::{}", self.kind, self.key),
            Origin::Repo(r) => format!("{}::{} (read from {r})", self.kind, self.key),
        }
    }
}

/// Every copy of one id that was read: its fields where it typed, and its place. A second
/// copy is kept whole, so a later merge has what it needs.
#[derive(Default)]
struct Entry {
    copies: Vec<(Option<BTreeMap<String, Value<Unresolved>>>, Place)>,
}

impl Entry {
    fn places(&self) -> Vec<Place> {
        self.copies.iter().map(|(_, p)| p.clone()).collect()
    }
}

/// The state of a registry still taking rows.
pub struct Gathering;
/// The state of a registry whose rules over the whole set have run; it takes no row.
pub struct Closed;

/// The registry of one space. It owns the kinds table and every row. A closed registry gives
/// only rows that passed every rule: an id a rule over the whole set refused is withheld,
/// with every copy of it, and its refusal says why.
pub struct Registry<S> {
    kinds:    Kinds,
    entries:  BTreeMap<RowId, Entry>,
    withheld: BTreeMap<RowId, Entry>,
    refusals: Vec<crate::Refusal>,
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
    /// refused for a field still has its id counted by the rules over the whole set.
    pub fn gather(&mut self, origin: &Origin, carrier: &dyn Carrier, path: &str, bytes: &[u8]) {
        let carried = carrier.read(path, bytes);
        self.refusals.extend(carried.refusals);
        for raw in carried.rows {
            let place = crate::typing::place_of(&raw);
            let (id, fields) = match type_row(&self.kinds, raw) {
                Outcome::Row((kind, key, fields)) => (Some((kind, key)), Some(fields)),
                Outcome::Refused {
                    id,
                    mut refusals,
                } => {
                    self.refusals.append(&mut refusals);
                    (
                        if cfg!(feature = "refused_rows_uncounted") { None } else { id },
                        None,
                    )
                },
            };
            if let Some((kind, key)) = id {
                let id = RowId {
                    origin: origin.clone(),
                    kind,
                    key,
                };
                self.entries
                    .entry(id)
                    .or_default()
                    .copies
                    .push((fields, place));
            }
        }
    }

    /// Run the rules over the whole set: a second copy of one id, a key that is a proper
    /// prefix of another of its kind, and the keys folded from fields. One pass over the ids
    /// in order finds every branch, since a key's extensions come right after it.
    pub fn close(mut self) -> Registry<Closed> {
        let mut refused: BTreeSet<RowId> = BTreeSet::new();
        for (id, e) in &self.entries {
            if e.copies.len() > 1 {
                self.refusals.push(Refusal::DuplicateId {
                    id:     id.spelled(),
                    places: e.places(),
                });
                refused.insert(id.clone());
            }
            if e.copies.iter().any(|(f, _)| f.is_none()) {
                refused.insert(id.clone());
            }
        }
        let ids: Vec<&RowId> = self.entries.keys().collect();
        for pair in ids.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.extends(a) {
                let mut places = self.entries[a].places();
                places.extend(self.entries[b].places());
                self.refusals.push(Refusal::IdIsABranch {
                    id: a.spelled(),
                    of: b.spelled(),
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

    /// The fields a kind's `path` names take their values from the leading names of a key,
    /// read against the keys of each field's target kind in the same origin, every key read
    /// counted whether its row typed or not.
    fn fold_keys(&mut self) -> Vec<RowId> {
        let mut keys: BTreeMap<(Origin, String), BTreeSet<String>> = BTreeMap::new();
        for id in self.entries.keys() {
            keys.entry((id.origin.clone(), id.kind.clone()))
                .or_default()
                .insert(id.key.clone());
        }
        let empty = BTreeSet::new();
        let mut sets = Vec::new();
        let mut refused = Vec::new();
        for (id, e) in &self.entries {
            let Some(kind) = self.kinds.get(&id.kind) else { continue };
            if kind.path.is_empty() {
                continue;
            }
            let targets: Vec<(String, &BTreeSet<String>)> = kind
                .path
                .iter()
                .map(|p| {
                    match kind.field(p).map(|f| &f.ty.scalar) {
                        Some(Scalar::Row(t)) => {
                            (
                                p.clone(),
                                keys.get(&(id.origin.clone(), t.clone())).unwrap_or(&empty),
                            )
                        },
                        _ => (p.clone(), &empty),
                    }
                })
                .collect();
            let names: Vec<&str> = id.key.split("::").collect();
            let mut readings = Vec::new();
            readings_of(&names, &targets, &mut Vec::new(), &mut readings);
            match readings.as_slice() {
                [one] => sets.push((id.clone(), one.clone())),
                _ => {
                    self.refusals.push(Refusal::UnfoldableId {
                        id:       id.spelled(),
                        readings: readings.len(),
                        place:    e.copies[0].1.clone(),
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
                .flat_map(|e| e.copies.iter_mut())
            {
                for (field, value) in &set {
                    if let Some(f) = fields {
                        f.insert(field.clone(), Value::Row(value.clone()));
                    }
                }
            }
        }
        refused
    }
}

fn readings_of(
    names: &[&str],
    targets: &[(String, &BTreeSet<String>)],
    so_far: &mut Vec<(String, String)>,
    out: &mut Vec<Vec<(String, String)>>,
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
            so_far.push((field.clone(), head));
            readings_of(&names[take ..], rest, so_far, out);
            so_far.pop();
        }
    }
}

/// The guarantee broken on purpose: a closed registry takes rows again.
#[cfg(feature = "gather_when_closed")]
impl Registry<Closed> {
    pub fn gather(&mut self, _origin: &Origin, _carrier: &dyn Carrier, _path: &str, _bytes: &[u8]) {
    }
}

/// The guarantee broken on purpose: a registry still gathering gives a row.
#[cfg(feature = "row_while_gathering")]
impl Registry<Gathering> {
    pub fn row(&self, _kind: &str, _key: &str) -> Option<()> {
        None
    }
}

impl Registry<Closed> {
    pub fn row(&self, kind: &str, key: &str) -> Option<RowRef<'_>> {
        self.row_of(&Origin::Own, kind, key)
    }

    pub fn row_of(&self, origin: &Origin, kind: &str, key: &str) -> Option<RowRef<'_>> {
        let id = RowId {
            origin: origin.clone(),
            kind:   kind.to_string(),
            key:    key.to_string(),
        };
        self.entries
            .get_key_value(&id)
            .and_then(|(id, e)| RowRef::of(self, id, e))
    }

    pub fn rows(&self) -> impl Iterator<Item = RowRef<'_>> {
        self.entries
            .iter()
            .filter_map(|(id, e)| RowRef::of(self, id, e))
    }

    /// The ids a rule over the whole set refused, which give no row.
    pub fn withheld(&self) -> impl Iterator<Item = &RowId> {
        self.withheld.keys()
    }

    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    pub fn kinds(&self) -> &Kinds {
        &self.kinds
    }
}

/// A row as a reader sees it: a borrow of the registry that holds it.
#[cfg(not(feature = "open_fields"))]
#[derive(Clone, Copy)]
pub struct RowRef<'r> {
    registry: &'r Registry<Closed>,
    id:       &'r RowId,
    fields:   &'r BTreeMap<String, Value<Unresolved>>,
    place:    &'r Place,
}

#[cfg(feature = "open_fields")]
#[derive(Clone, Copy)]
pub struct RowRef<'r> {
    pub registry: &'r Registry<Closed>,
    pub id:       &'r RowId,
    pub fields:   &'r BTreeMap<String, Value<Unresolved>>,
    pub place:    &'r Place,
}

impl<'r> RowRef<'r> {
    fn of(registry: &'r Registry<Closed>, id: &'r RowId, e: &'r Entry) -> Option<Self> {
        match e.copies.as_slice() {
            [(Some(fields), place)] => {
                Some(RowRef {
                    registry,
                    id,
                    fields,
                    place,
                })
            },
            _ => None,
        }
    }

    pub fn id(&self) -> &'r RowId {
        self.id
    }

    pub fn kind(&self) -> &'r Kind {
        self.registry
            .kinds
            .get(&self.id.kind)
            .expect("a row is typed against a kind of its own registry")
    }

    pub fn field(&self, name: &str) -> Option<&'r Value<Unresolved>> {
        self.fields.get(name)
    }

    pub fn fields(&self) -> &'r BTreeMap<String, Value<Unresolved>> {
        self.fields
    }

    pub fn place(&self) -> &'r Place {
        self.place
    }
}

/// The registry as text, which the renderers and lint views read until the resolved registry
/// exists: every row's fields through the one projection. Nothing here is typed again.
pub struct TextView {
    pub rows: Vec<(RowId, BTreeMap<String, String>)>,
}

impl TextView {
    pub fn of(registry: &Registry<Closed>) -> TextView {
        TextView {
            rows: registry
                .rows()
                .map(|r| {
                    (
                        r.id().clone(),
                        r.fields()
                            .iter()
                            .map(|(k, v)| (k.clone(), v.text()))
                            .collect(),
                    )
                })
                .collect(),
        }
    }
}
