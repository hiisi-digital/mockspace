//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// The reserved root naming the registry itself rather than a file tree.
pub const REGISTRY_ROOT: &str = "reg";

/// The reserved root naming a crate in this workspace.
///
/// `crates::mechanism` refers to a crate and resolves to a link to its
/// generated document. Distinct from a file citation, which needs a line and
/// therefore at least three segments.
///
/// The project's crate prefix is stable, so both the short name and the full
/// directory name resolve: `crates::mechanism` and
/// `crates::widget_mechanism` are the same crate. Writing the short
/// form everywhere keeps a rename of the prefix from touching every reference.
pub const CRATE_ROOT: &str = "crates";

/// Whether a field's values are for readers or only for the project itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldVisibility {
    /// Rendered as a column, like any other field.
    #[default]
    Public,
    /// Never rendered, and a reference to it is an error rather than a leak.
    ///
    /// Some fields exist to tie a row back to something the reader cannot
    /// open: an identifier from a superseded corpus, a note addressed to the
    /// project rather than to anyone reading the result. Rendering those is
    /// noise at best. Marking the field internal keeps it validated, keeps it
    /// greppable in the source, and keeps it out of the document.
    ///
    /// A reference to an internal field is reported rather than resolved,
    /// because a guarantee with a documented way around it is not one.
    Internal,
}

/// Whether a slug is well formed: one name under the letkajenkka standard, snake_case and starting
/// with a letter.
///
/// Constrained so a slug reads identically everywhere it appears: in the data,
/// in a reference inside prose, and in a generated anchor. A slug allowed to
/// carry case or punctuation would need normalising at each of those, and the
/// three normalisations would eventually disagree.
pub fn is_valid_slug(s: &str) -> bool {
    matches!(crate::names(s).as_deref(), Ok(&[one]) if one == s)
}

/// Names slot zero already means, which a kind therefore cannot take.
///
/// `mock` and `live` are the builtin file roots; a project's own roots are
/// checked separately, since those it can rename.
pub const RESERVED_ROOTS: &[&str] = &["reg", "crates", "mock", "live"];

/// The fields of each kind that hold citations, `ref` or `ref[]`, by kind name.
///
/// A type says what a field is, so a project may call its reference-bearing
/// fields whatever its subject calls them, and may have more than one.
pub fn reference_fields(kinds: &Kinds) -> BTreeMap<String, Vec<String>> {
    kinds
        .iter()
        .map(|k| {
            (
                k.name.clone(),
                k.fields
                    .iter()
                    .filter(|f| f.ty.scalar == Scalar::Ref)
                    .map(|f| f.name.clone())
                    .collect(),
            )
        })
        .collect()
}

/// Roots every project gets without declaring them.
///
/// `reg` is the registry itself. `mock` is the mock directory, which is where
/// a project's own design documents live, so `mock::design::12` works
/// everywhere without configuration. Deeper paths need no extra root because
/// the path may have any number of segments: `mock::crates::numeric::design::12`
/// resolves the same way.
///
/// Anything project-specific is declared rather than baked. Not every project
/// has a corpus it indexes, so a root named `seed` belongs in that project's
/// configuration and not in the tool.
pub fn builtin_roots(mock_dir_rel: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert("mock".to_string(), mock_dir_rel.to_string());
    // The repository itself. Some documents exist only on the shipping side
    // even where source mirrors the design workspace: a public API note, a
    // changelog, a readme that ships. Those have no `mock` path to cite.
    m.insert("live".to_string(), ".".to_string());
    m
}
