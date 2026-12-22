//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which registry findings gate a run: the one function that decides it.
//!
//! A reference to a row (a row citing a retired or absent row, a template citing one) gates only
//! the run that changes the file holding the citation. The commit gate changes the staged files,
//! the push gate the files of the commits not yet on any remote, and any other run changes
//! nothing, so there the finding is a warning. A row can then be retired while source still cites
//! it, and the error arrives with the commit that next touches the citing file.
//!
//! The scope is a property of the finding, set where it is made (`RegistryFinding::gate`), and
//! nothing is inferred from whether it names a file. Every other finding (duplicate identifiers,
//! cycles, provenance, declarations, values) is `GateScope::Always` and gates every run.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::LintMode;
use crate::registry::{GateScope, RegistryFinding};

/// What the run knows about the files it is judging.
#[derive(Debug)]
pub(crate) enum Changed {
    /// Neither the commit nor the push gate. No change is being judged, so no row reference gates.
    NotCommit,
    /// The files the run changes, as absolute paths: staged for a commit, in the unpushed commits
    /// for a push.
    Files(Vec<PathBuf>),
    /// A commit or push run, and git could not say what changes. A check that could not run is
    /// not a check that passed, so every finding gates.
    Unknown,
}

impl Changed {
    /// The scope of a run, for the index the hook that started it was given.
    pub(crate) fn of_run(mode: LintMode, repo_root: &Path) -> Self {
        Self::of_run_with_index(
            mode,
            repo_root,
            super::env::hook_index_file().map(Path::new),
        )
    }

    /// The scope of a run. `index` is the `GIT_INDEX_FILE` of the hook: under `git commit -a` or
    /// `git commit <path>` git commits a temporary index and leaves `.git/index` as it was, so the
    /// commit's files are only in the one it hands the hook. A relative one is relative to the top
    /// of the work tree.
    pub(crate) fn of_run_with_index(
        mode: LintMode,
        repo_root: &Path,
        index: Option<&Path>,
    ) -> Self {
        let paths = match mode {
            LintMode::Commit => {
                git_paths(
                    repo_root,
                    &["diff", "--cached", "--name-only", "-z", "--no-renames", "--relative"],
                    index.map(|i| repo_root.join(i)),
                )
            },
            // A merge commit lists no file unless asked, so the first parent's diff is asked for:
            // what the merge brought in.
            LintMode::Push => {
                git_paths(
                    repo_root,
                    &[
                        "log",
                        "--name-only",
                        "--format=",
                        "-z",
                        "--no-renames",
                        "--relative",
                        "--diff-merges=first-parent",
                        "HEAD",
                        "--not",
                        "--remotes",
                    ],
                    None,
                )
            },
            LintMode::Build => return Self::NotCommit,
        };
        match paths {
            Some(paths) => Self::Files(paths),
            None => Self::Unknown,
        }
    }
}

/// What a finding does to the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    Error,
    Warning,
}

/// The only place the severity of a registry finding is decided, shared by the plain run, the
/// commit gate and the push gate.
pub(crate) fn verdict(f: &RegistryFinding, changed: &Changed) -> Verdict {
    let GateScope::WhenChanged(file) = &f.gate else {
        return Verdict::Error;
    };
    match changed {
        Changed::NotCommit => Verdict::Warning,
        Changed::Unknown => Verdict::Error,
        Changed::Files(paths) if paths.iter().any(|p| p == file) => Verdict::Error,
        Changed::Files(_) => Verdict::Warning,
    }
}

/// The files a git listing names, absolute. `None` when git cannot say.
fn git_paths(repo_root: &Path, args: &[&str], index: Option<PathBuf>) -> Option<Vec<PathBuf>> {
    let mut git = Command::new("git");
    git.arg("-C").arg(repo_root).args(args);
    if let Some(index) = index {
        git.env("GIT_INDEX_FILE", index);
    }
    let out = git.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let mut paths: Vec<PathBuf> = String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .map(|p| p.trim_matches('\n'))
        .filter(|p| !p.is_empty())
        .map(|p| repo_root.join(p))
        .collect();
    paths.sort();
    paths.dedup();
    Some(paths)
}

/// Prints each finding at the level its verdict gives, records it in the findings file a gate hook
/// names (so the hook's report names what the registry check refused on), and returns
/// `(gated, demoted)`.
pub(crate) fn report(
    findings: impl IntoIterator<Item = RegistryFinding>,
    changed: &Changed,
) -> (usize, usize) {
    report_into(
        findings,
        changed,
        crate::gate_report::findings_file().as_deref(),
    )
}

/// [`report`], recording into `sink`, the findings file a hook named, where there is one.
pub(crate) fn report_into(
    findings: impl IntoIterator<Item = RegistryFinding>,
    changed: &Changed,
    sink: Option<&Path>,
) -> (usize, usize) {
    let findings: Vec<RegistryFinding> = findings.into_iter().collect();
    if let Some(file) = sink {
        crate::gate_report::record_at(file, &gate_findings(&findings, changed));
    }
    let (mut gated, mut demoted) = (0, 0);
    for f in &findings {
        let level = verdict(f, changed);
        match level {
            Verdict::Error => gated += 1,
            Verdict::Warning => demoted += 1,
        }
        eprintln!("{}", printed(f, level));
    }
    (gated, demoted)
}

/// The records of a gate hook's findings file for `findings`: the severity its verdict gives, the
/// kind, `<file>:<line>` where it names a file (`-:0` where it does not), and the message.
pub(crate) fn gate_findings(
    findings: &[RegistryFinding],
    changed: &Changed,
) -> Vec<crate::gate_report::Finding> {
    findings
        .iter()
        .map(|f| {
            crate::gate_report::Finding {
                severity: match verdict(f, changed) {
                    Verdict::Error => "error",
                    Verdict::Warning => "warn",
                }
                .to_string(),
                kind:     f.kind.to_string(),
                location: match &f.source {
                    Some(file) => format!("{}:{}", file.display(), f.line.unwrap_or(0)),
                    None => "-:0".to_string(),
                },
                message:  f.message.clone(),
            }
        })
        .collect()
}

/// The one printed line of a finding: `  ERROR [kind] file:line: message`, or `warning` for one
/// that does not block, with ` file` where it has no line and no place where it has no file.
pub(crate) fn printed(f: &RegistryFinding, level: Verdict) -> String {
    let label = match level {
        Verdict::Error => "ERROR",
        Verdict::Warning => "warning",
    };
    let at = match (&f.source, f.line) {
        (Some(file), Some(line)) => format!(" {}:{line}", file.display()),
        (Some(file), None) => format!(" {}", file.display()),
        (None, _) => String::new(),
    };
    format!("  {label} [{}]{at}: {}", f.kind, f.message)
}

/// The findings for the references of one generated document that resolved to nothing and were
/// rendered literally, `found` as the generation's scan gives them, braces included.
///
/// A reference to a row gates the run that changes `template`, the document's template, as a row
/// citing a missing row does; a computed document has no template, and its findings gate every
/// run. A row reference is one into a declared namespace under the standard, with its root read in
/// the host's naming (`ember-renderer::a_row`), or one the reference migration reads as a row
/// reference in the spelling before the standard and rewrites, which keeps the scope it had then,
/// which the design holds as provisional. Everything else, a crate, an undeclared namespace, a text
/// neither reading takes and the migration does not rewrite into a row reference, is a defect of
/// the document itself and gates every run. A group holding a text neither reading takes says how
/// a repository in the older spelling is migrated.
pub(crate) fn dangling(
    file: &str,
    found: &[&str],
    template: Option<&Path>,
    namespaces: &std::collections::BTreeSet<&str>,
) -> Vec<RegistryFinding> {
    let inner = |e: &str| {
        e.trim_matches(|c: char| c == '{' || c == '}')
            .trim()
            .to_owned()
    };
    let is_row_ref = |e: &&str| {
        let text = inner(e);
        crate::registry::root(&text).is_some_and(|r| namespaces.contains(r))
            || mockspace_registry::legacy_refs::legacy_row_namespace(&text, namespaces).is_some()
    };
    let (rows, rest): (Vec<&str>, Vec<&str>) = found.iter().copied().partition(is_row_ref);
    let mut out = Vec::new();
    for (to_rows, group) in [(true, rows), (false, rest)] {
        if group.is_empty() {
            continue;
        }
        let mut shown = group.clone();
        shown.sort_unstable();
        shown.dedup();
        shown.truncate(4);
        let gate = match (template, to_rows) {
            (Some(t), true) => GateScope::WhenChanged(t.to_path_buf()),
            _ => GateScope::Always,
        };
        let refused = group.iter().any(|e| {
            crate::registry::placeholder_exprs(e)
                .iter()
                .any(|(_, inner)| {
                    matches!(
                        crate::registry::FileRef::read(inner),
                        Err(crate::registry::NotAReference::Syntax(_))
                    ) && crate::registry::names(inner).is_err()
                })
        });
        let hint = if refused {
            format!(
                " Some are not references under the letkajenkka standard; `cargo mock migrate {}` rewrites a \
                 repository written in the spelling before it.",
                crate::registry::MIGRATION
            )
        } else {
            String::new()
        };
        out.push(RegistryFinding {
            kind: "dangling-reference",
            message: format!(
                "{file}: {} reference(s) resolved to nothing and were rendered literally ({}). A reference \
                 that resolves to nothing is worse than prose, because it looks checked.{hint}",
                group.len(),
                shown.join(", ")
            ),
            source: template.map(Path::to_path_buf),
            line: None,
            gate,
        });
    }
    out
}
