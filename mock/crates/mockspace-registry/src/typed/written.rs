//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every string a table file writes, where it stands, for a tool that rewrites strings in place.

use std::ops::Range;

use tomlfuse_parse::{Entry, Holds, Scalar};

use super::raw::{text_of, with_toml};

/// One string a table file writes: the top-level key it sits under, the keys from there down to
/// it, the span of the string as written, quotes included, and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenString {
    pub top:   String,
    pub path:  Vec<String>,
    pub span:  Range<usize>,
    pub value: String,
}

/// Every string of `text`, read through the reader of every row, in the order the text has them;
/// the parser's refusal, with its line, where it does not parse.
pub fn strings_written(text: &str) -> Result<Vec<WrittenString>, String> {
    let mut out = Vec::new();
    with_toml(text.as_bytes(), |root| {
        for top in root.children() {
            let name = top.key().map(|k| text_of(k.name())).unwrap_or_default();
            walk(&name, &mut Vec::new(), top, &mut out);
        }
    })
    .map_err(|(at, why)| {
        let line = text[.. at.min(text.len())].matches('\n').count() + 1;
        format!("line {line}: {why}")
    })?;
    Ok(out)
}

fn walk(top: &str, path: &mut Vec<String>, e: Entry<'_, '_>, out: &mut Vec<WrittenString>) {
    match e.holds() {
        Holds::Scalar => {
            if let (Some(Scalar::String(s)), Some(span)) = (e.scalar(), e.value_span()) {
                out.push(WrittenString {
                    top: top.to_string(),
                    path: path.clone(),
                    span,
                    value: text_of(s),
                });
            }
        },
        Holds::Array | Holds::ArrayOfTables => {
            for item in e.children() {
                walk(top, path, item, out);
            }
        },
        Holds::Table | Holds::InlineTable => {
            for c in e.children() {
                path.push(c.key().map(|k| text_of(k.name())).unwrap_or_default());
                walk(top, path, c, out);
                path.pop();
            }
        },
    }
}

#[cfg(test)]
#[path = "written_tests.rs"]
mod tests;
