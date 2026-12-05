//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The references the rows themselves hold.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Reading, References, finding, read_by_the_resolver};
use crate::{Kinds, RegistryFinding, TextRow};

/// A file rows were read from: its text, and where each field of each row stands in it.
struct Placed {
    text:   String,
    ranges: BTreeMap<(u32, String), core::ops::Range<usize>>,
}

/// The files rows were read from, each asked for once and read once.
struct Texts<'f, F: Fn(&Path) -> Option<String>> {
    read: &'f F,
    kept: BTreeMap<PathBuf, Option<Placed>>,
}

impl<F: Fn(&Path) -> Option<String>> Texts<'_, F> {
    fn of(&mut self, file: &Path) -> Option<&Placed> {
        self.kept
            .entry(file.to_path_buf())
            .or_insert_with(|| {
                (self.read)(file).map(|text| {
                    let ranges = crate::typed::value_ranges(text.as_bytes());
                    Placed {
                        text,
                        ranges,
                    }
                })
            })
            .as_ref()
    }

    /// The line of `file` the `nth` placeholder written as `whole` in the value of `field` of the
    /// row that starts on `row_line` stands on, counted in a multi-line string. The row's own line
    /// where the text of the file is not to be had or does not hold it.
    fn line_of(&mut self, row: &TextRow, field: &str, whole: &str, nth: usize) -> u32 {
        let Some(placed) = self.of(&row.source) else { return row.line };
        let Some(value) = placed.ranges.get(&(row.line, field.to_string())) else {
            return row.line;
        };
        let held = &placed.text[value.clone()];
        let at = held.match_indices(whole).nth(nth).map_or(0, |(at, _)| at);
        crate::typed::line_of(placed.text.as_bytes(), value.start + at)
    }
}

impl References<'_> {
    /// The finding for each reference to a row that answers nothing in the rows of the registry: a
    /// key in a field typed as a kind, an item of a `ref` or `ref[]` field, and a placeholder in
    /// any field. A value that is no slug is `malformed-row-reference` and is not asked.
    ///
    /// `texts` gives the text of a file a row was read from, to name the line a placeholder in a
    /// field stands on; where it gives none, the finding names the row's first line.
    pub fn in_rows(
        &self,
        kinds: &Kinds,
        texts: &impl Fn(&Path) -> Option<String>,
    ) -> Vec<RegistryFinding> {
        let typed = crate::row_reference_fields(kinds);
        let linking = crate::reference_fields(kinds);
        let declared = crate::namespace_keys(kinds);
        let none = Vec::new();
        let mut files = Texts {
            read: texts,
            kept: BTreeMap::new(),
        };
        let mut out = Vec::new();
        for row in self.view.rows() {
            for (field, target) in typed.get(&row.kind).unwrap_or(&none) {
                for key in items(row, field).filter(|k| crate::is_valid_slug(k)) {
                    self.miss_in(&mut out, row, field, "", &format!("{target}::{key}"));
                }
            }
            for field in linking.get(&row.kind).unwrap_or(&Vec::new()) {
                for item in items(row, field) {
                    if read_by_the_resolver(item, &self.roots, &declared) {
                        self.miss_in(&mut out, row, field, "the item ", item);
                    }
                }
            }
            for (field, value) in &row.fields {
                let mut seen: BTreeMap<String, usize> = BTreeMap::new();
                for (_, whole, expr) in super::text::placeholders(value, Reading::Template) {
                    let nth = seen.entry(whole.clone()).or_default();
                    let at = *nth;
                    *nth += 1;
                    let Some(miss) = self.missed(&expr) else { continue };
                    let line = files.line_of(row, field, &whole, at);
                    out.push(self.in_row(row, line, field, &whole, &miss));
                }
            }
        }
        out
    }

    /// The finding for `path` read from `field` of `row`, when it answers nothing; `how` says what
    /// the field holds it as, an item of a list or a key of the kind the field is typed as.
    fn miss_in(
        &self,
        out: &mut Vec<RegistryFinding>,
        row: &TextRow,
        field: &str,
        how: &str,
        path: &str,
    ) {
        if let Some(miss) = self.ask(path) {
            out.push(self.in_row(row, row.line, field, &format!("{how}`{path}`"), &miss));
        }
    }

    fn in_row(
        &self,
        row: &TextRow,
        line: u32,
        field: &str,
        what: &str,
        miss: &crate::resolver::Miss,
    ) -> RegistryFinding {
        finding(
            Path::new(&row.source),
            Some(line),
            format!(
                "{}: field `{field}` holds {what}, which does not resolve: {miss}.{}",
                row.qualified(),
                self.near(miss)
            ),
        )
    }
}

/// The items of a reference field of `row`, each trimmed, without the empty list and without an
/// item that is itself a placeholder, which is read as one.
fn items<'a>(row: &'a TextRow, field: &str) -> impl Iterator<Item = &'a str> {
    row.fields
        .get(field)
        .filter(|raw| !raw.trim().is_empty())
        .into_iter()
        .flat_map(|raw| raw.split(", ").map(str::trim))
        .filter(|item| !item.starts_with("{{"))
}
