//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The fact, and the one line it is written as.

use core::fmt::Write as _;

use sha2::{Digest, Sha256};

/// What a fact says. A fixed set of this format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A row exists.
    Row,
    /// A row names itself.
    Id,
    /// Where a row is written.
    File,
    /// One field of a row.
    Field,
    /// A written reference and what it points at.
    Reference,
    /// A path, or a rooted reference, a value cites.
    Citation,
    /// A stamped name.
    Stamp,
    /// A top-level key of a file that is no row.
    Loose,
}

impl Kind {
    /// The word a line opens on.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Id => "id",
            Self::File => "file",
            Self::Field => "field",
            Self::Reference => "reference",
            Self::Citation => "citation",
            Self::Stamp => "stamp",
            Self::Loose => "loose",
        }
    }
}

/// One fact: a kind, the place it is about, a value and attributes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    kind:  Kind,
    place: String,
    value: String,
    attrs: Vec<(String, String)>,
}

impl Fact {
    /// A fact with no attribute.
    #[must_use]
    pub fn new(kind: Kind, place: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind,
            place: place.into(),
            value: value.into(),
            attrs: Vec::new(),
        }
    }

    /// This fact with one more attribute.
    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.attrs.push((key.to_string(), value.into()));
        self
    }

    /// What the fact is.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The place it is about.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// Its value, unescaped.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The value of the attribute `key`, if the fact has one.
    #[must_use]
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The line: kind, place, value and each `key=value`, tab-separated, escaped so it is one line.
    #[must_use]
    pub fn line(&self) -> String {
        let mut out = String::with_capacity(self.place.len() + self.value.len() + 16);
        out.push_str(self.kind.name());
        out.push('\t');
        escape_into(&self.place, &mut out);
        out.push('\t');
        escape_into(&self.value, &mut out);
        for (k, v) in &self.attrs {
            out.push('\t');
            out.push_str(k);
            out.push('=');
            escape_into(v, &mut out);
        }
        out
    }
}

fn escape_into(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
}

/// Sixteen hex digits of the SHA-256 of `bytes`.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    let sum = Sha256::digest(bytes);
    let mut out = String::with_capacity(16);
    for b in &sum[.. 8] {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// `value` as a `field` fact carries it: whole up to `max` characters, above that `sha256:` and
/// the digest of it and `/` and its length in characters.
#[must_use]
pub fn inline(value: &str, max: usize) -> String {
    let len = value.chars().count();
    if len <= max {
        value.to_string()
    } else {
        format!("sha256:{}/{len}", digest(value.as_bytes()))
    }
}
