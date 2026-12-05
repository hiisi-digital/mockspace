//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One vocabulary of what the declarations and the registry refuse.

use super::carrier::Place;
use super::row::{Origin, RowId};

/// A refusal, carrying everything it names. [`Refusal::kind`] is the finding kind it reports as.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// A layer whose text does not read as a declaration, or a fold the merge rule answers in a
    /// way a declaration cannot take.
    DeclarationUnread {
        layer: String,
        why:   String,
    },
    /// A key no declaration type takes, passed over.
    UnknownKey {
        layer: String,
        kind:  String,
        field: Option<String>,
        key:   String,
    },
    /// Two declarations of one key in one layer.
    DuplicateKindKey {
        layer: String,
        key:   String,
    },
    /// A bound on a field that is no integer or list of integers, or `min` above `max`.
    MisplacedBound {
        kind:  String,
        field: String,
        why:   String,
    },
    /// A listed value no value of the field's type holds.
    UnfitValue {
        kind:  String,
        field: String,
        ty:    String,
        value: String,
    },
    /// A type that is neither one of the fixed set nor a declared kind.
    UnknownType {
        kind:  String,
        field: String,
        ty:    String,
    },
    /// A field with no `type` in any layer.
    FieldWithoutType {
        kind:  String,
        field: String,
    },
    /// A field named `id`, which every carrier spells as the key.
    ReservedField {
        kind:  String,
        field: String,
    },
    /// A name in `path` that is no field holding one row.
    UnfitPathField {
        kind:  String,
        field: String,
    },
    /// A `value_field` or a `group_by` naming no field of its kind.
    UnfitNamedField {
        kind:  String,
        key:   String,
        field: String,
    },
    /// A kind's key the fold of names makes no name of.
    MalformedKindKey {
        key: String,
    },
    /// A kind whose name is also a citation root.
    RootCollision {
        kind: String,
    },
    /// A kind whose name is a reserved root.
    ReservedName {
        kind: String,
    },
    /// A kind whose name is a type of the fixed set.
    ShadowsType {
        kind: String,
    },
    /// A field holding rows of a kind that declares `value_field`.
    ValueNamespaceTarget {
        kind:   String,
        field:  String,
        target: String,
    },
    /// A file a carrier cannot read as its form, with the reason.
    Unreadable {
        place: Place,
        why:   String,
    },
    /// A top-level key of a table file that is no array of tables.
    NotRows {
        name:  String,
        place: Place,
    },
    /// A row of a kind no layer declares, with the declared kind nearest it.
    UndeclaredKind {
        kind:    String,
        nearest: Option<String>,
        place:   Place,
    },
    /// A row with no key.
    MissingId {
        kind:  String,
        place: Place,
    },
    /// A key that is no path of names.
    MalformedKey {
        kind:  String,
        key:   String,
        place: Place,
    },
    /// A field the kind does not declare.
    UndeclaredField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    /// A field written twice on one row.
    DuplicateField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    /// A field the kind folds from the key, written on the row.
    FoldedFieldWritten {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    /// A value of another type than the field declares, as written.
    WrongType {
        kind:     String,
        key:      String,
        field:    String,
        declared: String,
        written:  String,
        place:    Place,
    },
    /// A required field left out.
    MissingField {
        kind:  String,
        key:   String,
        field: String,
        place: Place,
    },
    /// A value outside the field's closed set.
    NotInSet {
        kind:  String,
        key:   String,
        field: String,
        value: String,
        place: Place,
    },
    /// An integer outside the field's `min` and `max`.
    OutOfBounds {
        kind:  String,
        key:   String,
        field: String,
        value: i64,
        place: Place,
    },
    /// A whole value in braces whose inside does not parse, with the reason.
    MalformedExpression {
        kind:  String,
        key:   String,
        field: String,
        why:   String,
        place: Place,
    },
    /// One id read more than once, with every place.
    DuplicateId {
        id:     RowId,
        places: Vec<Place>,
    },
    /// A key that is a proper prefix of another of its kind, with the places of both.
    IdIsABranch {
        id:     RowId,
        of:     RowId,
        places: Vec<Place>,
    },
    /// A key with no single fold into its kind's `path` fields, with how many it has.
    UnfoldableId {
        id:       RowId,
        readings: usize,
        place:    Place,
    },
    /// A space with no name, or one the fold makes no name of.
    UnnamedSpace {
        origin: Origin,
    },
    /// A space named like a kind, so a reference's first name would read two ways.
    SpaceNamedLikeAKind {
        space: String,
    },
    /// A space named like a citation root.
    SpaceNamedLikeARoot {
        space: String,
    },
    /// Two spaces or more under one name, every one of them.
    SpaceNamedTwice {
        space:   String,
        origins: Vec<Origin>,
    },
    /// An expression whose answer is not of its field's type, naming both.
    AnswerOfWrongType {
        kind:     String,
        key:      String,
        field:    String,
        declared: String,
        answered: String,
        place:    Place,
    },
    /// An expression that answers nothing, and why.
    UnresolvedExpression {
        kind:  String,
        key:   String,
        field: String,
        expr:  String,
        why:   String,
        place: Place,
    },
    /// A field whose answer leads back to itself, with the fields on the way.
    ExpressionCycle {
        kind:    String,
        key:     String,
        field:   String,
        through: Vec<String>,
        place:   Place,
    },
}

impl Refusal {
    /// The finding kind a refusal is reported as.
    pub const fn kind(&self) -> &'static str {
        match self {
            Refusal::DeclarationUnread {
                ..
            } => "unread-declaration",
            Refusal::UnknownKey {
                ..
            } => "unknown-config-key",
            Refusal::DuplicateKindKey {
                ..
            } => "duplicate-namespace-key",
            Refusal::MisplacedBound {
                ..
            } => "misplaced-field-bound",
            Refusal::UnfitValue {
                ..
            } => "unfit-field-value",
            Refusal::UnknownType {
                ..
            } => "unknown-field-type",
            Refusal::FieldWithoutType {
                ..
            } => "field-without-type",
            Refusal::ReservedField {
                ..
            } => "reserved-field",
            Refusal::UnfitPathField {
                ..
            } => "unfit-path-field",
            Refusal::UnfitNamedField {
                ..
            } => "unfit-named-field",
            Refusal::MalformedKindKey {
                ..
            } => "malformed-namespace-key",
            Refusal::RootCollision {
                ..
            } => "namespace-root-collision",
            Refusal::ReservedName {
                ..
            } => "namespace-reserved-name",
            Refusal::ShadowsType {
                ..
            } => "namespace-shadows-type",
            Refusal::ValueNamespaceTarget {
                ..
            } => "row-reference-to-a-value-namespace",
            Refusal::Unreadable {
                ..
            } => "unreadable-source",
            Refusal::NotRows {
                ..
            } => "not-rows",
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
            Refusal::UnnamedSpace {
                ..
            } => "unnamed-space",
            Refusal::SpaceNamedLikeAKind {
                ..
            } => "space-named-like-a-kind",
            Refusal::SpaceNamedLikeARoot {
                ..
            } => "space-named-like-a-root",
            Refusal::SpaceNamedTwice {
                ..
            } => "space-named-twice",
            Refusal::AnswerOfWrongType {
                ..
            } => "answer-of-wrong-type",
            Refusal::UnresolvedExpression {
                ..
            } => "unresolved-expression",
            Refusal::ExpressionCycle {
                ..
            } => "expression-cycle",
        }
    }
}
