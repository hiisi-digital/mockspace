//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The headers a text writes, each named as the carrier reads it, and the one test of whether they
//! name a wanted kind. A partial load reads the headers of every source it opens from its bytes.

use std::collections::BTreeSet;

use crate::typed::{RawRow, fold_name};

/// The kinds a text's `[[...]]` headers name, folded as every kind is, and whether one of them
/// names a kind this reading cannot tell, which it takes as naming every kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Headers {
    kinds: BTreeSet<String>,
    every: bool,
}

impl Headers {
    /// The headers of `bytes`: each line whose first characters past its indent are `[[`, its name
    /// running to the first `]]`, trimmed of spaces and tabs and unquoted. A dotted or escaped
    /// name, or a header with no closing `]]`, is one this reading cannot name alone. The text is
    /// read past one leading byte order mark, as the carrier's parser reads it.
    pub(crate) fn of(bytes: &[u8]) -> Self {
        let mut out = Self::default();
        let text = String::from_utf8_lossy(bytes);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        for line in text.lines() {
            let Some(rest) = line.trim_start_matches([' ', '\t']).strip_prefix("[[") else {
                continue;
            };
            match rest.find("]]").and_then(|end| name(&rest[.. end])) {
                Some(n) => {
                    out.kinds.insert(fold_name(n));
                },
                None => out.every = true,
            }
        }
        out
    }

    /// The kinds the kept rows of a source name, which a source's headers name the same.
    pub(crate) fn of_rows(rows: &[RawRow]) -> Self {
        Self {
            kinds: rows.iter().map(|r| fold_name(&r.kind)).collect(),
            every: false,
        }
    }

    /// Whether these headers name a kind of `wanted`.
    pub(crate) fn name_any(&self, wanted: &BTreeSet<String>) -> bool {
        self.every || !self.kinds.is_disjoint(wanted)
    }
}

/// The one key a header's text names, or `None` where it is not one plain or quoted key.
fn name(header: &str) -> Option<&str> {
    let key = header.trim_matches([' ', '\t']);
    let quoted = |q: char| {
        key.strip_prefix(q)
            .and_then(|k| k.strip_suffix(q))
            .filter(|k| !k.contains(['"', '\'', '\\']))
    };
    if key.len() >= 2 && key.starts_with('"') {
        return quoted('"');
    }
    if key.len() >= 2 && key.starts_with('\'') {
        return quoted('\'');
    }
    let plain = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    plain.then_some(key)
}
