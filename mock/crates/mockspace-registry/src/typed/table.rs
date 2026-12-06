//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The carrier of table files, read through `tomlfuse-parse`.

use tomlfuse_parse::{Entry, Holds};

use super::carrier::{Capacity, Carried, Carrier, Lines, Place, RawRow};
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
        let lines = Lines::of(bytes);
        let read = with_toml(bytes, |root| {
            let mut out = Carried::default();
            for top in root.children() {
                let name = top.key().map(|k| text_of(k.name())).unwrap_or_default();
                if top.holds() != Holds::ArrayOfTables {
                    out.refusals.push(Refusal::NotRows {
                        name,
                        place: Place::new(path, line_at(&lines, &top)),
                    });
                    continue;
                }
                for table in top.children() {
                    out.rows.push(row_of(path, &lines, &name, table));
                }
            }
            out
        });
        read.unwrap_or_else(|(at, why)| {
            Carried {
                rows:     Vec::new(),
                refusals: vec![Refusal::Unreadable {
                    place: Place::new(path, lines.line_of(at)),
                    why,
                }],
            }
        })
    }
}

/// Where the value of each field stands in the bytes of a table file, by the line its row starts on
/// and the name of the field: the byte its row starts at, and the byte range of the written value,
/// quotes and a multi-line string included. Empty where the bytes are no table file.
///
/// The line of each row is counted in one pass over the rows in the order they stand, so a file is
/// counted once and no index of its lines is made beside the one its read made: the line of a byte
/// inside a row is its row's line and the line breaks between the two.
pub(crate) fn value_ranges(bytes: &[u8]) -> std::collections::BTreeMap<(u32, String), Placed> {
    let mut rows: Vec<(usize, Vec<(String, core::ops::Range<usize>)>)> = Vec::new();
    let _ = with_toml(bytes, |root| {
        for top in root
            .children()
            .filter(|t| t.holds() == Holds::ArrayOfTables)
        {
            for table in top.children() {
                let spans = table
                    .children()
                    .filter_map(|c| {
                        let name = c.key().map(|k| text_of(k.name())).unwrap_or_default();
                        c.value_span().map(|span| (name, span))
                    })
                    .collect();
                rows.push((start_of(&table), spans));
            }
        }
    });
    rows.sort_by_key(|(start, _)| *start);
    let mut out = std::collections::BTreeMap::new();
    let (mut counted, mut line) = (0usize, 1u32);
    for (start, spans) in rows {
        line += breaks(&bytes[counted .. start]);
        counted = start;
        for (name, value) in spans {
            out.entry((line, name)).or_insert(Placed {
                start,
                value,
            });
        }
    }
    out
}

/// Where a value of a row stands: the byte its row starts at and the bytes of the value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub(crate) start: usize,
    pub(crate) value: core::ops::Range<usize>,
}

/// The line breaks in `bytes`, as lines.
pub(crate) fn breaks(bytes: &[u8]) -> u32 {
    u32::try_from(bytes.iter().filter(|b| **b == b'\n').count()).unwrap_or(u32::MAX)
}

/// The byte an entry starts at.
fn start_of(e: &Entry<'_, '_>) -> usize {
    e.key_span()
        .or_else(|| e.value_span())
        .or_else(|| e.children().next().and_then(|c| c.key_span()))
        .map_or(0, |r| r.start)
}

/// The first line an entry is written on.
fn line_at(lines: &Lines, e: &Entry<'_, '_>) -> u32 {
    lines.line_of(start_of(e))
}

fn row_of(path: &str, lines: &Lines, kind: &str, table: Entry<'_, '_>) -> RawRow {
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
        place: Place::new(path, line_at(lines, &table)),
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
