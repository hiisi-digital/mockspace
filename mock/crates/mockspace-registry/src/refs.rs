//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// Strip the placeholder delimiters from a line, yielding each expression.
///
/// References in prose are written `{{ reg::vocab::xpbd }}`, in the same
/// placeholder vocabulary the rest of the template system uses. The braces are
/// not ceremony: they make a reference something the author states rather than
/// something the renderer guesses at from a pattern. Without them a project
/// with a root named `core` would silently link `core::mem::12`, and prose
/// about code would be rewritten by accident.
///
/// One syntax then covers everything: `{{ reg::ns::slug }}` for a row,
/// `{{ reg::ns::slug::field }}` for a field, `{{ reg::ns }}` for a whole
/// table, and `{{ root::path::line }}` for a file citation. What stands inside
/// the braces is read by [`crate::names`], [`crate::FileRef`] and
/// [`crate::operation`], which are `letkajenkka`'s parser, and not here.
///
/// Provenance fields in the data need no braces: the field is already declared
/// to hold references, so there is nothing to disambiguate.
pub fn placeholder_exprs(line: &str) -> Vec<(String, String)> {
    placeholder_spans(line)
        .into_iter()
        .map(|(span, inner)| (line[span].to_string(), inner.to_string()))
        .collect()
}

/// Each placeholder of `line` as the byte span of the whole placeholder, braces included, and the
/// expression inside it trimmed: what [`placeholder_exprs`] reads, with where each one stands, so a
/// rewrite edits that placeholder and no other text that happens to be spelled alike.
pub fn placeholder_spans(line: &str) -> Vec<(core::ops::Range<usize>, &str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(s) = line[from ..].find("{{").map(|s| from + s) {
        let Some(e) = line[s + 2 ..].find("}}").map(|e| s + 2 + e) else { break };
        let inner = line[s + 2 .. e].trim();
        if !inner.is_empty() {
            out.push((s .. e + 2, inner));
        }
        from = e + 2;
    }
    out
}

/// A relative path from `from` (a directory) to `to`, in forge-link form.
pub(crate) fn relative_from(from: &Path, to: &Path) -> String {
    let f: Vec<_> = from.components().collect();
    let t: Vec<_> = to.components().collect();
    let common = f.iter().zip(t.iter()).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_string(); f.len() - common];
    parts.extend(
        t[common ..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().to_string()),
    );
    if parts.is_empty() { ".".to_string() } else { parts.join("/") }
}
