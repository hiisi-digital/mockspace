//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The raw form: a value as a form wrote it, tagged by the form's own types and by nothing a
//! kind says. Every carrier hands this back, and the registry alone turns it into a value.

use tomlfuse_parse::{Entry, Holds, Node, Options, Version, nodes_for, parse};

/// A moment as a form wrote it, before anyone says which of the three time types it is.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Moment {
    pub date:   Option<(u16, u8, u8)>,
    pub time:   Option<(u8, u8, u8, u32)>,
    pub offset: Option<i16>,
}

/// A value as the form wrote it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Raw {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Moment(Moment),
    Array(Vec<Raw>),
    Table(Vec<(String, Raw)>),
}

/// The text of a key or a string as the parser holds it.
pub(crate) fn text_of(s: tomlfuse_parse::Str<'_>) -> String {
    s.chars().collect()
}

/// The raw form of one entry of a parsed document, and of everything under it.
pub(crate) fn raw_of(e: Entry<'_, '_>) -> Raw {
    use tomlfuse_parse::Scalar;
    match e.holds() {
        Holds::Scalar => {
            match e.scalar() {
                Some(Scalar::String(s)) => Raw::Str(text_of(s)),
                Some(Scalar::Integer(n)) => Raw::Int(n),
                Some(Scalar::Float(x)) => Raw::Float(x),
                Some(Scalar::Boolean(b)) => Raw::Bool(b),
                Some(Scalar::Datetime(d)) => {
                    Raw::Moment(Moment {
                        date:   d.date.map(|d| (d.year, d.month, d.day)),
                        time:   d.time.map(|t| (t.hour, t.minute, t.second, t.nanosecond)),
                        offset: d.offset.map(|o| {
                            match o {
                                tomlfuse_parse::Offset::Utc => 0,
                                tomlfuse_parse::Offset::Minutes(m) => m,
                            }
                        }),
                    })
                },
                None => Raw::Str(String::new()),
            }
        },
        Holds::Array | Holds::ArrayOfTables => Raw::Array(e.children().map(raw_of).collect()),
        Holds::Table | Holds::InlineTable => {
            Raw::Table(
                e.children()
                    .map(|c| {
                        (
                            c.key().map(|k| text_of(k.name())).unwrap_or_default(),
                            raw_of(c),
                        )
                    })
                    .collect(),
            )
        },
    }
}

/// Parse `bytes` as TOML through `tomlfuse-parse` and hand the root to `each`; the parser's
/// error, with the byte it stopped at, where it does not parse. The one TOML read of a row.
pub(crate) fn with_toml<T>(
    bytes: &[u8],
    each: impl FnOnce(Entry<'_, '_>) -> T,
) -> Result<T, (usize, String)> {
    let mut nodes = vec![Node::EMPTY; nodes_for(bytes.len()).max(1)];
    match parse(
        bytes,
        Options::new(Version::V1_1_0),
        &mut nodes[..],
        &mut (),
    ) {
        Ok(doc) => Ok(each(doc.root())),
        Err(e) => Err((e.at, format!("{}", e.kind))),
    }
}

/// The line and the column, both counted from one, of byte `at` of `text`; the column counts
/// characters. A byte past the end is the end, and one inside a character is the character's
/// start.
pub(crate) fn line_and_column(text: &str, at: usize) -> (usize, usize) {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    let line = text[.. at].matches('\n').count() + 1;
    let column = text[line_start(text, at) .. at].chars().count() + 1;
    (line, column)
}

/// Where the line that byte `at` sits on starts.
pub(crate) fn line_start(text: &str, at: usize) -> usize {
    text[.. at].rfind('\n').map_or(0, |i| i + 1)
}

/// How a refusal to parse is worded wherever one is shown: where the parser stopped in `text`,
/// by line and column, and why.
pub(crate) fn not_valid_toml(text: &str, at: usize, why: &str) -> String {
    let (line, column) = line_and_column(text, at);
    format!("not valid TOML at line {line}, column {column}: {why}")
}

/// A moment written as text, read by the same TOML reader a moment written bare is. A space
/// between the date and the time reads as `T`.
pub(crate) fn moment_of_text(t: &str) -> Option<Moment> {
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || "-:T .Z+".contains(c))
    {
        return None;
    }
    let doc = format!("v = {}\n", t.replacen(' ', "T", 1));
    with_toml(doc.as_bytes(), |root| root.children().next().map(raw_of))
        .ok()
        .flatten()
        .and_then(|raw| {
            match raw {
                Raw::Moment(m) => Some(m),
                _ => None,
            }
        })
}

/// The TOML spelling of a raw value, as a refusal names what was written.
pub(crate) fn toml_of(raw: &Raw) -> String {
    match raw {
        Raw::Str(s) => toml_edit::Value::from(s.as_str()).to_string(),
        Raw::Int(n) => n.to_string(),
        Raw::Float(x) => format!("{x:?}"),
        Raw::Bool(b) => b.to_string(),
        Raw::Moment(m) => {
            let mut s = String::new();
            if let Some((y, mo, d)) = m.date {
                s.push_str(&format!("{y:04}-{mo:02}-{d:02}"));
            }
            if let Some((h, mi, se, ns)) = m.time {
                if !s.is_empty() {
                    s.push('T');
                }
                s.push_str(&format!("{h:02}:{mi:02}:{se:02}"));
                if ns != 0 {
                    s.push_str(format!(".{ns:09}").trim_end_matches('0'));
                }
            }
            match m.offset {
                Some(0) => s.push('Z'),
                Some(o) => {
                    s.push_str(&format!(
                        "{}{:02}:{:02}",
                        if o < 0 { '-' } else { '+' },
                        o.abs() / 60,
                        o.abs() % 60
                    ))
                },
                None => {},
            }
            s
        },
        Raw::Array(items) => {
            format!(
                "[{}]",
                items.iter().map(toml_of).collect::<Vec<_>>().join(", ")
            )
        },
        Raw::Table(kv) => {
            format!(
                "{{ {} }}",
                kv.iter()
                    .map(|(k, v)| format!("{k} = {}", toml_of(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
    }
}
