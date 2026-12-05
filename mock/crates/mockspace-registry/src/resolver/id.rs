//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! An id as the standard reads it.

use std::fmt;

use crate::refpath::NotAReference;
use crate::typed::fold_name;

/// An id: a path of names of the standard. Made only by [`IdPath::parse`], so every one was read by
/// the standard's own parse; a root of two names or more written in the host's naming is held
/// folded, and every other name is the standard's spelling as written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdPath {
    names: Vec<String>,
}

impl IdPath {
    /// The id `text` is.
    ///
    /// # Errors
    ///
    /// The standard's refusal, and [`NotAReference::NotPlain`] for a text that parses and is no
    /// path of names.
    pub fn parse(text: &str) -> Result<IdPath, NotAReference> {
        let read = crate::names(text.trim())?;
        let names = read
            .iter()
            .enumerate()
            .map(|(at, n)| if at == 0 { fold_name(n) } else { (*n).to_string() })
            .collect();
        Ok(IdPath {
            names,
        })
    }

    /// The path of a kind and a key, each already a path of the standard, as a row's id is made.
    pub(crate) fn of_row(kind: &str, key: &str) -> IdPath {
        let mut names = vec![kind.to_string()];
        names.extend(key.split("::").map(str::to_string));
        IdPath {
            names,
        }
    }

    /// Its names, the root first.
    pub fn names(&self) -> &[String] {
        &self.names
    }
}

impl fmt::Display for IdPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.names.join("::"))
    }
}
