//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! References to a row that answer nothing.
//!
//! Every answer is the resolver's, asked from the space the registry is of. This module reads what
//! is written, decides which texts are references to a row and turns each miss into a finding with
//! its file and line; it looks no row up itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::resolver::{Miss, Resolver};
use crate::typed::{Origin, fold_name};
use crate::{CRATE_ROOT, GateScope, REGISTRY_ROOT, RegistryFinding, TextView};

mod rows;
mod text;

#[cfg(test)]
mod tests;

/// How a text is read: a template is rendered, so every placeholder in it is read; a document is
/// prose, in which a placeholder inside an inline code span is an example.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Template,
    Document,
}

/// The reader of the references to rows, over one resolver.
pub struct References<'r> {
    resolver: &'r Resolver<'r>,
    view:     &'r TextView,
    roots:    BTreeSet<String>,
}

impl<'r> References<'r> {
    /// The reader over `resolver` and the text of its registry, `roots` the project's: a path whose
    /// first name is one is a citation by path, which this does not read.
    pub fn new(
        resolver: &'r Resolver<'r>,
        view: &'r TextView,
        roots: &BTreeMap<String, String>,
    ) -> Self {
        let mut roots: BTreeSet<String> = roots.keys().map(|k| fold_name(k)).collect();
        roots.insert(CRATE_ROOT.to_string());
        References {
            resolver,
            view,
            roots,
        }
    }

    /// The finding for each reference to a row in `text`, the text of `file`, that answers nothing.
    pub fn in_text(&self, file: &Path, text: &str, reading: Reading) -> Vec<RegistryFinding> {
        text::placeholders(text, reading)
            .into_iter()
            .filter_map(|(line, whole, expr)| {
                let miss = self.missed(&expr)?;
                Some(finding(
                    file,
                    Some(line),
                    format!("{whole} does not resolve: {miss}.{}", self.near(&miss)),
                    scope(&miss, file, reading),
                ))
            })
            .collect()
    }

    /// Why `expr`, the inside of a placeholder, answers nothing, when it is a reference to a row
    /// and answers nothing.
    fn missed(&self, expr: &str) -> Option<Miss> {
        let path = text::row_path(expr, &self.roots)?;
        self.ask(&path)
    }

    /// Why the id `path` answers nothing, when it does not. `id`, and `citation` on the `reference`
    /// kind, are fields the renderer computes and are no miss.
    fn ask(&self, path: &str) -> Option<Miss> {
        match self.resolver.resolve(&Origin::Own, path) {
            Ok(_) => None,
            Err(Miss::NoField {
                ref field,
                ..
            }) if field == "id" || field == "citation" => None,
            Err(miss) => Some(miss),
        }
    }

    /// The closest row to a row that is not there, as a sentence, when one is close enough.
    fn near(&self, miss: &Miss) -> String {
        let Miss::NoRow(id) = miss else { return String::new() };
        let Ok(names) = crate::names(id) else { return String::new() };
        let names = names.iter().skip_while(|n| **n == REGISTRY_ROOT);
        let names: Vec<&str> = names.copied().collect();
        match names.as_slice() {
            &[kind, key] => crate::nearest(self.view, kind, key),
            _ => String::new(),
        }
    }
}

/// The finding of a miss, blocking the runs `gate` says.
fn finding(file: &Path, line: Option<u32>, message: String, gate: GateScope) -> RegistryFinding {
    RegistryFinding {
        kind: "unresolved-reference",
        message,
        source: Some(file.to_path_buf()),
        line,
        gate,
    }
}

/// Which runs a miss blocks. A row that is not there may be retired on purpose, before the last
/// reference to it is gone, so it blocks the run that changes the file holding the reference. A
/// first name that is no space and no kind, or an id the standard refuses, is a defect of what
/// holds it, and blocks every run when it stands in a `ref` item or a template, which were held
/// to it before. A document, and a placeholder in a field, which may quote text written in another
/// project, were held to nothing before, so every miss in one blocks only the run that changes
/// it.
fn scope(miss: &Miss, file: &Path, reading: Reading) -> GateScope {
    match (reading, miss) {
        (
            Reading::Template,
            Miss::NothingNamed(_)
            | Miss::NotAnId(_)
            | Miss::CrossesSpaces {
                ..
            },
        ) => GateScope::Always,
        _ => GateScope::WhenChanged(file.to_path_buf()),
    }
}

/// Whether `expr`, the inside of a placeholder, is a reference to a row, which [`References`]
/// reads: a path of two names or more whose first is no root of `roots` and not `crates`, after the
/// postfix chain and the operation are taken off. A reader of what is left unread asks this, so a
/// reference is said once.
pub fn names_a_row(expr: &str, roots: &BTreeMap<String, String>) -> bool {
    let mut folded: BTreeSet<String> = roots.keys().map(|k| fold_name(k)).collect();
    folded.insert(CRATE_ROOT.to_string());
    text::row_path(expr, &folded).is_some()
}
