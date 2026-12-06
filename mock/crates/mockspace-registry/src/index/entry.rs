//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One source's entry in the index: the headers its text writes, and the raw rows its carrier
//! read, each kept as a record of its own so a source is passed over by its headers without its
//! rows being decoded. Both are written and read back through serde, and are kept only by a load,
//! once the store confirmed the bytes they were made from as the content of the id they are kept
//! under.

use mockspace_store::Oid;
use mockspace_verdicts::VerdictCache;
use serde::{Deserialize, Serialize};

use super::headers::Headers;
use crate::typed::RawRow;

/// What every key of the index starts with, so no other verdict of the same keeper meets one.
const TAG: &[u8] = b"registry-index";

/// The key of one record of a source's entry: `record` is `headers` or `rows`, `form` the
/// carrier's, `path` the path the carrier was handed, `id` the content id its store vouched for.
/// These, and the keeper's own salt, are the whole of what an entry is found again under.
pub(crate) fn key(
    keeper: &dyn VerdictCache,
    record: &str,
    form: &str,
    path: &str,
    id: &Oid,
) -> String {
    keeper.digest(&[
        TAG,
        record.as_bytes(),
        form.as_bytes(),
        path.as_bytes(),
        id.as_str().as_bytes(),
    ])
}

#[derive(Serialize, Deserialize)]
struct RowsRecord {
    rows: Vec<RawRow>,
}

/// The headers kept of a source, or `None` where none are kept or what is kept does not decode.
pub(super) fn kept_headers(
    keeper: &dyn VerdictCache,
    form: &str,
    path: &str,
    id: &Oid,
) -> Option<Headers> {
    let text = keeper.replay(&key(keeper, "headers", form, path, id))?;
    toml_edit::de::from_str::<Headers>(&text).ok()
}

/// The raw rows kept of a source, or `None` where none are kept or what is kept does not decode.
pub(super) fn kept_rows(
    keeper: &dyn VerdictCache,
    form: &str,
    path: &str,
    id: &Oid,
) -> Option<Vec<RawRow>> {
    let text = keeper.replay(&key(keeper, "rows", form, path, id))?;
    toml_edit::de::from_str::<RowsRecord>(&text)
        .ok()
        .map(|r| r.rows)
}

/// What one confirmed read of a source leaves to keep: its headers, and its rows where the
/// carrier was handed it and refused nothing.
pub(super) struct Read<'a> {
    pub(super) headers: &'a Headers,
    pub(super) rows:    Option<&'a [RawRow]>,
}

/// Keep a confirmed read of a source: the rows first, so headers found with no rows beside them
/// read the source again rather than miss it.
pub(super) fn keep(keeper: &dyn VerdictCache, form: &str, path: &str, id: &Oid, read: Read<'_>) {
    if let Some(rows) = read.rows {
        let record = RowsRecord {
            rows: rows.to_vec(),
        };
        let Ok(text) = toml_edit::ser::to_string(&record) else { return };
        keeper.remember(&key(keeper, "rows", form, path, id), &text);
    }
    if let Ok(text) = toml_edit::ser::to_string(read.headers) {
        keeper.remember(&key(keeper, "headers", form, path, id), &text);
    }
}
