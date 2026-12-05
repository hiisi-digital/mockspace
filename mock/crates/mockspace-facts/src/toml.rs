//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one read of TOML text, through `tomlfuse-parse`, and what it hands to a reader of rows.

use tomlfuse_parse::{Entry, Holds, Node, Offset, Options, Scalar, Str, Version, nodes_for, parse};

use crate::row::Value;

/// `s` decoded into a `String`.
pub(crate) fn text_of(s: Str<'_>) -> String {
    s.chars().collect()
}

/// The line `offset` falls on in `bytes`, counted from one.
pub(crate) fn line_of(bytes: &[u8], offset: usize) -> usize {
    bytes[.. offset.min(bytes.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// Parse `bytes` as TOML and hand the root to `each`; the parser's reason, with the line it
/// stopped on, where the text is no TOML.
pub(crate) fn with_toml<T>(
    bytes: &[u8],
    each: impl FnOnce(Entry<'_, '_>) -> T,
) -> Result<T, String> {
    let mut nodes = vec![Node::EMPTY; nodes_for(bytes.len()).max(1)];
    match parse(
        bytes,
        Options::new(Version::V1_1_0),
        &mut nodes[..],
        &mut (),
    ) {
        Ok(doc) => Ok(each(doc.root())),
        Err(e) => Err(format!("{} (line {})", e.kind, line_of(bytes, e.at))),
    }
}

/// The key of an entry, as written.
pub(crate) fn key_of(e: &Entry<'_, '_>) -> String {
    e.key().map(|k| text_of(k.name())).unwrap_or_default()
}

/// The value of an entry and everything under it.
pub(crate) fn value_of(e: Entry<'_, '_>) -> Value {
    match e.holds() {
        Holds::Scalar => {
            match e.scalar() {
                Some(Scalar::String(s)) => Value::Text(text_of(s)),
                Some(Scalar::Integer(n)) => Value::Int(n),
                Some(Scalar::Float(x)) => Value::Float(x),
                Some(Scalar::Boolean(b)) => Value::Bool(b),
                Some(Scalar::Datetime(d)) => Value::Moment(moment(&d)),
                None => Value::Text(String::new()),
            }
        },
        Holds::Array | Holds::ArrayOfTables => Value::Array(e.children().map(value_of).collect()),
        Holds::Table | Holds::InlineTable => {
            Value::Table(e.children().map(|c| (key_of(&c), value_of(c))).collect())
        },
    }
}

/// A moment in the form TOML writes it.
fn moment(d: &tomlfuse_parse::Datetime) -> String {
    let mut out = String::new();
    if let Some(date) = d.date {
        out.push_str(&format!(
            "{:04}-{:02}-{:02}",
            date.year, date.month, date.day
        ));
    }
    if let Some(t) = d.time {
        if d.date.is_some() {
            out.push('T');
        }
        out.push_str(&format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second));
        if t.nanosecond != 0 {
            out.push_str(&format!(".{:09}", t.nanosecond));
        }
    }
    match d.offset {
        Some(Offset::Utc) => out.push('Z'),
        Some(Offset::Minutes(m)) => {
            let m = i32::from(m);
            let sign = if m < 0 { '-' } else { '+' };
            out.push_str(&format!("{sign}{:02}:{:02}", m.abs() / 60, m.abs() % 60));
        },
        _ => {},
    }
    out
}
