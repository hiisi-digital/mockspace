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
/// expression inside. A line inside a fenced block is not read. In a document neither is a
/// placeholder inside a code span, which may run over the lines of one paragraph, nor one whose
/// opening braces have an escape before them.
pub(super) fn placeholders(text: &str, reading: Reading) -> Vec<(u32, String, String)> {
    let mut fences = mockspace_refnames::Fences::new();
    let prose: Vec<(u32, &str)> = text
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
            fences.prose(line).then_some((number, line))
        })
        .collect();
    let mut found = Vec::new();
    match reading {
        Reading::Template => {
            for (number, line) in prose {
                read_line(&mut found, number, line, reading);
            }
        },
        Reading::Document => {
            for paragraph in paragraphs(&prose) {
                let joined = paragraph
                    .iter()
                    .map(|(_, l)| *l)
                    .collect::<Vec<_>>()
                    .join("\n");
                if !joined.contains("{{") {
                    continue;
                }
                let blanked = without_code_spans(&joined);
                for ((number, _), line) in paragraph.iter().zip(blanked.split('\n')) {
                    read_line(&mut found, *number, line, reading);
                }
            }
        },
    }
    found
}

/// The placeholders of one line, numbered `number`, into `found`.
fn read_line(found: &mut Vec<(u32, String, String)>, number: u32, line: &str, reading: Reading) {
    if !line.contains("{{") {
        return;
    }
    for (span, expr) in crate::placeholder_spans(line) {
        if reading == Reading::Document && escaped(&line[.. span.start]) {
            continue;
        }
        found.push((number, line[span].to_string(), expr.to_string()));
    }
}

/// Whether the text before a placeholder ends in an escape: a backslash no other backslash
/// escapes, which is an odd run of them.
fn escaped(before: &str) -> bool {
    before.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

/// The runs of prose lines that stand together, each a paragraph: a blank line, a fence or the
/// lines inside one end a run.
fn paragraphs<'t>(prose: &[(u32, &'t str)]) -> Vec<Vec<(u32, &'t str)>> {
    let mut out: Vec<Vec<(u32, &'t str)>> = Vec::new();
    let mut last = None;
    for &(number, line) in prose {
        let blank = line.trim().is_empty();
        let follows = last.is_some_and(|l: u32| l.saturating_add(1) == number);
        match out.last_mut() {
            Some(run) if follows && !blank => run.push((number, line)),
            _ if blank => {},
            _ => out.push(vec![(number, line)]),
        }
        last = (!blank).then_some(number);
    }
    out
}

/// `text` with each code span blanked, as CommonMark reads one: a run of backticks closed by the
/// next run of the same length, a line break inside it kept so the lines stay where they were. A
/// run with no such close is no span and stays as it is.
fn without_code_spans(text: &str) -> Cow<'_, str> {
    if !text.contains('`') {
        return Cow::Borrowed(text);
    }
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'`' {
            let step = text[at ..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&text[at .. at + step]);
            at += step;
            continue;
        }
        let run = bytes[at ..].iter().take_while(|b| **b == b'`').count();
        match closing_run(&bytes[at + run ..], run) {
            Some(end) => {
                let span = &bytes[at .. at + run + end + run];
                out.extend(span.iter().map(|b| if *b == b'\n' { '\n' } else { ' ' }));
                at += run + end + run;
            },
            None => {
                out.push_str(&text[at .. at + run]);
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
