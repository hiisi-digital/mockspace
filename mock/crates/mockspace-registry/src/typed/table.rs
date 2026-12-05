//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The carrier of table files, read through `tomlfuse-parse`.

use tomlfuse_parse::{Entry, Holds};

use super::carrier::{Capacity, Carried, Carrier, Place, RawRow, line_of};
use super::raw::{raw_of, text_of, with_toml};
use super::refusal::Refusal;

/// Table files: every top-level key an array of tables named for its kind, each table a row whose
/// key is its `id`. A top-level key that is no array of tables is refused as `not-rows`, by name.
pub struct Table;

impl Carrier for Table {
    fn form(&self) -> &'static str {
        "table file"
    }

    fn capacity(&self) -> Capacity {
        Capacity::Many
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        let read = with_toml(bytes, |root| {
            let mut out = Carried::default();
            for top in root.children() {
                let name = top.key().map(|k| text_of(k.name())).unwrap_or_default();
                if top.holds() != Holds::ArrayOfTables {
                    out.refusals.push(Refusal::NotRows {
                        name,
                        place: Place::new(path, line_at(bytes, &top)),
                    });
                    continue;
                }
                for table in top.children() {
                    out.rows.push(row_of(path, bytes, &name, table));
                }
            }
            out
        });
        read.unwrap_or_else(|(at, why)| {
            Carried {
                rows:     Vec::new(),
                refusals: vec![Refusal::Unreadable {
                    place: Place::new(path, line_of(bytes, at)),
                    why,
                }],
            }
        })
    }
}

/// Where the value of each field stands in the bytes of a table file, by the line its row starts on
/// and the name of the field: the byte range of the written value, quotes and a multi-line string
/// included. Empty where the bytes are no table file.
pub(crate) fn value_ranges(
    bytes: &[u8],
) -> std::collections::BTreeMap<(u32, String), core::ops::Range<usize>> {
    let mut out = std::collections::BTreeMap::new();
    let _ = with_toml(bytes, |root| {
        for top in root
            .children()
            .filter(|t| t.holds() == Holds::ArrayOfTables)
        {
            for table in top.children() {
                let row_line = line_at(bytes, &table);
                for c in table.children() {
                    let name = c.key().map(|k| text_of(k.name())).unwrap_or_default();
                    if let Some(span) = c.value_span() {
                        out.entry((row_line, name)).or_insert(span);
                    }
                }
            }
        }
    });
    out
}

/// The first line an entry is written on.
fn line_at(bytes: &[u8], e: &Entry<'_, '_>) -> u32 {
    let at = e
        .key_span()
        .or_else(|| e.value_span())
        .or_else(|| e.children().next().and_then(|c| c.key_span()))
        .map_or(0, |r| r.start);
    line_of(bytes, at)
}

fn row_of(path: &str, bytes: &[u8], kind: &str, table: Entry<'_, '_>) -> RawRow {
    let mut id = None;
    let mut fields = Vec::new();
    for c in table.children() {
        let k = c.key().map(|k| text_of(k.name())).unwrap_or_default();
        if k == "id" && id.is_none() {
            id = Some(raw_of(c));
        } else {
            fields.push((k, raw_of(c)));
        }
    }
    RawRow {
        kind: kind.to_string(),
        id,
        fields,
        place: Place::new(path, line_at(bytes, &table)),
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
