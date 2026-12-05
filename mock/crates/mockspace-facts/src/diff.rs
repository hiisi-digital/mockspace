//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The difference of two texts of facts: what a run prints, compared line by line.
//!
//! It reads no tree and no config, so it cannot read the two sides differently. The sets are
//! multisets of lines; what is left of each side once the lines they share are taken out is paired
//! by what a fact is about, and the rest stands alone.

use core::fmt;
use std::collections::{BTreeMap, VecDeque};

use crate::fact::Kind;

/// What a fact of a kind is about besides its place.
const VALUED: [&str; 3] = ["reference", "citation", "stamp"];

/// What stands in the place of an attribute one side lacks. No escaped value is it, since a value
/// escapes every backslash and a backslash is never followed by a hyphen.
const ABSENT: &str = "\\-";

/// A text that is no facts: the side, the line (from one) and what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotFacts {
    /// `before` or `after`.
    pub side: &'static str,
    /// The line, counted from one.
    pub line: usize,
    /// What is wrong with it.
    pub why:  String,
}

impl fmt::Display for NotFacts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.side, self.line, self.why)
    }
}

/// The lines in which two fact sets differ, sorted by bytes. None where they are equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    lines: Vec<String>,
}

impl Difference {
    /// The lines, none of them ending in a newline.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Whether the two sets differ.
    #[must_use]
    pub const fn differs(&self) -> bool {
        !self.lines.is_empty()
    }

    /// The lines as the text the binary prints: each and a newline after it.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines.iter().map(|l| format!("{l}\n")).collect()
    }
}

/// One line of a text of facts, its cells as written.
struct Line<'a> {
    whole: &'a str,
    kind:  &'a str,
    place: &'a str,
    value: &'a str,
    attrs: BTreeMap<&'a str, &'a str>,
}

impl<'a> Line<'a> {
    fn parse(whole: &'a str) -> Result<Self, String> {
        let mut cells = whole.split('\t');
        let kind = cells.next().unwrap_or_default();
        if !Kind::ALL.iter().any(|k| k.name() == kind) {
            return Err(format!("`{kind}` is no kind of fact"));
        }
        let (Some(place), Some(value)) = (cells.next(), cells.next()) else {
            return Err("a fact has a kind, a place and a value".to_string());
        };
        let mut attrs = BTreeMap::new();
        for cell in cells {
            match cell.split_once('=') {
                Some((key, v)) if !key.is_empty() => {
                    attrs.insert(key, v);
                },
                _ => return Err(format!("`{cell}` is no `key=value` attribute")),
            }
        }
        Ok(Self {
            whole,
            kind,
            place,
            value,
            attrs,
        })
    }

    /// What the fact is about: its kind and place, and its value where the kind has several to a
    /// place.
    fn subject(&self) -> (&'a str, &'a str, &'a str) {
        let value = if VALUED.contains(&self.kind) { self.value } else { "" };
        (self.kind, self.place, value)
    }

    fn attr(&self, key: &str) -> &'a str {
        self.attrs.get(key).copied().unwrap_or_default()
    }
}

fn parse<'a>(text: &'a str, side: &'static str) -> Result<Vec<Line<'a>>, NotFacts> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let cut = !text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    let last = body.split('\n').count();
    body.split('\n')
        .enumerate()
        .map(|(i, whole)| {
            let line = Line::parse(whole).and_then(|l| {
                if cut && i + 1 == last {
                    Err("the last line has no line break after it".to_string())
                } else {
                    Ok(l)
                }
            });
            line.map_err(|why| {
                NotFacts {
                    side,
                    line: i + 1,
                    why,
                }
            })
        })
        .collect()
}

/// The lines of `a` and of `b` that the other has no equal for, counting equal lines as many times
/// as they are written.
fn unshared<'a, 'b>(a: Vec<Line<'a>>, b: Vec<Line<'b>>) -> (Vec<Line<'a>>, Vec<Line<'b>>) {
    let (mut a, mut b) = (a, b);
    a.sort_by(|x, y| x.whole.cmp(y.whole));
    b.sort_by(|x, y| x.whole.cmp(y.whole));
    let (mut only_a, mut only_b) = (Vec::new(), Vec::new());
    let (mut left, mut right) = (a.into_iter().peekable(), b.into_iter().peekable());
    loop {
        match (left.peek(), right.peek()) {
            (Some(x), Some(y)) => {
                match x.whole.cmp(y.whole) {
                    core::cmp::Ordering::Equal => {
                        left.next();
                        right.next();
                    },
                    core::cmp::Ordering::Less => only_a.extend(left.next()),
                    core::cmp::Ordering::Greater => only_b.extend(right.next()),
                }
            },
            (Some(_), None) => only_a.extend(left.next()),
            (None, Some(_)) => only_b.extend(right.next()),
            (None, None) => break,
        }
    }
    (only_a, only_b)
}

/// The lines of one pair of facts of one subject.
fn paired(before: &Line, after: &Line) -> String {
    if before.kind == "file" && before.value != after.value && before.attrs == after.attrs {
        return format!("moved\t{}\t{}\t{}", before.place, before.value, after.value);
    }
    let mut out = format!("changed\t{}\t{}", before.kind, before.place);
    if VALUED.contains(&before.kind) {
        out.push('\t');
        out.push_str(before.value);
    }
    let mut part = |name: &str, b: &str, a: &str| {
        out.push_str(&format!("\t{name}\t{b}\t{a}"));
    };
    if before.value != after.value {
        part("value", before.value, after.value);
    }
    let mut keys: Vec<&str> = before
        .attrs
        .keys()
        .chain(after.attrs.keys())
        .copied()
        .collect();
    keys.sort_unstable();
    keys.dedup();
    for key in keys {
        let (b, a) = (before.attrs.get(key), after.attrs.get(key));
        if b != a {
            part(
                key,
                b.copied().unwrap_or(ABSENT),
                a.copied().unwrap_or(ABSENT),
            );
        }
    }
    out
}

/// The difference of two texts of facts, `before` and `after`.
///
/// # Errors
///
/// [`NotFacts`] naming the side and the line of the first line of either text that is no fact, or
/// of the last line of a text that has no line break after it.
pub fn difference(before: &str, after: &str) -> Result<Difference, NotFacts> {
    let (before, after) = (parse(before, "before")?, parse(after, "after")?);
    let (gone, new) = unshared(before, after);
    let mut lines = Vec::new();

    let mut left: BTreeMap<_, VecDeque<&Line>> = BTreeMap::new();
    let mut right: BTreeMap<_, VecDeque<&Line>> = BTreeMap::new();
    gone.iter()
        .for_each(|l| left.entry(l.subject()).or_default().push_back(l));
    new.iter()
        .for_each(|l| right.entry(l.subject()).or_default().push_back(l));
    for (subject, theirs) in &mut right {
        let Some(ours) = left.get_mut(subject) else { continue };
        while let (Some(b), Some(a)) = (ours.front(), theirs.front()) {
            lines.push(paired(b, a));
            ours.pop_front();
            theirs.pop_front();
        }
    }

    // What is left of the references is paired by where it lands: another spelling of one target.
    let left: Vec<&Line> = left.into_values().flatten().collect();
    let right: Vec<&Line> = right.into_values().flatten().collect();
    let mut spelled: BTreeMap<(&str, &str, &str), VecDeque<usize>> = BTreeMap::new();
    for (i, l) in right
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind == "reference")
    {
        spelled.entry(landing(l)).or_default().push_back(i);
    }
    let mut right_taken = vec![false; right.len()];
    for l in &left {
        let mate = (l.kind == "reference")
            .then(|| spelled.get_mut(&landing(l)).and_then(VecDeque::pop_front))
            .flatten();
        match mate {
            Some(j) => {
                right_taken[j] = true;
                lines.push(format!(
                    "respelled\t{}\t{}\t{}\t{}",
                    l.place,
                    l.value,
                    right[j].value,
                    l.attr("to")
                ));
            },
            None => lines.push(format!("gone\t{}", l.whole)),
        }
    }
    for (l, taken) in right.iter().zip(right_taken) {
        if !taken {
            lines.push(format!("new\t{}", l.whole));
        }
    }
    lines.sort();
    Ok(Difference {
        lines,
    })
}

/// Where a reference lands: its place, its target and its state.
fn landing<'a>(l: &Line<'a>) -> (&'a str, &'a str, &'a str) {
    (l.place, l.attr("to"), l.attr("state"))
}
