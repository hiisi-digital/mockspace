//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The fields no kind declares and the renderer computes, named in one place.

/// A field the renderer computes for a row, which no kind declares. The resolver answers such a
/// field as no miss, and the renderer computes the value of each; both ask [`Computed::of`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Computed {
    /// The key of any row.
    Id,
    /// The full citation of a `reference` row.
    Citation,
}

impl Computed {
    /// Every computed field.
    pub const ALL: [Computed; 2] = [Computed::Id, Computed::Citation];

    /// The name the field is written under.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Computed::Id => "id",
            Computed::Citation => "citation",
        }
    }

    /// The one kind whose rows have the field, or none where every row has it.
    #[must_use]
    pub const fn kind(self) -> Option<&'static str> {
        match self {
            Computed::Id => None,
            Computed::Citation => Some("reference"),
        }
    }

    /// The computed field `field` names on a row of `kind`, when it names one.
    #[must_use]
    pub fn of(kind: &str, field: &str) -> Option<Computed> {
        Self::ALL
            .into_iter()
            .find(|c| c.name() == field && c.kind().is_none_or(|k| k == kind))
    }
}
