//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one reader of the placeholders of a text, and of what it leaves unread.
//!
//! The renderer and every gate read a text through [`placeholders`], so what one writes the other
//! has checked. Three things are left unread and nothing else: a fenced block whose opening fence
//! stands at the left margin, a code span that opens and closes on one line, and a placeholder
//! whose opening braces follow an escape. The reading is the least that can be on purpose: what
//! it leaves unread too little costs the author of an example an escape, and what it left unread
//! too much would let a reference that answers nothing through.

use core::ops::Range;

/// One placeholder a text holds where it is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placeholder<'t> {
    /// The line of the text it stands on, from one.
    pub line: u32,
    /// Its bytes in the text, braces included.
    pub span: Range<usize>,
    /// The expression inside its braces, trimmed.
    pub expr: &'t str,
}

impl<'t> Placeholder<'t> {
    /// The placeholder as written, braces included.
    #[must_use]
    pub fn whole<'s>(&self, text: &'s str) -> &'s str {
        &text[self.span.clone()]
    }
}

/// Every placeholder of `text` that is read, in the order they stand.
///
/// Left unread: the lines of a fenced block whose opening fence of three or more backticks or
/// tildes stands at the left margin, from it to the line that closes it, a line of the same
/// character at least as long, indented at most three spaces, with nothing after it but blanks; a
/// fence with no such line opens nothing. A byte order mark before the first line is no
/// indentation. On any other line, a code span, a run of backticks closed by the next run of the
/// same length on that line, a run after an escape opening none; and a placeholder whose opening
/// braces follow an escape, an odd run of backslashes.
///
/// A run a line leaves open may open a span that closes on a later line, and a run there would then
/// close it rather than open one: a line after one that left a run open, up to the next blank line
/// or fenced block, has no code span, so a span is never taken where another reading has none.
#[must_use]
pub fn placeholders(text: &str) -> Vec<Placeholder<'_>> {
    let lines = lines_of(text);
    let fenced = fenced(text, &lines);
    let mut out = Vec::new();
    let mut spans_hold = true;
    for (index, line) in lines.iter().enumerate() {
        let body = &text[line.clone()];
        if fenced[index] || body.trim().is_empty() {
            spans_hold = true;
            continue;
        }
        let (open, left_open) =
            if spans_hold { without_code_spans(body) } else { (body.to_string(), false) };
        spans_hold &= !left_open;
        if !body.contains("{{") {
            continue;
        }
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        for (span, _) in crate::placeholder_spans(&open) {
            if escaped(&body[.. span.start]) {
                continue;
            }
            let whole = &body[span.clone()];
            out.push(Placeholder {
                line: number,
                span: line.start + span.start .. line.start + span.end,
                expr: whole[2 .. whole.len() - 2].trim(),
            });
        }
    }
    out
}

/// The byte range of each line of `text` without its line break, a byte order mark left out of
/// the first.
fn lines_of(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let body = line.strip_suffix('\n').unwrap_or(line);
        let body = body.strip_suffix('\r').unwrap_or(body);
        let skip = if start == 0 && body.starts_with('\u{feff}') { 3 } else { 0 };
        out.push(start + skip .. start + body.len());
    }
    out
}

/// For each line, whether it is a line of a fenced block that opens at the left margin and closes.
fn fenced(text: &str, lines: &[Range<usize>]) -> Vec<bool> {
    let mut out = vec![false; lines.len()];
    let mut at = 0;
    while at < lines.len() {
        let Some((mark, len)) = opening(&text[lines[at].clone()]) else {
            at += 1;
            continue;
        };
        let close = (at + 1 .. lines.len()).find(|&i| closes(&text[lines[i].clone()], mark, len));
        match close {
            Some(close) => {
                out[at ..= close].iter_mut().for_each(|f| *f = true);
                at = close + 1;
            },
            None => at += 1,
        }
    }
    out
}

/// The character and the length of the fence `line` opens at the left margin, if it opens one: a
/// backtick fence whose info string holds a backtick opens nothing, as CommonMark reads it.
fn opening(line: &str) -> Option<(u8, usize)> {
    let (mark, len) = run(line.as_bytes(), 0);
    let opens = len >= 3 && (mark == b'~' || !line[len ..].contains('`'));
    opens.then_some((mark, len))
}

/// Whether `line` closes a fence of `mark` opened `len` long.
fn closes(line: &str, mark: u8, len: usize) -> bool {
    let b = line.as_bytes();
    let indent = b.iter().take_while(|c| **c == b' ').count();
    if indent > 3 {
        return false;
    }
    let (here, n) = run(b, indent);
    here == mark && n >= len && b[indent + n ..].iter().all(|c| matches!(c, b' ' | b'\t'))
}

/// The fence character at `i` and how many of it follow in a row, or `(0, 0)`.
fn run(b: &[u8], i: usize) -> (u8, usize) {
    match b.get(i) {
        Some(&mark @ (b'`' | b'~')) => (mark, b[i ..].iter().take_while(|c| **c == mark).count()),
        _ => (0, 0),
    }
}

/// Whether the text before a place ends in an escape: an odd run of backslashes.
fn escaped(before: &str) -> bool {
    before.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

/// `line` with each code span on it blanked, byte for byte, so a placeholder found in it stands
/// where it stands in the line, and whether a run on it, not escaped, closes on no later byte of it.
fn without_code_spans(line: &str) -> (String, bool) {
    let b = line.as_bytes();
    let mut out = b.to_vec();
    let mut left_open = false;
    let mut at = 0;
    while at < b.len() {
        if b[at] != b'`' {
            at += 1;
            continue;
        }
        let n = b[at ..].iter().take_while(|c| **c == b'`').count();
        if escaped(&line[.. at]) {
            at += n;
            continue;
        }
        match closing_run(&b[at + n ..], n) {
            Some(end) => {
                let span = at .. at + n + end + n;
                out[span.clone()].iter_mut().for_each(|c| *c = b' ');
                at = span.end;
            },
            None => {
                left_open = true;
                at += n;
            },
        }
    }
    // only ASCII bytes were replaced, by ASCII, so the text is UTF-8 still
    (
        String::from_utf8(out).unwrap_or_else(|_| line.to_string()),
        left_open,
    )
}

/// Where in `rest` a run of exactly `n` backticks starts, if one does.
fn closing_run(rest: &[u8], n: usize) -> Option<usize> {
    let mut at = 0;
    while at < rest.len() {
        if rest[at] != b'`' {
            at += 1;
            continue;
        }
        let here = rest[at ..].iter().take_while(|c| **c == b'`').count();
        if here == n {
            return Some(at);
        }
        at += here;
    }
    None
}

#[cfg(test)]
#[path = "unread_tests.rs"]
mod tests;
