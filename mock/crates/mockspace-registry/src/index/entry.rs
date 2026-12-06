//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One source's entry in the index: the kinds its rows name, and the raw rows its carrier read,
//! each kept as a record of its own so a source is passed over by its kinds without its rows being
//! decoded. Both are written and read back through serde, and only a carrier's read makes them.

use std::collections::BTreeSet;

use mockspace_store::Oid;
use mockspace_verdicts::VerdictCache;
use serde::{Deserialize, Serialize};

use crate::typed::{Carried, RawRow, fold_name};

/// What every key of the index starts with, so no other verdict of the same keeper meets one.
const TAG: &[u8] = b"registry-index";

/// The key of one record of a source's entry: `record` is `kinds` or `rows`, `form` the carrier's,
/// `path` the path the carrier was handed, `id` the content id its store gave. These, and the
/// keeper's own salt, are the whole of what an entry is found again under.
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
struct KindsRecord {
    kinds: BTreeSet<String>,
}

#[derive(Serialize, Deserialize)]
struct RowsRecord {
    rows: Vec<RawRow>,
}

/// The kinds the kept read of a source names, folded, or `None` where none is kept or what is kept
/// does not decode.
pub(crate) fn kept_kinds(
    keeper: &dyn VerdictCache,
    form: &str,
    path: &str,
    id: &Oid,
) -> Option<BTreeSet<String>> {
    let text = keeper.replay(&key(keeper, "kinds", form, path, id))?;
    toml_edit::de::from_str::<KindsRecord>(&text)
        .ok()
        .map(|r| r.kinds)
}

/// The raw rows the kept read of a source holds, or `None` where none is kept or what is kept does
/// not decode.
pub(crate) fn kept_rows(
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

/// Keep a carrier's read of a source. A read with a refusal is kept nowhere, so the source is read
/// again, and its refusal said again, until it reads.
pub(crate) fn keep(keeper: &dyn VerdictCache, form: &str, path: &str, id: &Oid, carried: &Carried) {
    if !carried.refusals.is_empty() {
        return;
    }
    let kinds = KindsRecord {
        kinds: kinds_of(&carried.rows),
    };
    let rows = RowsRecord {
        rows: carried.rows.clone(),
    };
    let (Ok(kinds), Ok(rows)) = (
        toml_edit::ser::to_string(&kinds),
        toml_edit::ser::to_string(&rows),
    ) else {
        return;
    };
    // the rows first: kinds found with no rows beside them read the source again
    keeper.remember(&key(keeper, "rows", form, path, id), &rows);
    keeper.remember(&key(keeper, "kinds", form, path, id), &kinds);
}

/// The kinds `rows` name, folded as every lookup of a kind folds.
pub(crate) fn kinds_of(rows: &[RawRow]) -> BTreeSet<String> {
    rows.iter().map(|r| fold_name(&r.kind)).collect()
}
