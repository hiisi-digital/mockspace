//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one place a raw row becomes a typed one, against the kinds table.

use std::collections::BTreeMap;

use super::carrier::RawRow;
use super::decl::fold_name;
use super::kinds::Kinds;
use super::raw::{Raw, toml_of};
use super::refusal::Refusal;
use super::typing::{Misfit, is_key};
use super::value::{Unresolved, Value};

/// A row's typed fields.
pub(crate) type Fields = BTreeMap<String, Value<Unresolved>>;

/// What typing a raw row gave: its kind and key where they were readable, which the rules over the
/// whole set count whether the row typed or not, its fields where it typed, and its refusals.
pub(crate) struct Typed {
    pub(crate) id:       Option<(String, String)>,
    pub(crate) fields:   Option<Fields>,
    pub(crate) refusals: Vec<Refusal>,
}

impl Typed {
    fn refused(id: Option<(String, String)>, refusals: Vec<Refusal>) -> Typed {
        Typed {
            id,
            fields: None,
            refusals,
        }
    }
}

pub(crate) fn type_row(kinds: &Kinds, raw: RawRow) -> Typed {
    let place = raw.place;
    let name = fold_name(&raw.kind);
    let Some(kind) = kinds.get(&name) else {
        let nearest = kinds.nearest(&name).map(String::from);
        return Typed::refused(None, vec![Refusal::UndeclaredKind {
            kind: raw.kind,
            nearest,
            place,
        }]);
    };
    let key = match raw.id {
        None => {
            return Typed::refused(None, vec![Refusal::MissingId {
                kind: name,
                place,
            }]);
        },
        Some(Raw::Str(s)) if is_key(&s) => s,
        Some(other) => {
            let key = match other {
                Raw::Str(s) => s,
                other => toml_of(&other),
            };
            return Typed::refused(None, vec![Refusal::MalformedKey {
                kind: name,
                key,
                place,
            }]);
        },
    };
    let mut out = Vec::new();
    let mut fields = Fields::new();
    let mut seen: Vec<String> = Vec::new();
    for (field, value) in raw.fields {
        let (kind_n, key_n, place_n) = (name.clone(), key.clone(), place.clone());
        if field == "id" || seen.contains(&field) {
            out.push(Refusal::DuplicateField {
                kind: kind_n,
                key: key_n,
                field,
                place: place_n,
            });
            continue;
        }
        seen.push(field.clone());
        if kind.path.contains(&field) {
            out.push(Refusal::FoldedFieldWritten {
                kind: kind_n,
                key: key_n,
                field,
                place: place_n,
            });
            continue;
        }
        let Some(def) = kind.field(&field) else {
            out.push(Refusal::UndeclaredField {
                kind: kind_n,
                key: key_n,
                field,
                place: place_n,
            });
            continue;
        };
        match def.typed(&value) {
            Ok(v) => {
                fields.insert(field, v);
            },
            Err(Misfit::Type) => {
                let (declared, written) = (def.ty.to_string(), toml_of(&value));
                out.push(Refusal::WrongType {
                    kind: kind_n,
                    key: key_n,
                    field,
                    declared,
                    written,
                    place: place_n,
                });
            },
            Err(Misfit::Expression(why)) => {
                out.push(Refusal::MalformedExpression {
                    kind: kind_n,
                    key: key_n,
                    field,
                    why,
                    place: place_n,
                });
            },
            Err(Misfit::OutOfBounds(value)) => {
                out.push(Refusal::OutOfBounds {
                    kind: kind_n,
                    key: key_n,
                    field,
                    value,
                    place: place_n,
                });
            },
            Err(Misfit::NotInSet(value)) => {
                out.push(Refusal::NotInSet {
                    kind: kind_n,
                    key: key_n,
                    field,
                    value,
                    place: place_n,
                });
            },
        }
    }
    for def in kind
        .fields
        .iter()
        .filter(|d| d.required && !kind.path.contains(&d.name))
    {
        if !seen.contains(&def.name) {
            out.push(Refusal::MissingField {
                kind:  name.clone(),
                key:   key.clone(),
                field: def.name.clone(),
                place: place.clone(),
            });
        }
    }
    if out.is_empty() {
        Typed {
            id:       Some((name, key)),
            fields:   Some(fields),
            refusals: out,
        }
    } else {
        Typed::refused(Some((name, key)), out)
    }
}
