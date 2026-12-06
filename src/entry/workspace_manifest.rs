//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which manifest is the mock workspace's.
//!
//! Every cargo this engine runs has the mock directory as its working directory, and cargo finds
//! the workspace in the directories above it, so a repository may keep its workspace manifest at
//! its root and list its crates under `mock/crates/`. The verbs that only run cargo never needed
//! to know where the manifest lies. `mock test` does: it reads the manifest to decide whether
//! there is a members tree to run, and to decide whether a crate under `tools/` is one the
//! workspace lists. Asked only of `<mock>/Cargo.toml`, a repository with the manifest at its root
//! had no members tree and every tool crate reported as unreachable.

use std::path::{Path, PathBuf};

use crate::entry::cargo_gate::normalise_path;
use crate::entry::test::declares_its_own_workspace;

/// The manifest of the workspace the mock directory belongs to, or `None` where there is none.
///
/// In order: `<mock>/Cargo.toml` where it declares `[workspace]`; the nearest `Cargo.toml` above
/// the mock directory, up to and including the repository root, that declares `[workspace]` and
/// lists a member under the mock directory; `<mock>/Cargo.toml` where it declares no workspace,
/// a lone package, which `mock test` has always run where it sits.
///
/// A manifest above the repository root is never read. A root workspace that lists nothing under
/// the mock directory is not the mock's workspace: a launcher kept beside the mock tree is not
/// the members.
pub(crate) fn find(mock_dir: &Path, repo_root: &Path) -> Option<PathBuf> {
    let own = mock_dir.join("Cargo.toml");
    if declares_its_own_workspace(mock_dir) {
        return Some(own);
    }
    let above = mock_dir
        .ancestors()
        .skip(1)
        .take_while(|dir| dir.starts_with(repo_root))
        .find(|dir| declares_its_own_workspace(dir) && lists_a_member_under(dir, mock_dir));
    if let Some(dir) = above {
        return Some(dir.join("Cargo.toml"));
    }
    own.is_file().then_some(own)
}

/// Whether the workspace manifest in `dir` has a `members` entry at or below `mock_dir`.
///
/// Read as text: `mock/crates/*` and `mock/tools/one` both count, no glob is expanded, and
/// `exclude` is not read, so a crate cargo would leave out still makes the manifest the one.
fn lists_a_member_under(dir: &Path, mock_dir: &Path) -> bool {
    let Ok(rel) = mock_dir.strip_prefix(dir) else {
        return false;
    };
    let rel = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
        return false;
    };
    let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else {
        return false;
    };
    let Some(members) = doc
        .get("workspace")
        .and_then(|w| w.as_table_like())
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
    else {
        return false;
    };
    members
        .iter()
        .filter_map(|m| m.as_str())
        .map(normalise_path)
        .any(|m| m == rel || m.strip_prefix(rel.as_str()).is_some_and(|rest| rest.starts_with('/')))
}

#[cfg(test)]
#[path = "workspace_manifest_tests.rs"]
mod tests;
