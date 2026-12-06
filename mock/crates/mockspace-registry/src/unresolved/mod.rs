//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! References to a row that answer nothing.
//!
//! Every answer is the resolver's, asked from the space the registry is of. This module reads what
//! is written, through the one reader of placeholders, decides which texts are references to a row
//! and turns each miss into a finding with its file and line; it looks no row up itself. Every
//! finding blocks every run.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::resolver::{Miss, Resolver};
use crate::typed::{Origin, fold_name};
use crate::{CRATE_ROOT, MIGRATION, REGISTRY_ROOT, RegistryFinding, TextView};

mod rows;
mod text;

pub(crate) use text::row_path;

#[cfg(test)]
mod placement_tests;
#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod tests;

/// The reader of the references to rows, over one resolver.
pub struct References<'r> {
    resolver: &'r Resolver<'r>,
    view:     &'r TextView,
    roots:    BTreeSet<String>,
    near:     crate::Nearest,
}

impl<'r> References<'r> {
    /// The reader over `resolver` and the text of its registry, `roots` the project's: a path whose
    /// first name is one is a citation by path, which this does not read.
    pub fn new(
        resolver: &'r Resolver<'r>,
        view: &'r TextView,
        roots: &BTreeMap<String, String>,
    ) -> Self {
        References {
            resolver,
            view,
            roots: folded_roots(roots),
            near: crate::Nearest::default(),
        }
    }

    /// The finding for each placeholder of `text`, the text of `file`, a template or a document,
    /// that answers nothing.
    pub fn in_text(&self, file: &Path, text: &str) -> Vec<RegistryFinding> {
        crate::placeholders(text)
            .into_iter()
            .filter_map(|p| {
                let miss = self.missed(p.expr)?;
                Some(finding(
                    file,
                    Some(p.line),
                    format!(
                        "{} does not resolve: {miss}.{}",
                        p.whole(text),
                        self.say(&miss)
                    ),
                ))
            })
            .collect()
    }

    /// Why `expr`, the inside of a placeholder, answers nothing, when it is a reference to a row
    /// that answers nothing or a text the standard refuses.
    fn missed(&self, expr: &str) -> Option<Miss> {
        match text::row_path(expr, &self.roots) {
            Some(path) => self.ask(&path),
            None => text::refused(expr).map(Miss::NotAnId),
        }
    }

    /// Why the id `path` answers nothing, when it does not. A field the renderer computes is no
    /// miss, and the resolver says which (`Miss::is_computed_field`).
    fn ask(&self, path: &str) -> Option<Miss> {
        match self.resolver.resolve(&Origin::Own, path) {
            Ok(_) => None,
            Err(miss) if miss.is_computed_field() => None,
            Err(miss) => Some(miss),
        }
    }

    /// What a finding adds to the miss: the closest row to a row that is not there, asked once for
    /// each kind and key of the run, or the migration of a text the standard refuses.
    fn say(&self, miss: &Miss) -> String {
        match miss {
            Miss::NotAnId(_) => {
                format!(
                    " A reference in the spelling before the letkajenkka standard is rewritten by \
                     `cargo mock migrate {MIGRATION}`."
                )
            },
            Miss::NoRow(id) => self.near(id),
            _ => String::new(),
        }
    }

    fn near(&self, id: &str) -> String {
        let Ok(names) = crate::names(id) else { return String::new() };
        let names = names.iter().skip_while(|n| **n == REGISTRY_ROOT);
        let names: Vec<&str> = names.copied().collect();
        match names.as_slice() {
            &[kind, key] => self.near.of(self.view, kind, key),
            _ => String::new(),
        }
    }
}

/// The finding of a miss. It blocks every run.
fn finding(file: &Path, line: Option<u32>, message: String) -> RegistryFinding {
    RegistryFinding {
        kind: "unresolved-reference",
        message,
        source: Some(file.to_path_buf()),
        line,
    }
}

/// The text of `file` on disk, where it can be read.
pub(crate) fn from_disk(file: &Path) -> Option<String> {
    std::fs::read_to_string(file).ok()
}

/// The roots of a project as every name is read, folded, and the root of the crates, which is a
/// root of every project.
pub(crate) fn folded_roots(roots: &BTreeMap<String, String>) -> BTreeSet<String> {
    let mut folded: BTreeSet<String> = roots.keys().map(|k| fold_name(k)).collect();
    folded.insert(CRATE_ROOT.to_string());
    folded
}

/// Whether the resolver reads `item`, an item of a `ref` or `ref[]` field: a link to a row, or a
/// path of two names whose first name, folded, is no root and no kind, which the resolver answers
/// as a miss. Any other item is a citation by path, which the citation reader reads. The one
/// answer of the reader of rows and of the check of provenance, so no item is skipped by both and
/// none is read by both.
pub(crate) fn read_by_the_resolver(
    item: &str,
    roots: &BTreeSet<String>,
    declared: &BTreeSet<&str>,
) -> bool {
    let Ok(names) = crate::names(item.trim()) else { return false };
    if crate::link_target(item, declared).is_some() {
        return true;
    }
    match names.as_slice() {
        &[first, _] => {
            let first = fold_name(first);
            !roots.contains(&first) && !declared.contains(first.as_str())
        },
        _ => false,
    }
}

/// Whether `expr`, the inside of a placeholder, is a reference to a row, which [`References`]
/// reads: a path of two names or more whose first is no root of `roots` and not `crates`, after the
/// postfix chain and the operation are taken off. A reader of what is left unread asks this, so a
/// reference is said once.
pub fn names_a_row(expr: &str, roots: &BTreeMap<String, String>) -> bool {
    text::row_path(expr, &folded_roots(roots)).is_some()
}

/// Whether [`References`] reports `expr`, the inside of a placeholder, from where it is written
/// when it answers nothing: a reference to a row, or a text the standard refuses. A scan of
/// rendered output asks this, so one fault is reported once.
pub fn read_from_its_source(expr: &str, roots: &BTreeMap<String, String>) -> bool {
    names_a_row(expr, roots) || text::refused(expr).is_some()
}
