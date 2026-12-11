//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a verb that renames changelists refuses before it moves anything.
//!
//! Two things stop such a verb. A changelist of the round that differs from `HEAD` is one the next
//! commit refuses once it is renamed, so it is committed first. And a file that one of the three
//! design-round gates would refuse in the phase the verb leads to is refused here too, by asking
//! the gates themselves with that phase, so the verb and the commit name the same files.

use std::path::{Path, PathBuf};

use crate::changelist_helpers::{ChangelistName, Phase};
use crate::src_layout::{self, RefFiles, SrcLayout};
use crate::{View, changelist_doc_gate, changelist_lock, changelist_required};

/// A file one of the gates refuses in a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRefusal {
    /// The path, relative to the mock directory.
    pub file: String,
    /// How it differs from `HEAD`: staged, unstaged or untracked.
    pub how:  String,
    /// The lint that refuses it.
    pub gate: &'static str,
}

/// The changelists of the round in `design_rounds` that differ from `HEAD`, each with how:
/// staged, unstaged or untracked. A changelist a transition left under two names differs, since
/// the name it made is not in `HEAD`.
pub fn changelists_differing_from_head(
    view: &View<'_>,
    mock_dir: &Path,
    design_rounds: &Path,
) -> Vec<(String, String)> {
    let layout = SrcLayout::new(mock_dir, &[design_rounds.to_path_buf()]);
    src_layout::changed_files(view, mock_dir, &layout, &src_layout::NO_REF_FILES, |file| {
        let name = file.rsplit('/').next().unwrap_or(file);
        ChangelistName::parse(name).is_some()
    })
}

/// The files `changelist-required`, `changelist-doc-gate` and `changelist-lock` would refuse with
/// the round in `phase`, each once, under the first of the three that names it.
pub fn gate_refusals(
    view: &View<'_>,
    mock_dir: &Path,
    src_dirs: &[PathBuf],
    refs: &RefFiles,
    phase: Phase,
) -> Vec<GateRefusal> {
    let frozen = changelist_lock::frozen_in(view, mock_dir, src_dirs, refs, phase);
    let found = [
        (
            changelist_required::refused_in(view, mock_dir, src_dirs, refs, phase),
            "changelist-required",
        ),
        (
            changelist_doc_gate::refused_in(view, mock_dir, src_dirs, refs, phase),
            "changelist-doc-gate",
        ),
        (frozen.docs, "changelist-lock"),
        (frozen.sources, "changelist-lock"),
    ];
    let mut refused: Vec<GateRefusal> = Vec::new();
    for (files, gate) in found {
        for (file, how) in files {
            if !refused.iter().any(|r| r.file == file) {
                refused.push(GateRefusal {
                    file,
                    how,
                    gate,
                });
            }
        }
    }
    refused
}
