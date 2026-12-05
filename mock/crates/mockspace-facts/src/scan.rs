//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What is found in a string: names, references, citations and the markers a config lists.

use std::collections::BTreeMap;

/// A path a string cites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The path as written, without its closing punctuation and without a line.
    pub path: String,
    /// The `:<line>` or `:<line>-<line>` that follows it, without the colon.
    pub line: Option<String>,
}

fn is_name(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn is_path(b: u8) -> bool {
    is_name(b) || b == b'.' || b == b'/'
}

/// The names of `s`: its maximal runs of letters, digits, `_` and `-`.
pub fn name_tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|t| !t.is_empty())
}

/// The names of `s` when the whole of it is two names or more joined by `::`, else `None`.
#[must_use]
pub fn shape_segments(s: &str) -> Option<Vec<&str>> {
    if !s.contains("::") {
        return None;
    }
    let segs: Vec<&str> = s.split("::").collect();
    (segs.len() >= 2 && segs.iter().all(|g| !g.is_empty() && g.bytes().all(is_name)))
        .then_some(segs)
}

/// The paths in `s` that begin with one of `prefixes`: each runs from the prefix to the last
/// letter, digit, `_`, `.`, `/` or `-` that follows it unbroken, less a closing `.` or `,`. A
/// prefix counts only where no letter, digit, `_`, `-` or `/` stands before it.
#[must_use]
pub fn prefixed_paths(s: &str, prefixes: &[String]) -> Vec<Cited> {
    let b = s.as_bytes();
    let mut found: BTreeMap<usize, usize> = BTreeMap::new();
    for prefix in prefixes.iter().filter(|p| !p.is_empty()) {
        for (at, _) in s.match_indices(prefix.as_str()) {
            if at > 0 && (is_name(b[at - 1]) || b[at - 1] == b'/') {
                continue;
            }
            let mut end = at;
            while end < b.len() && is_path(b[end]) {
                end += 1;
            }
            while end > at + prefix.len() && matches!(b[end - 1], b'.' | b',') {
                end -= 1;
            }
            let entry = found.entry(at).or_insert(end);
            *entry = (*entry).max(end);
        }
    }
    found
        .into_iter()
        .map(|(at, end)| {
            let (line, _) = line_after(&s[end ..]);
            Cited {
                path: s[at .. end].to_string(),
                line,
            }
        })
        .collect()
}

/// `:<digits>` or `:<digits>-<digits>` at the start of `rest`: the line text and its length.
fn line_after(rest: &str) -> (Option<String>, usize) {
    let Some(body) = rest.strip_prefix(':') else { return (None, 0) };
    let digits = |t: &str| t.bytes().take_while(u8::is_ascii_digit).count();
    let first = digits(body);
    if first == 0 {
        return (None, 0);
    }
    let mut len = first;
    if body[len ..].starts_with('-') {
        let second = digits(&body[len + 1 ..]);
        if second > 0 {
            len += 1 + second;
        }
    }
    (Some(body[.. len].to_string()), 1 + len)
}

/// A whole value read as a path with an optional `:<line>` after it, or `None` where it is empty
/// or holds a space.
#[must_use]
pub fn whole_path(s: &str) -> Option<Cited> {
    let s = s.trim();
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    if let Some(at) = s.rfind(':') {
        let (line, used) = line_after(&s[at ..]);
        if line.is_some() && at + used == s.len() {
            return Some(Cited {
                path: s[.. at].to_string(),
                line,
            });
        }
    }
    Some(Cited {
        path: s.to_string(),
        line: None,
    })
}

/// The names that follow `marker` in `s`, where the marker opens `s` or follows a space or a
/// `;`.
#[must_use]
pub fn after_markers<'a>(s: &'a str, markers: &[String]) -> Vec<&'a str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    for marker in markers.iter().filter(|m| !m.is_empty()) {
        for (at, _) in s.match_indices(marker.as_str()) {
            if at > 0 && !matches!(b[at - 1], b' ' | b';' | b'\n' | b'\t') {
                continue;
            }
            let start = at + marker.len();
            let end =
                s[start ..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
            let name = &s[start .. end.map_or(s.len(), |e| start + e)];
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}
