//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The references the rows themselves hold.

use std::path::Path;

use super::{Reading, References, finding};
use crate::typed::fold_name;
use crate::{Kinds, RegistryFinding, TextRow};

impl References<'_> {
    /// The finding for each reference to a row that answers nothing in the rows of the registry: a
    /// key in a field typed as a kind, an item of a `ref` or `ref[]` field, and a placeholder in
    /// any field. A value that is no slug is `malformed-row-reference` and is not asked.
    pub fn in_rows(&self, kinds: &Kinds) -> Vec<RegistryFinding> {
        let typed = crate::row_reference_fields(kinds);
        let linking = crate::reference_fields(kinds);
        let declared = crate::namespace_keys(kinds);
        let none = Vec::new();
        let mut out = Vec::new();
        for row in self.view.rows() {
            for (field, target) in typed.get(&row.kind).unwrap_or(&none) {
                for key in items(row, field).filter(|k| crate::is_valid_slug(k)) {
                    self.miss_in(&mut out, row, field, &format!("{target}::{key}"));
                }
            }
            for field in linking.get(&row.kind).unwrap_or(&Vec::new()) {
                for item in items(row, field) {
                    let Ok(names) = crate::names(item) else { continue };
                    let is_link = crate::link_target(item, &declared).is_some();
                    let unnamed = names.len() == 2
                        && !self.roots.contains(&fold_name(names[0]))
                        && !declared.contains(fold_name(names[0]).as_str());
                    if is_link || unnamed {
                        self.miss_in(&mut out, row, field, item);
                    }
                }
            }
            for (field, value) in &row.fields {
                for (_, whole, expr) in super::text::placeholders(value, Reading::Template) {
                    let Some(miss) = self.missed(&expr) else { continue };
                    // A placeholder in a field was read by nothing before, and a field may quote text written
                    // in another project, so it is held as a document is.
                    out.push(self.in_row(row, field, &whole, &miss, Reading::Document));
                }
            }
        }
        out
    }

    fn miss_in(&self, out: &mut Vec<RegistryFinding>, row: &TextRow, field: &str, path: &str) {
        if let Some(miss) = self.ask(path) {
            out.push(self.in_row(row, field, &format!("`{path}`"), &miss, Reading::Template));
        }
    }

    fn in_row(
        &self,
        row: &TextRow,
        field: &str,
        what: &str,
        miss: &crate::resolver::Miss,
        reading: Reading,
    ) -> RegistryFinding {
        finding(
            Path::new(&row.source),
            Some(row.line),
            format!(
                "{}: field `{field}` holds {what}, which does not resolve: {miss}.{}",
                row.qualified(),
                self.near(miss)
            ),
            super::scope(miss, &row.source, reading),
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
