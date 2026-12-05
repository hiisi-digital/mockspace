//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files of a source, in an order that does not depend on the disk.

use std::fs;
use std::path::Path;

use crate::config::Source;
use crate::row::Refusal;

/// The files of `source` under `root`, from the root, sorted: every file below the source's
/// directory whose name ends as the source says. A directory that cannot be listed is a refusal.
pub(crate) fn files_of(root: &Path, source: &Source, refusals: &mut Vec<Refusal>) -> Vec<String> {
    let under = source.under().trim_matches('/');
    let rel = if under == "." { String::new() } else { under.to_string() };
    let mut out = Vec::new();
    walk(root, &rel, source, &mut out, refusals);
    out.sort();
    out
}

fn walk(
    root: &Path,
    rel: &str,
    source: &Source,
    out: &mut Vec<String>,
    refusals: &mut Vec<Refusal>,
) {
    let dir = if rel.is_empty() { root.to_path_buf() } else { root.join(rel) };
    let read = match fs::read_dir(&dir) {
        Ok(r) => r,
        Err(e) => {
            let shown = if rel.is_empty() { "." } else { rel };
            refusals.push(Refusal {
                file:   shown.to_string(),
                reason: format!("cannot list: {e}"),
            });
            return;
        },
    };
    for entry in read {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                refusals.push(Refusal {
                    file:   rel.to_string(),
                    reason: format!("cannot list: {e}"),
                });
                continue;
            },
        };
        let Ok(name) = entry.file_name().into_string() else {
            refusals.push(Refusal {
                file:   format!("{rel}/{}", entry.file_name().to_string_lossy()),
                reason: "a name that is not UTF-8".to_string(),
            });
            continue;
        };
        let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let linked = entry.file_type().is_ok_and(|t| t.is_symlink());
        let is_dir = fs::metadata(entry.path())
            .map(|m| m.is_dir())
            .unwrap_or(false);
        if linked && is_dir {
            // A link to a directory is never followed: one to a parent would give every row of
            // the tree again at each depth. A link to a file is read as the file.
            refusals.push(Refusal {
                file:   path,
                reason: "a link to a directory, which is not followed".to_string(),
            });
        } else if is_dir {
            walk(root, &path, source, out, refusals);
        } else if matches_extension(&name, source.extension()) {
            out.push(path);
        }
    }
}

fn matches_extension(name: &str, extension: &str) -> bool {
    if extension.is_empty() {
        !name.contains('.')
    } else {
        name.strip_suffix(extension)
            .is_some_and(|rest| rest.ends_with('.') && rest.len() > 1)
    }
}
