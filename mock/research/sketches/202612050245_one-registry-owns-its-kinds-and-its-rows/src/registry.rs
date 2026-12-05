//! The registry of a space: it owns its kinds table and every row typed against it, and it
//! is the one place a raw value becomes a typed one.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use crate::carrier::{Carrier, Moment, Place, Raw, RawRow};
use crate::decl::{Kind, Kinds, fold_name, is_key};
use crate::value::{Date, Datetime, Expr, Scalar, Span, Time, Type, Unresolved, Value};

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

/// Which space a source belongs to, given by whoever gathers, never written on a row. A row
/// of a repository read into a workspace keeps that repository in its identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    Own,
    Repo(String),
}

/// What makes two rows one row: the space it was read from, its kind and its key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RowId {
    origin: Origin,
    kind:   String,
    key:    String,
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

    fn spelled(&self) -> String {
        match &self.origin {
            Origin::Own => format!("{}::{}", self.kind, self.key),
            Origin::Repo(r) => format!("{r}:{}::{}", self.kind, self.key),
        }
    }
}

struct RowData {
    fields: BTreeMap<String, Value<Unresolved>>,
    places: Vec<Place>,
}

/// The state of a registry still taking rows.
pub struct Gathering;
/// The state of a registry whose rules over the whole set have run; it takes no row.
pub struct Closed;

/// The registry of one space. It owns the kinds table and every row, so a row is valid
/// against the table it is held with, and no row of another table can be put in it: nothing
/// public takes a typed row, and a row is reached only through [`RowRef`], which carries the
/// registry it came from.
pub struct Registry<S> {
    kinds:    Kinds,
    rows:     BTreeMap<RowId, RowData>,
    refusals: Vec<crate::Refusal>,
    state:    PhantomData<S>,
}

impl Registry<Gathering> {
    pub fn new(kinds: Kinds) -> Self {
        Registry {
            kinds,
            rows: BTreeMap::new(),
            refusals: Vec::new(),
            state: PhantomData,
        }
    }

    /// Read one source of `origin` through `carrier` and type every row it hands back.
    pub fn gather(&mut self, origin: &Origin, carrier: &dyn Carrier, path: &str, bytes: &[u8]) {
        let carried = carrier.read(path, bytes);
        self.refusals.extend(carried.refusals);
        for raw in carried.rows {
            match type_row(&self.kinds, raw) {
                Ok((kind, key, fields, place)) => {
                    let id = RowId {
                        origin: origin.clone(),
                        kind,
                        key,
                    };
                    match self.rows.get_mut(&id) {
                        Some(existing) => existing.places.push(place),
                        None => {
                            self.rows.insert(id, RowData {
                                fields,
                                places: vec![place],
                            });
                        },
                    }
                },
                Err(mut r) => self.refusals.append(&mut r),
            }
        }
    }

    /// Run the rules over the whole set: a second row of one id, a key that is a proper
    /// prefix of another of its kind, and the keys folded from fields.
    pub fn close(mut self) -> Registry<Closed> {
        for (id, row) in &self.rows {
            if row.places.len() > 1 {
                self.refusals.push(Refusal::DuplicateId {
                    id:     id.spelled(),
                    places: row.places.clone(),
                });
            }
        }
        let ids: Vec<RowId> = self.rows.keys().cloned().collect();
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1 ..] {
                if a.origin == b.origin
                    && a.kind == b.kind
                    && b.key.starts_with(&format!("{}::", a.key))
                {
                    let mut places = self.rows[a].places.clone();
                    places.extend(self.rows[b].places.clone());
                    self.refusals.push(Refusal::IdIsABranch {
                        id: a.spelled(),
                        of: b.spelled(),
                        places,
                    });
                }
            }
        }
        self.fold_keys();
        Registry {
            kinds:    self.kinds,
            rows:     self.rows,
            refusals: self.refusals,
            state:    PhantomData,
        }
    }

    /// The fields a kind's `path` names take their values from the leading names of a key:
    /// each path field, in order, takes the leading names that are a key of its target kind,
    /// and one name is left for the leaf. No reading, or more than one, is refused.
    fn fold_keys(&mut self) {
        let keys_of =
            |kind: &str, rows: &BTreeMap<RowId, RowData>, origin: &Origin| -> Vec<String> {
                rows.keys()
                    .filter(|r| r.kind == kind && &r.origin == origin)
                    .map(|r| r.key.clone())
                    .collect()
            };
        let mut sets: Vec<(RowId, Vec<(String, String)>)> = Vec::new();
        let mut refused = Vec::new();
        for (id, row) in &self.rows {
            let Some(kind) = self.kinds.get(&id.kind) else { continue };
            if kind.path.is_empty() {
                continue;
            }
            let names: Vec<&str> = id.key.split("::").collect();
            let targets: Vec<(String, Vec<String>)> = kind
                .path
                .iter()
                .map(|p| {
                    let Some(f) = kind.field(p) else { return (p.clone(), Vec::new()) };
                    let Scalar::Row(target) = &f.ty.scalar else { return (p.clone(), Vec::new()) };
                    (p.clone(), keys_of(target, &self.rows, &id.origin))
                })
                .collect();
            let mut readings = Vec::new();
            readings_of(&names, &targets, &mut Vec::new(), &mut readings);
            match readings.as_slice() {
                [one] => sets.push((id.clone(), one.clone())),
                _ => {
                    refused.push(Refusal::UnfoldableId {
                        id:       id.spelled(),
                        readings: readings.len(),
                        place:    row.places[0].clone(),
                    })
                },
            }
        }
        for (id, set) in sets {
            if let Some(row) = self.rows.get_mut(&id) {
                for (field, value) in set {
                    row.fields.insert(field, Value::Row(value));
                }
            }
        }
        self.refusals.extend(refused);
    }
}

fn readings_of(
    names: &[&str],
    targets: &[(String, Vec<String>)],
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
        self.rows.get_key_value(&id).map(|(id, data)| {
            RowRef {
                registry: self,
                id,
                data,
            }
        })
    }

    pub fn rows(&self) -> impl Iterator<Item = RowRef<'_>> {
        self.rows.iter().map(|(id, data)| {
            RowRef {
                registry: self,
                id,
                data,
            }
        })
    }

    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    pub fn kinds(&self) -> &Kinds {
        &self.kinds
    }
}

/// A row as a reader sees it: a borrow of the registry that holds it, so its kind is always
/// the one it was typed against.
#[cfg(not(feature = "open_fields"))]
#[derive(Clone, Copy)]
pub struct RowRef<'r> {
    registry: &'r Registry<Closed>,
    id:       &'r RowId,
    data:     &'r RowData,
}

#[cfg(feature = "open_fields")]
#[derive(Clone, Copy)]
pub struct RowRef<'r> {
    pub registry: &'r Registry<Closed>,
    pub id:       &'r RowId,
    pub data:     &'r RowData,
}

impl<'r> RowRef<'r> {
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
        self.data.fields.get(name)
    }

    pub fn fields(&self) -> &'r BTreeMap<String, Value<Unresolved>> {
        &self.data.fields
    }

    pub fn places(&self) -> &'r [Place] {
        &self.data.places
    }
}

type Typed = (String, String, BTreeMap<String, Value<Unresolved>>, Place);

/// The one place a raw row becomes a typed one, against the kinds table.
fn type_row(kinds: &Kinds, raw: RawRow) -> Result<Typed, Vec<Refusal>> {
    let place = raw.place.clone();
    let name = fold_name(&raw.kind);
    let Some(kind) = kinds.get(&name) else {
        return Err(vec![Refusal::UndeclaredKind {
            nearest: kinds.nearest(&name),
            kind: raw.kind,
            place,
        }]);
    };
    let key = match raw.id {
        None => {
            return Err(vec![Refusal::MissingId {
                kind: name,
                place,
            }]);
        },
        Some(Raw::Str(s)) if is_key(&s) => s,
        Some(other) => {
            let key = match other {
                Raw::Str(s) => s,
                other => format!("{other:?}"),
            };
            return Err(vec![Refusal::MalformedKey {
                kind: name,
                key,
                place,
            }]);
        },
    };
    let mut out = Vec::new();
    let mut fields = BTreeMap::new();
    let at = |field: &str| (name.clone(), key.clone(), field.to_string(), place.clone());
    for (field, value) in raw.fields {
        let (kind_n, key_n, field_n, place_n) = at(&field);
        if fields.contains_key(&field) {
            out.push(Refusal::DuplicateField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        }
        if kind.path.contains(&field) {
            out.push(Refusal::FoldedFieldWritten {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        }
        let Some(def) = kind.field(&field) else {
            out.push(Refusal::UndeclaredField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
            continue;
        };
        match typed(&def.ty, &value) {
            Ok(v) => {
                let mut fine = true;
                for member in members(&v) {
                    if let Value::Integer(n) = member
                        && (def.min.is_some_and(|m| *n < m) || def.max.is_some_and(|m| *n > m))
                    {
                        out.push(Refusal::OutOfBounds {
                            kind:  kind_n.clone(),
                            key:   key_n.clone(),
                            field: field_n.clone(),
                            value: *n,
                            place: place_n.clone(),
                        });
                        fine = false;
                    }
                    if !def.values.is_empty()
                        && !matches!(member, Value::Expr(_))
                        && !def.values.contains(&member.text())
                    {
                        out.push(Refusal::NotInSet {
                            kind:  kind_n.clone(),
                            key:   key_n.clone(),
                            field: field_n.clone(),
                            value: member.text(),
                            place: place_n.clone(),
                        });
                        fine = false;
                    }
                }
                if fine {
                    fields.insert(field, v);
                }
            },
            Err(Wrong::Type) => {
                out.push(Refusal::WrongType {
                    kind:     kind_n,
                    key:      key_n,
                    field:    field_n,
                    declared: def.ty.to_string(),
                    written:  crate::carrier::toml_of(&value),
                    place:    place_n,
                })
            },
            Err(Wrong::Expression(why)) => {
                out.push(Refusal::MalformedExpression {
                    kind: kind_n,
                    key: key_n,
                    field: field_n,
                    why,
                    place: place_n,
                })
            },
        }
    }
    for def in &kind.fields {
        if def.required
            && !kind.path.contains(&def.name)
            && !fields.contains_key(&def.name)
            && !out.iter().any(|r| names_field(r, &def.name))
        {
            let (kind_n, key_n, field_n, place_n) = at(&def.name);
            out.push(Refusal::MissingField {
                kind:  kind_n,
                key:   key_n,
                field: field_n,
                place: place_n,
            });
        }
    }
    if out.is_empty() { Ok((name, key, fields, place)) } else { Err(out) }
}

fn names_field(r: &Refusal, name: &str) -> bool {
    match r {
        Refusal::WrongType {
            field,
            ..
        }
        | Refusal::NotInSet {
            field,
            ..
        }
        | Refusal::OutOfBounds {
            field,
            ..
        }
        | Refusal::MalformedExpression {
            field,
            ..
        } => field == name,
        _ => false,
    }
}

fn members<X>(v: &Value<X>) -> Vec<&Value<X>> {
    match v {
        Value::List(items) => items.iter().collect(),
        other => vec![other],
    }
}

pub(crate) enum Wrong {
    Type,
    Expression(String),
}

/// A value of `ty` from what the form wrote, or why not.
fn typed(ty: &Type, raw: &Raw) -> Result<Value<Unresolved>, Wrong> {
    if let (false, Raw::Str(s)) = (ty.scalar == Scalar::String, raw) {
        // A whole value written as one `{{ }}` in a field that holds no text is an
        // expression; in a text field the braces are templating and the value is text.
        if let Some(e) = Expr::of(s) {
            return e.map(Value::Expr).map_err(Wrong::Expression);
        }
    }
    if !ty.list {
        return typed_scalar(&ty.scalar, raw);
    }
    let Raw::Array(items) = raw else { return Err(Wrong::Type) };
    items
        .iter()
        .map(|i| typed_scalar(&ty.scalar, i))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::List)
}

/// A value of the scalar `s` from what the form wrote. A moment may be written as the form's
/// own date and time or as text in the same form; nothing else converts.
pub(crate) fn typed_scalar(s: &Scalar, raw: &Raw) -> Result<Value<Unresolved>, Wrong> {
    let moment = |raw: &Raw| -> Option<Moment> {
        match raw {
            Raw::Moment(m) => Some(m.clone()),
            Raw::Str(t) => moment_of_text(t),
            _ => None,
        }
    };
    let date = |d: Option<(u16, u8, u8)>| d.and_then(|(y, m, d)| Date::new(y, m, d));
    let time = |t: Option<(u8, u8, u8, u32)>| t.and_then(|(h, m, s, n)| Time::new(h, m, s, n));
    let v = match (s, raw) {
        (Scalar::String, Raw::Str(t)) => Value::String(t.clone()),
        (Scalar::Integer, Raw::Int(n)) => Value::Integer(*n),
        (Scalar::Boolean, Raw::Bool(b)) => Value::Boolean(*b),
        (Scalar::Ref, Raw::Str(t)) if !t.trim().is_empty() => Value::Ref(t.clone()),
        (Scalar::Row(_), Raw::Str(t)) if is_key(t) => Value::Row(t.clone()),
        (Scalar::Span, Raw::Str(t)) => Value::Span(Span::parse(t).ok_or(Wrong::Type)?),
        (Scalar::Date, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: None,
                    offset: None,
                }) => Value::Date(date(d).ok_or(Wrong::Type)?),
                _ => return Err(Wrong::Type),
            }
        },
        (Scalar::Time, r) => {
            match moment(r) {
                Some(Moment {
                    date: None,
                    time: t @ Some(_),
                    offset: None,
                }) => Value::Time(time(t).ok_or(Wrong::Type)?),
                _ => return Err(Wrong::Type),
            }
        },
        (Scalar::Datetime, r) => {
            match moment(r) {
                Some(Moment {
                    date: d @ Some(_),
                    time: t @ Some(_),
                    offset,
                }) => {
                    Value::Datetime(Datetime::new(
                        date(d).ok_or(Wrong::Type)?,
                        time(t).ok_or(Wrong::Type)?,
                        offset,
                    ))
                },
                _ => return Err(Wrong::Type),
            }
        },
        _ => return Err(Wrong::Type),
    };
    Ok(v)
}

/// A moment written as text, `2026-10-28`, `18:49`, `2026-10-27T18:49:00Z`, read by the same
/// TOML reader a moment written bare is: the text is put where a value goes and read.
fn moment_of_text(t: &str) -> Option<Moment> {
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || "-:T .Z+".contains(c))
    {
        return None;
    }
    let doc = format!("[[m]]\nid = \"m\"\nv = {}\n", t.replacen(' ', "T", 1));
    let carried = crate::carrier::Table.read("(text)", doc.as_bytes());
    match carried.rows.first()?.fields.first()? {
        (_, Raw::Moment(m)) => Some(m.clone()),
        _ => None,
    }
}
