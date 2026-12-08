//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where cargo puts the workspace of a directory, asked of cargo.
//!
//! Every cargo this engine runs has the mock directory as its working directory, and cargo
//! finds the workspace in the directories above it. A repository may therefore keep its
//! workspace manifest at its root and have no `Cargo.toml` under `mock/`. What a manifest says
//! about its members, by path, by glob, with `exclude`, as a package that is also a workspace,
//! is cargo's to decide, and reading the text of it for the answer was wrong on real manifests.
//! The two questions here are put to cargo and the answers are read as cargo gives them.

use std::path::{Path, PathBuf};

use super::cargo;

/// What cargo prints when a crate sits inside a workspace directory, is not a member and is not
/// excluded, so that it cannot be built where it is.
pub(crate) const NOT_IN_WORKSPACE: &str = "believes it's in a workspace when it's not";

/// Where cargo puts the workspace of a directory, as far as the repository goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Located {
    /// The workspace's manifest, inside the repository.
    Within(PathBuf),
    /// A manifest cargo names that lies outside the repository, which is not taken.
    Outside(PathBuf),
    /// Cargo names no workspace.
    Nothing,
}

/// The workspace manifest cargo names from `mock_dir`, with `repo_root` as the bound.
///
/// Where cargo fails and `mock_dir` holds a `Cargo.toml`, that file is the answer, so the run
/// that follows is cargo's own and it says in its words why the manifest does not load. Where
/// it fails and there is none, there is nothing.
pub(crate) fn locate(mock_dir: &Path, repo_root: &Path) -> Located {
    match workspace_manifest(mock_dir) {
        Ok(manifest) => within(manifest, repo_root),
        Err(_) if mock_dir.join("Cargo.toml").is_file() => {
            Located::Within(mock_dir.join("Cargo.toml"))
        },
        Err(_) => Located::Nothing,
    }
}

/// Whether cargo refuses the crate in `crate_dir` where it sits, asked from that directory.
///
/// Any other failure, a manifest that does not parse for one, is not a refusal: the crate is
/// run, and cargo reports what is wrong with it.
pub(crate) fn refuses_where_it_sits(crate_dir: &Path) -> bool {
    workspace_manifest(crate_dir).is_err_and(|stderr| stderr.contains(NOT_IN_WORKSPACE))
}

/// `cargo locate-project --workspace` from `dir`: the manifest, or what cargo wrote to stderr.
fn workspace_manifest(dir: &Path) -> Result<PathBuf, String> {
    let out = cargo(dir, &[
        "locate-project",
        "--workspace",
        "--message-format",
        "plain",
    ])
    .output()
    .map_err(|e| format!("could not run cargo locate-project: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        return Err("cargo locate-project printed no path".to_string());
    }
    Ok(PathBuf::from(path))
}

/// `manifest` as a [`Located`], bounded by `repo_root`, both with their links resolved.
fn within(manifest: PathBuf, repo_root: &Path) -> Located {
    let resolved = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    if resolved(&manifest).starts_with(resolved(repo_root)) {
        Located::Within(manifest)
    } else {
        Located::Outside(manifest)
    }
}

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
