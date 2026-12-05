//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a refusal says, and where it points.

use super::carrier::Place;
use super::refusal::Refusal;
use super::row::RowId;

/// A row's id as a message names it: `kind::key`, behind its origin's name when it has one.
fn id_text(id: &RowId) -> String {
    match id.origin() {
        super::row::Origin::Own => format!("{}::{}", id.kind(), id.key()),
        super::row::Origin::Named(o) => format!("{o}: {}::{}", id.kind(), id.key()),
    }
}

fn places_text(places: &[Place]) -> String {
    places
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a refusal says, naming everything it carries.
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::DeclarationUnread {
                layer,
                why,
            } => write!(f, "{layer}: the declarations are not read: {why}"),
            Refusal::UnknownKey {
                layer,
                kind,
                field,
                key,
            } => {
                match field {
                    Some(field) => {
                        write!(
                            f,
                            "{layer}: the field `{kind}.{field}` declares `{key}`, which no field takes; it is passed over"
                        )
                    },
                    None => {
                        write!(
                            f,
                            "{layer}: `{kind}` declares `{key}`, which no kind takes; it is passed over"
                        )
                    },
                }
            },
            Refusal::DuplicateKindKey {
                layer,
                key,
            } => write!(f, "{layer}: `{key}` is declared twice in one layer"),
            Refusal::MisplacedBound {
                kind,
                field,
                why,
            } => write!(f, "`{kind}` declares on its field `{field}` {why}"),
            Refusal::UnfitValue {
                kind,
                field,
                ty,
                value,
            } => {
                write!(
                    f,
                    "`{kind}` lists `{value}` for its `{ty}` field `{field}`, which no value of that type is"
                )
            },
            Refusal::UnknownType {
                kind,
                field,
                ty,
            } => {
                write!(
                    f,
                    "`{kind}` declares its field `{field}` as `{ty}`, which is neither a type of the fixed set nor a declared kind"
                )
            },
            Refusal::FieldWithoutType {
                kind,
                field,
            } => {
                write!(
                    f,
                    "`{kind}` declares its field `{field}` with no `type` in any layer"
                )
            },
            Refusal::ReservedField {
                kind,
                field,
            } => {
                write!(
                    f,
                    "`{kind}` declares a field `{field}`, and `id` is every row's key"
                )
            },
            Refusal::UnfitPathField {
                kind,
                field,
            } => {
                write!(
                    f,
                    "`{kind}` names `{field}` in its `path`, which is no field holding one row"
                )
            },
            Refusal::UnfitNamedField {
                kind,
                key,
                field,
            } => {
                write!(
                    f,
                    "`{kind}` names `{field}` in its `{key}`, which is no field of it"
                )
            },
            Refusal::MalformedKindKey {
                key,
            } => {
                write!(
                    f,
                    "`{key}` is declared as a kind, and no fold of names makes a name of it"
                )
            },
            Refusal::RootCollision {
                kind,
            } => {
                write!(
                    f,
                    "`{kind}` is both a kind and a citation root, so `{kind}::x` is ambiguous"
                )
            },
            Refusal::ReservedName {
                kind,
            } => {
                write!(
                    f,
                    "`{kind}` is a reserved reference root, so no kind takes the name"
                )
            },
            Refusal::ShadowsType {
                kind,
            } => {
                write!(
                    f,
                    "`{kind}` is the name of a type of the fixed set, so no field could hold its rows"
                )
            },
            Refusal::ValueNamespaceTarget {
                kind,
                field,
                target,
            } => {
                write!(
                    f,
                    "`{kind}` declares its field `{field}` as rows of `{target}`, which declares `value_field`, so a reference into it renders text and no link"
                )
            },
            Refusal::Unreadable {
                place,
                why,
            } => write!(f, "{place}: not read: {why}"),
            Refusal::NotRows {
                name,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{name}` is no array of tables, so it holds no rows"
                )
            },
            Refusal::UndeclaredKind {
                kind,
                nearest,
                place,
            } => {
                match nearest {
                    Some(n) => {
                        write!(
                            f,
                            "{place}: no layer declares the kind `{kind}`; did you mean `{n}`?"
                        )
                    },
                    None => write!(f, "{place}: no layer declares the kind `{kind}`"),
                }
            },
            Refusal::MissingId {
                kind,
                place,
            } => write!(f, "{place}: a row of `{kind}` has no `id`"),
            Refusal::MalformedKey {
                kind,
                key,
                place,
            } => write!(f, "{place}: `{kind}::{key}`: `{key}` is no path of names"),
            Refusal::UndeclaredField {
                kind,
                key,
                field,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` writes `{field}`, which `{kind}` does not declare"
                )
            },
            Refusal::DuplicateField {
                kind,
                key,
                field,
                place,
            } => write!(f, "{place}: `{kind}::{key}` writes `{field}` twice"),
            Refusal::FoldedFieldWritten {
                kind,
                key,
                field,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` writes `{field}`, which its key folds into"
                )
            },
            Refusal::WrongType {
                kind,
                key,
                field,
                declared,
                written,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` holds `{written}` in its `{declared}` field `{field}`, which is no value of that type"
                )
            },
            Refusal::MissingField {
                kind,
                key,
                field,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` leaves out its required field `{field}`"
                )
            },
            Refusal::NotInSet {
                kind,
                key,
                field,
                value,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` holds `{value}` in `{field}`, which its closed set does not list"
                )
            },
            Refusal::OutOfBounds {
                kind,
                key,
                field,
                value,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` holds {value} in `{field}`, outside its `min` and `max`"
                )
            },
            Refusal::MalformedExpression {
                kind,
                key,
                field,
                why,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{kind}::{key}` holds an expression in `{field}` that does not parse: {why}"
                )
            },
            Refusal::DuplicateId {
                id,
                places,
            } => {
                write!(
                    f,
                    "`{}` is read more than once: {}",
                    id_text(id),
                    places_text(places)
                )
            },
            Refusal::IdIsABranch {
                id,
                of,
                places,
            } => {
                write!(
                    f,
                    "`{}` is a proper prefix of `{}`, so a selector past it has two readings: {}",
                    id_text(id),
                    id_text(of),
                    places_text(places)
                )
            },
            Refusal::UnfoldableId {
                id,
                readings,
                place,
            } => {
                write!(
                    f,
                    "{place}: `{}` folds into its kind's `path` fields {readings} ways, where one is owed",
                    id_text(id)
                )
            },
        }
    }
}

/// The first place a refusal names, where it names one.
impl Refusal {
    pub fn place(&self) -> Option<&Place> {
        match self {
            Refusal::Unreadable {
                place,
                ..
            }
            | Refusal::NotRows {
                place,
                ..
            }
            | Refusal::UndeclaredKind {
                place,
                ..
            }
            | Refusal::MissingId {
                place,
                ..
            }
            | Refusal::MalformedKey {
                place,
                ..
            }
            | Refusal::UndeclaredField {
                place,
                ..
            }
            | Refusal::DuplicateField {
                place,
                ..
            }
            | Refusal::FoldedFieldWritten {
                place,
                ..
            }
            | Refusal::WrongType {
                place,
                ..
            }
            | Refusal::MissingField {
                place,
                ..
            }
            | Refusal::NotInSet {
                place,
                ..
            }
            | Refusal::OutOfBounds {
                place,
                ..
            }
            | Refusal::MalformedExpression {
                place,
                ..
            }
            | Refusal::UnfoldableId {
                place,
                ..
            } => Some(place),
            Refusal::DuplicateId {
                places,
                ..
            }
            | Refusal::IdIsABranch {
                places,
                ..
            } => places.first(),
            _ => None,
        }
    }
}
