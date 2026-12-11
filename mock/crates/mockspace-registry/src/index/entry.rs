//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One source's entry in the index: one record, the raw rows its carrier read, encoded by postcard
//! as bytes of any byte, under a key made of the content the source had. A record that does not
//! decode is no entry.

use mockspace_store::Oid;
use serde::{Deserialize, Serialize};

use crate::typed::RawRow;

/// The contract the registry index is kept through: where an entry is replayed from and kept
/// into, by a caller that supplies the place and the salt of what it keeps.
pub trait IndexKeeper {
    /// The key made of `parts`, each told apart from the next and salted by what made the code
    /// that wrote the entry, so an entry written by other code is never found.
    fn digest(&self, parts: &[&[u8]]) -> String;

    /// The record kept under `key`, whole, or `None` where none is kept.
    fn replay(&self, key: &str) -> Option<Vec<u8>>;

    /// Keep `record` under `key`, where it can be kept whole; nothing is kept where it cannot.
    fn keep(&self, key: &str, record: &[u8]);
}

/// What every key of the index starts with, so no other record of the same keeper meets one.
const TAG: &[u8] = b"registry-index";

/// The key of a source on a directory, made of its bytes: the keeper's digest of the carrier's
/// form, the path the carrier is handed, and the bytes read.
pub(crate) fn bytes_key(keeper: &dyn IndexKeeper, form: &str, path: &str, bytes: &[u8]) -> String {
    keeper.digest(&[TAG, b"bytes", form.as_bytes(), path.as_bytes(), bytes])
}

/// The key of a source on a mounted ref, made of the blob id its tree names. The kind of key is in
/// it, so an entry made under one is never asked for under the other.
pub(crate) fn tree_key(keeper: &dyn IndexKeeper, form: &str, path: &str, id: &Oid) -> String {
    keeper.digest(&[TAG, b"tree", form.as_bytes(), path.as_bytes(), id.as_str().as_bytes()])
}

#[derive(Deserialize)]
struct Record {
    rows: Vec<RawRow>,
}

#[derive(Serialize)]
struct RecordOf<'a> {
    rows: &'a [RawRow],
}

/// The raw rows kept under `key`, or `None` where none are kept or what is kept does not decode.
pub(super) fn kept_rows(keeper: &dyn IndexKeeper, key: &str) -> Option<Vec<RawRow>> {
    let record = keeper.replay(key)?;
    postcard::from_bytes::<Record>(&record).ok().map(|r| r.rows)
}

/// Keep the raw rows a carrier read of a source, under `key`.
pub(super) fn keep(keeper: &dyn IndexKeeper, key: &str, rows: &[RawRow]) {
    if let Ok(record) = postcard::to_allocvec(&RecordOf {
        rows,
    }) {
        keeper.keep(key, &record);
    }
}
