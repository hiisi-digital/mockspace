//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row as a reader gives it, and the trait a reader implements.

use core::fmt::Write as _;

/// One value of a field, as a reader read it. A datetime is kept as the text it is written as.
#[derive(Clone, Debug)]
pub enum Value {
    /// A string.
    Text(String),
    /// An integer.
    Int(i64),
    /// A float.
    Float(f64),
    /// A boolean.
    Bool(bool),
    /// A date, a time or both, in the form TOML writes it.
    Moment(String),
    /// An array or an array of tables.
    Array(Vec<Value>),
    /// An inline table, or a table nested in a row.
    Table(Vec<(String, Value)>),
}

impl Value {
    /// The text a `field` fact carries: a string as it is, anything else as TOML writes it, a
    /// string inside an array or a table in double quotes with the escapes of a line.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            other => other.render_inner(),
        }
    }

    fn render_inner(&self) -> String {
        match self {
            Self::Text(s) => quoted(s),
            Self::Int(n) => n.to_string(),
            Self::Float(x) => toml_float(*x),
            Self::Bool(b) => b.to_string(),
            Self::Moment(m) => m.clone(),
            Self::Array(items) => {
                let parts: Vec<String> = items.iter().map(Self::render_inner).collect();
                format!("[{}]", parts.join(", "))
            },
            Self::Table(pairs) => {
                let parts: Vec<String> = pairs
                    .iter()
                    .map(|(k, v)| format!("{} = {}", toml_key(k), v.render_inner()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            },
        }
    }

    /// What type the value is: `string`, `integer`, `float`, `boolean`, `datetime`, `array` or
    /// `table`. A `field` fact carries it for every type but a string.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Text(_) => "string",
            Self::Int(_) => "integer",
            Self::Float(_) => "float",
            Self::Bool(_) => "boolean",
            Self::Moment(_) => "datetime",
            Self::Array(_) => "array",
            Self::Table(_) => "table",
        }
    }

    /// Every string the value holds, at any depth, in the order written.
    pub fn strings<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Self::Text(s) => out.push(s),
            Self::Array(items) => items.iter().for_each(|i| i.strings(out)),
            Self::Table(pairs) => pairs.iter().for_each(|(_, v)| v.strings(out)),
            Self::Int(_) | Self::Float(_) | Self::Bool(_) | Self::Moment(_) => {},
        }
    }
}

/// A float as TOML writes it: `1.0` stays `1.0`, a large or small one takes an exponent, and the
/// two that are no number are `nan` and `inf`.
fn toml_float(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else if x.is_infinite() {
        (if x > 0.0 { "inf" } else { "-inf" }).to_string()
    } else {
        format!("{x:?}")
    }
}

/// A key of a table as TOML writes it: bare where it is letters, digits, `_` and `-`, else a quoted
/// string, so a key that holds `=` or `,` cannot be taken for what it is not.
fn toml_key(k: &str) -> String {
    let bare = !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if bare { k.to_string() } else { quoted(k) }
}

fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            },
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One row: what its table is called, and its fields in the order written.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The space the row lies in: the header of its table as written, or the name the config gives
    /// the files that are one row each.
    pub space:  String,
    /// Every field written, a second of one name included.
    pub fields: Vec<(String, Value)>,
}

/// A top-level key of a file that is no array of tables, and so no row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loose {
    /// The key as written.
    pub key:   String,
    /// What it holds: `table`, `array` or `scalar`.
    pub holds: &'static str,
}

/// What a reader gave for one file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    /// The rows, in the order written.
    pub rows:  Vec<Row>,
    /// The top-level keys that are no rows.
    pub loose: Vec<Loose>,
}

/// A file that could not be read, and why. Never a skip: a run prints each on stderr and exits
/// non-zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The file from the root of the tree, or the name of what was refused.
    pub file:   String,
    /// What was wrong, with the line where the text has one.
    pub reason: String,
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.file, self.reason)
    }
}

/// What reads the bytes of one file into rows. A source names its readers by [`RowReader::name`],
/// and a run is handed the readers a caller has, so a reader is added without a change here.
pub trait RowReader {
    /// What a source calls this reader.
    fn name(&self) -> &str;

    /// Read `bytes`, the file `file` from the root, into rows. `space` is the name the config gives
    /// a reader that files rows under none of its own; a reader whose rows name their space
    /// ignores it.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] naming `file` where the bytes are not what the reader reads.
    fn read(&self, file: &str, bytes: &[u8], space: &str) -> Result<Read, Refusal>;

    /// Whether the key of a row this reader gives is its file's: two files of one source with
    /// one key are then a refusal of the later, since the rows are one place and two files.
    fn keyed_by_file(&self) -> bool {
        false
    }
}

/// Two values are equal when they are the same type and the same value; a float is compared by its
/// bits, so a value that is `nan` is equal to itself and a reading is never unequal to itself.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) | (Self::Moment(a), Self::Moment(b)) => a == b,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits(),
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Array(a), Self::Array(b)) => a == b,
            (Self::Table(a), Self::Table(b)) => a == b,
            _ => false,
        }
    }
}
