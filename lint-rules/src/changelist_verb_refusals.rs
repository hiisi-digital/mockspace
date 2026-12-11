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
use crate::src_layout::{self, Differs, RefFiles, SrcLayout};
use crate::{View, changelist_doc_gate, changelist_lock, changelist_required};

/// The design-round gate that refuses a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// `changelist-required`: source needs an open src changelist.
    Required,
    /// `changelist-doc-gate`: a doc template is edited only in the doc window.
    DocGate,
    /// `changelist-lock`: what a lock froze is not edited.
    Lock,
}

impl Gate {
    /// The name of the lint.
    pub const fn name(self) -> &'static str {
        match self {
            Gate::Required => "changelist-required",
            Gate::DocGate => "changelist-doc-gate",
            Gate::Lock => "changelist-lock",
        }
    }
}

impl std::fmt::Display for Gate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Whose work a refused file is, which decides what the author does with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// Source of the plan.
    Source,
    /// A design template.
    Template,
}

/// A file one of the gates refuses in a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRefusal {
    /// The path, relative to the mock directory.
    pub file: String,
    /// How it differs from `HEAD`.
    pub how:  Differs,
    /// The lint that refuses it.
    pub gate: Gate,
    /// Whether it is source or a template, as the gate that refuses it already told them apart.
    pub work: Work,
}

/// The changelists of the round in `design_rounds` that differ from `HEAD`, each with how:
/// staged, unstaged or untracked. A changelist a transition left under two names differs, since
/// the name it made is not in `HEAD`.
pub fn changelists_differing_from_head(
    view: &View<'_>,
    mock_dir: &Path,
    design_rounds: &Path,
) -> Vec<(String, Differs)> {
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
            Gate::Required,
            Work::Source,
        ),
        (
            changelist_doc_gate::refused_in(view, mock_dir, src_dirs, refs, phase),
            Gate::DocGate,
            Work::Template,
        ),
        (frozen.docs, Gate::Lock, Work::Template),
        (frozen.sources, Gate::Lock, Work::Source),
    ];
    let mut refused: Vec<GateRefusal> = Vec::new();
    for (files, gate, work) in found {
        for (file, how) in files {
            if !refused.iter().any(|r| r.file == file) {
                refused.push(GateRefusal {
                    file,
                    how,
                    gate,
                    work,
                });
            }
        }
    }
    refused
}

#[cfg(test)]
#[path = "changelist_verb_refusals_tests.rs"]
mod tests;
