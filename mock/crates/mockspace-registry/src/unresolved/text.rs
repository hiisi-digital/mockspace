//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a text holds that may be a reference to a row.

use std::borrow::Cow;
use std::collections::BTreeSet;

use super::Reading;
use crate::typed::fold_name;
use crate::{CRATE_ROOT, REGISTRY_ROOT};

/// Each placeholder of `text` that may be read, as its line, whole with its braces, and the
/// expression inside. A line inside a fenced block is not read, and in a document neither is a
/// placeholder inside an inline code span.
pub(super) fn placeholders(text: &str, reading: Reading) -> Vec<(u32, String, String)> {
    let mut found = Vec::new();
    let mut fences = mockspace_refnames::Fences::new();
    for (index, line) in text.lines().enumerate() {
        if !fences.prose(line) || !line.contains("{{") {
            continue;
        }
        let line = match reading {
            Reading::Template => Cow::Borrowed(line),
            Reading::Document => without_code_spans(line),
        };
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        for (span, expr) in crate::placeholder_spans(&line) {
            // In a document a backslash before the opening braces leaves the placeholder as an
            // example.
            if reading == Reading::Document && line[.. span.start].ends_with('\\') {
                continue;
            }
            found.push((number, line[span].to_string(), expr.to_string()));
        }
    }
    found
}

/// `line` with each inline code span blanked, as CommonMark reads one: a run of backticks closed by
/// the next run of the same length. A run with no such close is no span and stays as it is.
fn without_code_spans(line: &str) -> Cow<'_, str> {
    if !line.contains('`') {
        return Cow::Borrowed(line);
    }
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'`' {
            let step = line[at ..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&line[at .. at + step]);
            at += step;
            continue;
        }
        let run = bytes[at ..].iter().take_while(|b| **b == b'`').count();
        match closing_run(&bytes[at + run ..], run) {
            Some(end) => {
                out.extend(core::iter::repeat_n(' ', run + end + run));
                at += run + end + run;
            },
            None => {
                out.push_str(&line[at .. at + run]);
                at += run;
            },
        }
    }
    Cow::Owned(out)
}

/// Where in `rest` a run of exactly `run` backticks starts, if one does.
fn closing_run(rest: &[u8], run: usize) -> Option<usize> {
    let mut at = 0;
    while at < rest.len() {
        if rest[at] != b'`' {
            at += 1;
            continue;
        }
        let here = rest[at ..].iter().take_while(|b| **b == b'`').count();
        if here == run {
            return Some(at);
        }
        at += here;
    }
    None
}

/// The id a placeholder's expression names, when it is a reference to a row: after a postfix chain
/// is taken off and `pathof`, `sourcesof` or `refsto` is unwrapped, a path of two names or more
/// whose first name, after an optional `reg`, is no root and not `crates`.
pub(super) fn row_path(expr: &str, roots: &BTreeSet<String>) -> Option<String> {
    let mut expr = expr.trim();
    let base;
    if let Some((without_chain, _)) = crate::resolve::split_methods(expr) {
        base = without_chain;
        expr = &base;
    }
    for operation in ["pathof", "sourcesof", "refsto"] {
        if let Some(inner) = crate::operation(expr, operation) {
            expr = inner;
            break;
        }
    }
    let names = crate::names(expr).ok()?;
    let names = match names.split_first() {
        Some((first, rest)) if *first == REGISTRY_ROOT => rest,
        _ => &names[..],
    };
    let first = names.first()?;
    if names.len() < 2 || *first == CRATE_ROOT || roots.contains(&fold_name(first)) {
        return None;
    }
    Some(names.join("::"))
}
