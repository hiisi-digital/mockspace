//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a run reads for references to rows, and what it finds in them.
//!
//! Every run reads every file that holds references, whatever the run changes: a reference that
//! answers nothing blocks every run, so a row cannot be deleted or renamed while a template or a
//! document still cites it. The files are the ones git tracks, listed once, as the index of the run
//! holds them, so a file staged and not yet committed is read and a file that is untracked or
//! ignored is not. A directory is never walked, so a link to one is not followed, and an entry git
//! lists as a link is not read. A file is read whole, whatever its size, and one that is not UTF-8
//! text is not a document and is not read.
//!
//! What holds references: the templates (`*.md.tmpl`) and the markdown documents under the mock
//! directory that the engine did not write, other than the agent templates under `agent/`. A page
//! under the docs directory that the engine did not write is not read: a page teaching the syntax
//! carries references that resolve to nothing as its examples.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::Config;
use crate::registry::{self, Reading, References, RegistryFinding, Resolver, TextView};

/// The findings for every reference to a row, in every file of the run, that answers nothing.
pub(crate) fn findings(
    cfg: &Config,
    registry: &registry::Registry<registry::Closed>,
    view: &TextView,
) -> Vec<RegistryFinding> {
    let index = super::env::hook_index_file().map(|i| cfg.repo_root.join(i));
    let files = match tracked(&cfg.repo_root, &cfg.mock_dir, index.as_deref()) {
        Ok(files) => {
            files
                .into_iter()
                .filter(|f| holds_references(cfg, f))
                .collect::<Vec<_>>()
        },
        Err(why) => {
            return vec![RegistryFinding {
                kind:    "references-not-read",
                message: format!(
                    "the templates and documents were not read for references, because {why}"
                ),
                source:  None,
                line:    None,
            }];
        },
    };
    if files.is_empty() {
        return Vec::new();
    }
    let resolver = Resolver::for_env(registry, cfg);
    let references = References::new(&resolver, view, registry::RegistryEnv::roots(cfg));
    let mut out = Vec::new();
    for file in files {
        if std::fs::symlink_metadata(&file).is_ok_and(|m| !m.is_file()) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&file) else { continue };
        let Ok(text) = String::from_utf8(bytes) else { continue };
        let reading = if is_template(&file) { Reading::Template } else { Reading::Document };
        if reading == Reading::Document && crate::render_design::is_generated(&text) {
            continue;
        }
        out.extend(references.in_text(&file, &text, reading));
    }
    out
}

fn is_template(path: &Path) -> bool {
    path.to_string_lossy().ends_with(".md.tmpl")
}

/// Whether `path` is a file whose text is read for references: a template or a markdown document
/// under the mock directory, and not one of the agent templates.
fn holds_references(cfg: &Config, path: &Path) -> bool {
    let name = path.to_string_lossy();
    (name.ends_with(".md") || name.ends_with(".md.tmpl"))
        && path.starts_with(&cfg.mock_dir)
        && !path.starts_with(cfg.mock_dir.join("agent"))
}

/// The files git tracks under `under`, as absolute paths in order, in the index `index` where the
/// run was started by a hook that has one, else the repository's. An entry git lists as a link or
/// as another repository is left out: only what is a file of this one is read.
///
/// # Errors
///
/// Why git could not list them: a check that could not run is not a check that passed.
pub(crate) fn tracked(
    root: &Path,
    under: &Path,
    index: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let under = under.strip_prefix(root).unwrap_or(Path::new("."));
    let under = if under.as_os_str().is_empty() { Path::new(".") } else { under };
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--stage", "--"])
        .arg(under);
    if let Some(index) = index {
        git.env("GIT_INDEX_FILE", index);
    }
    let out = git
        .output()
        .map_err(|e| format!("git could not be run: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git does not list the files of {}: {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut paths: Vec<PathBuf> = out
        .stdout
        .split(|b| *b == 0)
        .filter_map(|record| {
            let record = std::str::from_utf8(record).ok()?;
            let (meta, path) = record.split_once('\t')?;
            let mode = meta.split(' ').next()?;
            (mode != "120000" && mode != "160000").then(|| root.join(path))
        })
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}
