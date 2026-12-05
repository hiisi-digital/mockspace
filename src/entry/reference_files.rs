//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a run reads for references to rows, and what it finds in them.
//!
//! A finding of an unresolved reference blocks only the run that changes the file it stands in, so
//! a run that changes files reads those of them that hold references, and a run that changes
//! nothing, or whose changes git could not say, reads every one under the mock directory and prints
//! warnings. The cost of the commit and push gates is then bounded by the change, whatever the size
//! of the tree.
//!
//! What holds references: the templates (`*.md.tmpl`) and the markdown documents under the mock
//! directory that the engine did not write, other than the agent templates under `agent/`. A page
//! under the docs directory that the engine did not write is not read: a page teaching the syntax
//! carries references that resolve to nothing as its examples.

use std::path::{Path, PathBuf};

use super::registry_scope::Changed;
use crate::config::Config;
use crate::registry::{self, Reading, References, RegistryFinding, Resolver, TextView};

/// The findings for every reference to a row in the files `changed` makes this run read that
/// answers nothing.
pub(crate) fn findings(
    cfg: &Config,
    registry: &registry::Registry<registry::Closed>,
    view: &TextView,
    changed: &Changed,
) -> Vec<RegistryFinding> {
    let files = match changed {
        Changed::Files(paths) => {
            paths
                .iter()
                .filter(|p| holds_references(cfg, p))
                .cloned()
                .collect()
        },
        Changed::NotCommit | Changed::Unknown => every_file(cfg),
    };
    if files.is_empty() {
        return Vec::new();
    }
    let resolver = Resolver::for_env(registry, cfg);
    let references = References::new(&resolver, view, registry::RegistryEnv::roots(cfg));
    let mut out = Vec::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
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

/// Every file under the mock directory that holds references, in order.
fn every_file(cfg: &Config) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut pending = vec![cfg.mock_dir.clone()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if path.is_dir() {
                if name != "target" && !name.starts_with('.') {
                    pending.push(path);
                }
            } else if holds_references(cfg, &path) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
