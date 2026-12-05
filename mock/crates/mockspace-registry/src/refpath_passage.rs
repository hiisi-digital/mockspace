//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The bytes an anchor stands for in a text.

use super::{Anchor, heading_name};

impl Anchor {
    /// The bytes this anchor stands for in `text`: a heading's section, from its line up to the
    /// next heading of the same or a higher level, or the lines of a span. `None` where no heading
    /// folds to the name, two do, or the span is not inside the text. A heading's passage is the
    /// same bytes whatever is put above it; a line's is whatever stands at that line now.
    #[must_use]
    pub fn passage<'t>(&self, text: &'t str) -> Option<&'t str> {
        let mut at = 0;
        let lines: Vec<(usize, &str)> = text
            .split_inclusive('\n')
            .map(|l| {
                let start = at;
                at += l.len();
                (start, l)
            })
            .collect();
        let (from, to) = match self {
            Anchor::Lines(lo, hi) => {
                let (lo, hi) = (usize::try_from(*lo).ok()?, usize::try_from(*hi).ok()?);
                if lo == 0 || hi < lo || hi > lines.len() {
                    return None;
                }
                (lines[lo - 1].0, lines[hi - 1].0 + lines[hi - 1].1.len())
            },
            Anchor::Heading(name) => {
                let mut fences = mockspace_refnames::Fences::new();
                let headings: Vec<(usize, usize, bool)> = lines
                    .iter()
                    .filter_map(|(start, l)| {
                        let trimmed = l.trim_start();
                        if !fences.prose(l.trim_end_matches('\n')) || !trimmed.starts_with('#') {
                            return None;
                        }
                        let level = trimmed.len() - trimmed.trim_start_matches('#').len();
                        let title = trimmed.trim_start_matches('#').trim();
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
                (start, end)
            },
        };
        text.get(from .. to)
    }
}

#[cfg(test)]
#[path = "refpath_passage_tests.rs"]
mod tests;
