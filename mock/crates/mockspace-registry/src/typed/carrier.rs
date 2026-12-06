//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The trait every carrier of rows implements, and what one read hands back.

use core::fmt;

use super::raw::Raw;
use super::refusal::Refusal;

/// Where a row was read: the file, from the space's root, and the line. Carried with the row and
/// never compared. A carrier outside the crate builds one, so it has a public constructor:
/// forging one moves where a reader looks, never what a row is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    file: String,
    line: u32,
}

impl Place {
    pub fn new(file: &str, line: u32) -> Place {
        Place {
            file: file.to_string(),
            line,
        }
    }

    pub fn file(&self) -> &str {
        &self.file
    }

    pub const fn line(&self) -> u32 {
        self.line
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// One row as a carrier read it: the kind and the key as the form spells them, never as a field,
/// and every field written, a second of one name included.
#[derive(Clone, Debug, PartialEq)]
pub struct RawRow {
    pub kind:   String,
    /// The key as written, where the row wrote one.
    pub id:     Option<Raw>,
    pub fields: Vec<(String, Raw)>,
    pub place:  Place,
}

/// What one read gave: the rows, and the refusals of what could not be read as the form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    pub rows:     Vec<RawRow>,
    pub refusals: Vec<Refusal>,
}

/// How many rows a file of the form can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capacity {
    One,
    Many,
}

/// The one trait every carrier of rows implements. It is handed the path of the file in its space
/// and its bytes, and nothing else: no kinds table, no store, no config. It reads the bytes as its
/// form and hands back raw rows; what a kind says of a value is the registry's.
pub trait Carrier {
    /// What the form is called in a refusal.
    fn form(&self) -> &'static str;
    fn capacity(&self) -> Capacity;
    fn read(&self, path: &str, bytes: &[u8]) -> Carried;
}

/// The line starts of a file's bytes, made once for the file, so the line an offset falls on is a
/// search of them rather than a count from the first byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    starts: Vec<usize>,
}

impl Lines {
    /// The line starts of `bytes`: the first byte, and each byte after a line break.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        let mut starts = vec![0];
        starts.extend(
            bytes
                .iter()
                .enumerate()
                .filter(|(_, b)| **b == b'\n')
                .map(|(at, _)| at + 1),
        );
        Lines {
            starts,
        }
    }

    /// The line `offset` falls on, counted from one; an offset past the end falls on the last.
    #[must_use]
    pub fn line_of(&self, offset: usize) -> u32 {
        let line = self.starts.partition_point(|start| *start <= offset);
        u32::try_from(line).unwrap_or(u32::MAX)
    }
}
