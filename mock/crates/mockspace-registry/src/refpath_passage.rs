//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The bytes an anchor stands for in a text, and the one reader of a heading line.

use super::{Anchor, heading_name};

/// `line` as CommonMark reads an ATX heading: up to three spaces of indent, one to six `#`, then a
/// space, a tab or the line's end. Gives the level and the title, trimmed and without a closing
/// run of `#` that a space or a tab stands before; `None` for any other line. Whether the line
/// stands inside a fenced block is the caller's to ask. Every reader of a heading reads it here.
pub(super) fn heading_line(line: &str) -> Option<(usize, &str)> {
    let line = line.trim_end_matches(['\n', '\r']);
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let after = rest.trim_start_matches('#');
    let level = rest.len() - after.len();
    if !(1 ..= 6).contains(&level) || !(after.is_empty() || after.starts_with([' ', '\t'])) {
        return None;
    }
    let title = after.trim_matches([' ', '\t']);
    let unclosed = title.trim_end_matches('#');
    let title = if unclosed.is_empty() || unclosed.ends_with([' ', '\t']) {
        unclosed.trim_end_matches([' ', '\t'])
    } else {
        title
    };
    Some((level, title))
}

impl Anchor {
    /// The bytes this anchor stands for in `text`: a heading's section, from its line up to the
    /// next heading of the same or a higher level, or the lines of a span. `None` where no heading
    /// folds to the name, two do, or the span is empty, starts at line zero or is not inside the
    /// text. A heading's passage is the same bytes whatever is put above it; a line's is whatever
    /// stands at that line now.
    #[must_use]
    pub fn passage<'t>(&self, text: &'t str) -> Option<&'t str> {
        let (from, to) = self.span(text)?;
        text.get(from .. to)
    }

    /// Where in `text` the passage lies, as the byte offsets of its start and its end.
    pub(super) fn span(&self, text: &str) -> Option<(usize, usize)> {
        let mut at = 0;
        let lines: Vec<(usize, &str)> = text
            .split_inclusive('\n')
            .map(|l| {
                let start = at;
                at += l.len();
                (start, l)
            })
            .collect();
        match self {
            Anchor::Lines(lo, hi) => {
                let (lo, hi) = (usize::try_from(*lo).ok()?, usize::try_from(*hi).ok()?);
                if lo == 0 || hi < lo || hi > lines.len() {
                    return None;
                }
                Some((lines[lo - 1].0, lines[hi - 1].0 + lines[hi - 1].1.len()))
            },
            Anchor::Heading(name) => {
                let mut fences = mockspace_refnames::Fences::new();
                let headings: Vec<(usize, usize, bool)> = lines
                    .iter()
                    .filter_map(|(start, l)| {
                        if !fences.prose(l.trim_end_matches('\n')) {
                            return None;
                        }
                        let (level, title) = heading_line(l)?;
                        Some((
                            *start,
                            level,
                            heading_name(title).as_deref() == Some(name.as_str()),
                        ))
                    })
                    .collect();
                let mut named = headings.iter().filter(|(.., hit)| *hit);
                let (Some(&(start, level, _)), None) = (named.next(), named.next()) else {
                    return None;
                };
                let end = headings
                    .iter()
                    .find(|(s, l, _)| *s > start && *l <= level)
                    .map_or(text.len(), |(s, ..)| *s);
                Some((start, end))
            },
        }
    }
}

#[cfg(test)]
#[path = "refpath_passage_tests.rs"]
mod tests;
