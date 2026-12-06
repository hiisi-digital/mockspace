//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a store can name by the id of their content without reading them, and the check of
//! bytes against an id, as git gives both.
//!
//! A directory in a work tree answers from git's index. The index vouches for a path only where
//! its entry is staged whole, it is a regular file, it carries neither the skip-worktree nor the
//! assume-unchanged flag (with either, git stops looking at the work tree, so its id says nothing
//! of the bytes on the disk), and git reports it neither changed nor deleted in the work tree. A
//! link, what is reached through one, a submodule's files, a path in conflict, and every file the
//! index does not hold are vouched for by nothing: they are read as they stand, as any file is.
//!
//! A commit vouches for every file of its tree. Whether bytes are an id's content is asked of
//! git's object store, every id of one question in one batch.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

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

/// The modes of a regular file in git's index.
const REGULAR: [&str; 2] = ["100644", "100755"];

/// The files under the directory `root` its work tree's index vouches for, with their ids, or
/// `None` where `root` is not a directory of a work tree.
pub(crate) fn of_dir(
    root: &Path,
    prefix: &str,
) -> Result<Option<BTreeMap<String, Oid>>, StoreError> {
    if !root.is_dir() {
        return Ok(None);
    }
    let git = Git::new(root.to_path_buf());
    if git.work_tree_top()?.is_none() {
        return Ok(None);
    }
    // `<tag> SP <mode> SP <object> SP <stage> TAB <path>`, the tag `H` for an entry git checks
    // against the work tree, `S` for skip-worktree, a lower case letter for assume-unchanged
    let staged = git.must(&["ls-files", "-s", "-v", "-z", "--", "."], &[], None)?;
    let mut ids: BTreeMap<String, Oid> = BTreeMap::new();
    let mut unsure: BTreeSet<String> = BTreeSet::new();
    for entry in entries(&staged.stdout)? {
        let Some((meta, path)) = entry.split_once('\t') else { continue };
        let mut parts = meta.split(' ');
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some("H"), Some(mode), Some(object), Some("0")) if REGULAR.contains(&mode) => {
                ids.insert(path.to_owned(), Oid::parse(object)?);
            },
            _ => {
                unsure.insert(path.to_owned());
            },
        }
    }
    for flag in ["-m", "-d"] {
        let out = git.must(&["ls-files", flag, "-z", "--", "."], &[], None)?;
        for path in entries(&out.stdout)? {
            ids.remove(path);
        }
    }
    // a path staged in several stages is listed once per stage: one unsure stage unvouches it
    for path in &unsure {
        ids.remove(path);
    }
    ids.retain(|p, _| under(p, prefix));
    Ok(Some(ids))
}

/// The files of the tree of `commit` under `prefix`, each with its blob id.
pub(crate) fn of_commit(
    git: &Git,
    commit: &str,
    prefix: &str,
) -> Result<BTreeMap<String, Oid>, StoreError> {
    let out = git.must(&["ls-tree", "-r", "-z", commit], &[], None)?;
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

/// For each of `claims`, whether its bytes are the content of its id in the object store `git`
/// runs in: one `cat-file --batch` for all of them. An id the store does not hold, or holds as
/// anything but a blob, is answered no.
pub(crate) fn confirm(git: &Git, claims: &[(&Oid, &[u8])]) -> Result<Vec<bool>, StoreError> {
    if claims.is_empty() {
        return Ok(Vec::new());
    }
    let asked: String = claims
        .iter()
        .map(|(id, _)| format!("{}\n", id.as_str()))
        .collect();
    let out = git.must(&["cat-file", "--batch"], &[], Some(asked.as_bytes()))?;
    let mut rest: &[u8] = &out.stdout;
    let mut answers = Vec::with_capacity(claims.len());
    for (_, bytes) in claims {
        let Some(end) = rest.iter().position(|b| *b == b'\n') else {
            return Err(short("cat-file --batch"));
        };
        let header = String::from_utf8_lossy(&rest[.. end]).into_owned();
        rest = &rest[end + 1 ..];
        // `<object> SP <type> SP <size>`, or `<object> SP missing`
        let mut parts = header.split(' ');
        let (kind, size) = (parts.nth(1), parts.next());
        let Some(size) = size.and_then(|s| s.parse::<usize>().ok()) else {
            answers.push(false);
            continue;
        };
        if rest.len() < size + 1 {
            return Err(short("cat-file --batch"));
        }
        answers.push(kind == Some("blob") && &rest[.. size] == *bytes);
        rest = &rest[size + 1 ..];
    }
    Ok(answers)
}

fn short(command: &str) -> StoreError {
    StoreError::Git {
        command: command.to_owned(),
        detail:  "gave fewer answers than it was asked".to_owned(),
    }
}

#[cfg(test)]
#[path = "vouched_tests.rs"]
mod tests;
