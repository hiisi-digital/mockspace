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

/// A space as a message names it.
fn origin_text(origin: &super::row::Origin) -> String {
    match origin {
        super::row::Origin::Own => "the space the registry is of".to_string(),
        super::row::Origin::Named(n) => format!("the space read as `{n}`"),
    }
}

fn places_text(places: &[Place]) -> String {
    places
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a refusal says, naming everything it carries: its place first, where it has one, and every
/// other place it names after.
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.place() {
            Some(place) => write!(f, "{place}: {}", Detail(self)),
            None => write!(f, "{}", Detail(self)),
        }
    }
}

impl Refusal {
    /// What the refusal says without its first place, [`Refusal::place`], for a reader that shows
    /// that place apart from the text, as a finding does.
    pub fn detail(&self) -> String {
        Detail(self).to_string()
    }
}

/// A refusal's text with its first place left out.
struct Detail<'r>(&'r Refusal);

impl std::fmt::Display for Detail<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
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
                place: _,
                why,
            } => write!(f, "not read: {why}"),
            Refusal::NotRows {
                name,
                place: _,
            } => {
                write!(f, "`{name}` is no array of tables, so it holds no rows")
            },
            Refusal::UndeclaredKind {
                kind,
                nearest,
                place: _,
            } => {
                match nearest {
                    Some(n) => {
                        write!(
                            f,
                            "no layer declares the kind `{kind}`; did you mean `{n}`?"
                        )
                    },
                    None => write!(f, "no layer declares the kind `{kind}`"),
                }
            },
            Refusal::MissingId {
                kind,
                place: _,
            } => write!(f, "a row of `{kind}` has no `id`"),
            Refusal::MalformedKey {
                kind,
                key,
                place: _,
            } => write!(f, "`{kind}::{key}`: `{key}` is no path of names"),
            Refusal::UndeclaredField {
                kind,
                key,
                field,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` writes `{field}`, which `{kind}` does not declare"
                )
            },
            Refusal::DuplicateField {
                kind,
                key,
                field,
                place: _,
            } => write!(f, "`{kind}::{key}` writes `{field}` twice"),
            Refusal::FoldedFieldWritten {
                kind,
                key,
                field,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` writes `{field}`, which its key folds into"
                )
            },
            Refusal::WrongType {
                kind,
                key,
                field,
                declared,
                written,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` holds `{written}` in its `{declared}` field `{field}`, which is no value of that type"
                )
            },
            Refusal::MissingField {
                kind,
                key,
                field,
                place: _,
            } => {
                write!(f, "`{kind}::{key}` leaves out its required field `{field}`")
            },
            Refusal::NotInSet {
                kind,
                key,
                field,
                value,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` holds `{value}` in `{field}`, which its closed set does not list"
                )
            },
            Refusal::OutOfBounds {
                kind,
                key,
                field,
                value,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` holds {value} in `{field}`, outside its `min` and `max`"
                )
            },
            Refusal::MalformedExpression {
                kind,
                key,
                field,
                why,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` holds an expression in `{field}` that does not parse: {why}"
                )
            },
            Refusal::DuplicateId {
                id,
                places,
            } => {
                write!(
                    f,
                    "`{}` is read more than once, again at {}",
                    id_text(id),
                    places_text(places.get(1 ..).unwrap_or_default())
                )
            },
            Refusal::IdIsABranch {
                id,
                of,
                places,
            } => {
                write!(
                    f,
                    "`{}` is a proper prefix of `{}`, so a selector past it has two readings; also at {}",
                    id_text(id),
                    id_text(of),
                    places_text(places.get(1 ..).unwrap_or_default())
                )
            },
            Refusal::UnfoldableId {
                id,
                readings,
                place: _,
            } => {
                write!(
                    f,
                    "`{}` folds into its kind's `path` fields {readings} ways, where one is owed",
                    id_text(id)
                )
            },
            Refusal::UnnamedSpace {
                origin,
            } => {
                write!(
                    f,
                    "{} has no name a reference can give it",
                    origin_text(origin)
                )
            },
            Refusal::SpaceNamedLikeAKind {
                space,
            } => {
                write!(
                    f,
                    "the space `{space}` is named like a kind, so `{space}::x` reads two ways"
                )
            },
            Refusal::SpaceNamedLikeARoot {
                space,
            } => {
                write!(
                    f,
                    "the space `{space}` is named like a root, so `{space}::x` reads two ways"
                )
            },
            Refusal::SpaceNamedTwice {
                space,
                origins,
            } => {
                let all: Vec<String> = origins.iter().map(origin_text).collect();
                write!(
                    f,
                    "`{space}` names {} spaces: {}",
                    all.len(),
                    all.join(", ")
                )
            },
            Refusal::AnswerOfWrongType {
                kind,
                key,
                field,
                declared,
                answered,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` declares `{field}` as `{declared}`, and its expression answers {answered}"
                )
            },
            Refusal::UnresolvedExpression {
                kind,
                key,
                field,
                expr,
                why,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}` holds `{{{{ {expr} }}}}` in `{field}`, which answers nothing: {why}"
                )
            },
            Refusal::ExpressionCycle {
                kind,
                key,
                field,
                through,
                place: _,
            } => {
                write!(
                    f,
                    "`{kind}::{key}::{field}` answers through itself: {}",
                    through.join(", then ")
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
            }
            | Refusal::AnswerOfWrongType {
                place,
                ..
            }
            | Refusal::UnresolvedExpression {
                place,
                ..
            }
            | Refusal::ExpressionCycle {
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
