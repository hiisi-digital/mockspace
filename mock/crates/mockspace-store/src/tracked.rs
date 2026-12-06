//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tracked files of a store and the blob id of each, as git gives them.
//!
//! A directory in a work tree answers from git's index, which holds every tracked path with the
//! id of what was last staged. The files the work tree changed since are the only ones whose id is
//! not in it, and git hashes those, so this process reads none of them. A file deleted from the
//! work tree is no file of the store; a file a sparse or skip-worktree checkout keeps off the disk
//! keeps the id its index holds, since git reports it neither changed nor deleted. A tracked link
//! to a directory is one entry to git, and the files reached through it are listed with ids git
//! hashes from their bytes, as the directory walk has always walked into such a link.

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

/// The tracked files under the directory `root` with their ids, or `None` where `root` is not a
/// directory of a work tree.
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
    let staged = git.must(&["ls-files", "-s", "-z", "--", "."], &[], None)?;
    let mut ids: BTreeMap<String, Oid> = BTreeMap::new();
    let mut hash: BTreeSet<String> = BTreeSet::new();
    let mut links: Vec<String> = Vec::new();
    for entry in entries(&staged.stdout)? {
        // `<mode> SP <object> SP <stage> TAB <path>`
        let Some((meta, path)) = entry.split_once('\t') else { continue };
        let mut parts = meta.split(' ');
        let (mode, object, stage) = (parts.next(), parts.next(), parts.next());
        match (mode, object, stage) {
            (Some("120000"), ..) => links.push(path.to_owned()),
            (Some("160000"), ..) => {},
            (_, Some(object), Some("0")) => {
                ids.insert(path.to_owned(), Oid::parse(object)?);
            },
            // a path in conflict holds what the work tree holds, markers and all
            _ => {
                hash.insert(path.to_owned());
            },
        }
    }
    let changed = git.must(&["ls-files", "-m", "-z", "--", "."], &[], None)?;
    hash.extend(entries(&changed.stdout)?.into_iter().map(str::to_owned));
    let deleted = git.must(&["ls-files", "-d", "-z", "--", "."], &[], None)?;
    for path in entries(&deleted.stdout)? {
        hash.remove(path);
        ids.remove(path);
    }
    for link in links {
        let full = root.join(&link);
        if std::fs::metadata(&full).is_ok_and(|m| m.is_dir()) {
            let mut inner = Vec::new();
            crate::dir::walk(&full, &full, &mut Vec::new(), &mut inner)?;
            hash.extend(inner.into_iter().map(|p| format!("{link}/{p}")));
        } else if full.is_file() {
            hash.insert(link);
        }
    }
    hash.retain(|p| under(p, prefix));
    ids.retain(|p, _| under(p, prefix));
    for (path, id) in hashed(&git, root, &hash)? {
        ids.insert(path, id);
    }
    Ok(Some(ids))
}

/// The blob id of each of `paths` as it stands on the disk, hashed by git with the filters it
/// would stage it through.
fn hashed(
    git: &Git,
    root: &Path,
    paths: &BTreeSet<String>,
) -> Result<Vec<(String, Oid)>, StoreError> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(p) = paths.iter().find(|p| p.contains('\n')) {
        return Err(StoreError::InvalidPath {
            path: p.clone(),
            why:  "holds a line break, which git reads a list of paths by",
        });
    }
    // git reads a listed path from the top of the work tree, not from where it was run
    let list: String = paths
        .iter()
        .map(|p| format!("{}\n", root.join(p).display()))
        .collect();
    let out = git.must(
        &["hash-object", "--stdin-paths"],
        &[],
        Some(list.as_bytes()),
    )?;
    let text = String::from_utf8_lossy(&out.stdout);
    let oids: Vec<&str> = text.lines().collect();
    if oids.len() != paths.len() {
        return Err(StoreError::Git {
            command: "hash-object --stdin-paths".to_owned(),
            detail:  format!("gave {} ids for {} paths", oids.len(), paths.len()),
        });
    }
    paths
        .iter()
        .zip(oids)
        .map(|(p, o)| Ok((p.clone(), Oid::parse(o)?)))
        .collect()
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

#[cfg(test)]
#[path = "tracked_tests.rs"]
mod tests;
