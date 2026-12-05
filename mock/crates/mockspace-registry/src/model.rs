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

/// One row.
#[derive(Debug, Clone)]
pub struct RegistryRow {
    /// The slug, unique within its namespace.
    pub slug:      String,
    pub namespace: String,
    /// Where it was declared, so an error can point at a file.
    pub source:    PathBuf,
    pub fields:    BTreeMap<String, String>,
}

impl RegistryRow {
    /// `namespace::slug`, the form a reference selects and a page anchors.
    pub fn qualified(&self) -> String {
        format!("{}::{}", self.namespace, self.slug)
    }

    /// The anchor for this row on its namespace page.
    pub fn anchor(&self) -> String {
        self.slug.replace('_', "-")
    }
}

/// A field whose value the file wrote as a TOML date or time rather than a string.
///
/// The loader stores every value as text, so `when = 2026-10-28` and
/// `when = "2026-10-28"` load alike. Taplo reads a TOML date as a string too, so the
/// generated schema cannot tell them apart either, and the loader is the one place the
/// difference is still visible.
#[derive(Debug, Clone)]
pub struct UnquotedTime {
    /// `namespace::slug` of the row.
    pub row:    String,
    pub field:  String,
    /// The value as the file wrote it.
    pub text:   String,
    pub source: PathBuf,
}

/// Every row the project declares, indexed for lookup.
#[derive(Debug, Default)]
pub struct Registry {
    /// Keyed by `namespace::slug`.
    pub rows:           BTreeMap<String, RegistryRow>,
    pub by_namespace:   BTreeMap<String, Vec<String>>,
    /// Slugs declared twice within one namespace, with every declaring file.
    /// An error rather than a warning: two rows for one identifier means a
    /// reference cannot be resolved. No per-file schema can catch it, because
    /// each file is valid on its own.
    pub duplicates:     BTreeMap<String, Vec<PathBuf>>,
    /// Every `.toml` the loader opened under `registry/`, in the order it
    /// found them.
    ///
    /// **Populated by `load_registry_in_dir` and empty on every derived view.** The
    /// resolved whole-registry view carries it forward; the per-row view built
    /// during resolution leaves it empty, because cloning it per row was the
    /// quadratic cost that view exists to avoid. So an empty value means "not a
    /// loaded registry", never "a registry with no files".
    ///
    /// It is the list of files the loader *found and attempted*, assigned
    /// before the read loop. A file that fails `read_to_string` is listed and
    /// contributed nothing, which is the honest shape for a coverage check:
    /// the file is there and its rows are not.
    ///
    /// Recorded so that a caller asking "which files did this cover" gets the
    /// loader's own answer instead of walking the tree again. A second walk is
    /// a second implementation of the same decision, and the two drift: the
    /// loader recurses to unbounded depth and takes a row's namespace from the
    /// array-of-tables key, so any model built from path shape disagrees with
    /// it on a nested file and on a file whose name does not match its rows.
    pub files_read:     Vec<PathBuf>,
    /// Every value a file wrote as a TOML date or time. Populated by `load_registry_in_dir`,
    /// carried to the resolved view, and empty on the per-row view for the reason
    /// `files_read` is.
    pub unquoted_times: Vec<UnquotedTime>,
}

impl Registry {
    pub fn get(&self, qualified: &str) -> Option<&RegistryRow> {
        self.rows.get(qualified)
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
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
