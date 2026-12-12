//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a store can name by the id of their content without reading them, as git gives them.
//!
//! A commit names every file of its tree by its blob id. A directory names none: what it holds is
//! read as it stands, as any file is.

use std::collections::BTreeMap;

use crate::error::StoreError;
use crate::git::Git;
use crate::ids::Oid;
use crate::path::under;

/// The entries of a `-z` listing, each as text: a path a store cannot name as text is refused.
fn entries(bytes: &[u8]) -> Result<Vec<&str>, StoreError> {
    bytes
        .split(|b| *b == 0)
        .filter(|e| !e.is_empty())
        .map(|e| {
            std::str::from_utf8(e).map_err(|_| {
                StoreError::InvalidPath {
                    path: String::from_utf8_lossy(e).into_owned(),
                    why:  "is not text, which a store cannot name",
                }
            })
        })
        .collect()
}

/// The files of the tree of `commit` under `prefix`, each with its blob id.
pub(crate) fn of_commit(
    git: &Git,
    commit: &str,
    prefix: &str,
) -> Result<BTreeMap<String, Oid>, StoreError> {
    // a prefix is given to `ls-tree` as a path, so a tree is listed under it and not whole
    let mut args = vec!["ls-tree", "-r", "-z", commit];
    if !prefix.is_empty() {
        args.extend(["--", prefix]);
    }
    let out = git.must(&args, &[], None)?;
    let mut ids = BTreeMap::new();
    for entry in entries(&out.stdout)? {
        // `<mode> SP <type> SP <object> TAB <path>`
        let Some((meta, path)) = entry.split_once('\t') else { continue };
        let mut parts = meta.split(' ');
        let (_mode, kind, object) = (parts.next(), parts.next(), parts.next());
        if let (Some("blob"), Some(object)) = (kind, object) {
            if under(path, prefix) {
                ids.insert(path.to_owned(), Oid::parse(object)?);
            }
        }
    }
    Ok(ids)
}

#[cfg(test)]
#[path = "vouched_tests.rs"]
mod tests;
