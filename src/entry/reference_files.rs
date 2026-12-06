//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a run reads for references to rows, and what it finds in them.
//!
//! Every run reads every file that holds references, whatever the run changes: a reference that
//! answers nothing blocks every run, so a row cannot be deleted or renamed while a template or a
//! document still cites it. The files are the ones git tracks, listed once from the index of the
//! run, so a file staged and not yet committed is read and a file that is untracked or ignored is
//! not, and the files the data refs hold, which git does not track. Their text is read from the
//! working tree, as every gate of the engine reads it. A directory is never walked. A file is read
//! whole, whatever its size.
//!
//! A link is read as the file it reaches when that is a file git tracks in the same tree, under the
//! file's own path, and says nothing of its own; a link to anything else is reported as not read. A
//! file the listing names that cannot be read where it says it is, missing from the working tree,
//! or with a path or a text that is not UTF-8, is reported as not read: a check that could not read
//! a file has not passed it.
//!
//! What holds references: the templates (`*.md.tmpl`) and the markdown documents under the mock
//! directory and the docs directory that the engine did not write.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use mockspace_lint_rules::src_layout::RefFiles;

use crate::config::Config;
use crate::registry::{self, References, RegistryFinding, Resolver, TextView};

/// The findings for every reference to a row, in every file of the run, that answers nothing, and
/// for every such file that could not be read. `held` is what the data refs hold where the run
/// already asked them; where it did not, they are listed here, with no edit of an instance copied.
pub(crate) fn findings(
    cfg: &Config,
    registry: &registry::Registry<registry::Closed>,
    view: &TextView,
    held: Option<&RefFiles>,
) -> Vec<RegistryFinding> {
    let asked;
    let held = match held {
        Some(held) => Ok(held),
        None => {
            asked = crate::data_refs::held_files(cfg);
            asked.as_ref().map_err(String::as_str)
        },
    };
    let index = super::env::hook_index_file().map(|i| cfg.repo_root.join(i));
    let under = [cfg.mock_dir.as_path(), cfg.docs_dir.as_path()];
    let listed = match tracked(&cfg.repo_root, &under, index.as_deref()) {
        Ok(listed) => listed,
        Err(why) => return vec![not_read(None, &why)],
    };
    let mut out: Vec<RegistryFinding> = listed
        .not_utf8
        .iter()
        .filter(|name| holds_references(name))
        .map(|name| not_read(Some(&cfg.repo_root.join(name)), "its path is not UTF-8"))
        .collect();
    let mut files: BTreeSet<PathBuf> = listed
        .files
        .into_iter()
        .filter(|f| holds_references(&f.to_string_lossy()))
        .collect();
    match held {
        Ok(held) => {
            for rel in held.held.iter().filter(|p| holds_references(p)) {
                let file = cfg.mock_dir.join(rel);
                // A file the instance removed is held at the commit the instance is at, and is no
                // longer one to read.
                if held.changed.contains(rel) && std::fs::symlink_metadata(&file).is_err() {
                    continue;
                }
                files.insert(file);
            }
        },
        Err(why) => {
            out.push(not_read(
                None,
                &format!("the data refs could not say which files they hold: {why}"),
            ));
        },
    }
    if files.is_empty() {
        return out;
    }
    let resolver = Resolver::for_env(registry, cfg);
    let references = References::new(&resolver, view, registry::RegistryEnv::roots(cfg));
    let mut reached = BTreeSet::new();
    for file in &files {
        match std::fs::symlink_metadata(file) {
            Ok(m) if m.file_type().is_symlink() => {
                match reaches(&cfg.repo_root, index.as_deref(), file) {
                    Ok(target) if holds_references(&target.to_string_lossy()) => {
                        reached.insert(target);
                    },
                    Ok(_) => {},
                    Err(why) => out.push(not_read(Some(file), &why)),
                }
            },
            Ok(_) => out.extend(read(&references, file)),
            Err(_) => {
                out.push(not_read(
                    Some(file),
                    "it is not in the working tree: deleted, or left out by a sparse checkout",
                ));
            },
        }
    }
    for target in reached.difference(&files) {
        out.extend(read(&references, target));
    }
    out
}

/// What reading `file`, a file of the working tree, finds: its references that answer nothing, or
/// why it could not be read.
fn read(references: &References<'_>, file: &Path) -> Vec<RegistryFinding> {
    if !std::fs::metadata(file).is_ok_and(|m| m.is_file()) {
        return vec![not_read(Some(file), "it is no file in the working tree")];
    }
    let text = match std::fs::read(file) {
        Ok(bytes) => {
            match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => return vec![not_read(Some(file), "its text is not UTF-8")],
            }
        },
        Err(e) => return vec![not_read(Some(file), &format!("it could not be read: {e}"))],
    };
    if !is_template(file) && crate::render_design::is_generated(&text) {
        return Vec::new();
    }
    references.in_text(file, &text)
}

/// The file the link `link` reaches, when it is a file git tracks in the tree of `root`, in the
/// index `index` where the run has one.
///
/// # Errors
///
/// Why the link is not read: what it reaches is outside the tree, nothing, a directory, or no file
/// git tracks.
fn reaches(root: &Path, index: Option<&Path>, link: &Path) -> Result<PathBuf, String> {
    let shown = std::fs::read_link(link)
        .map_or_else(|_| "nothing".to_string(), |t| t.display().to_string());
    let no = |what: &str| format!("it is a link to `{shown}`, {what}");
    let target = std::fs::canonicalize(link).map_err(|_| no("which reaches nothing"))?;
    let tree = std::fs::canonicalize(root)
        .map_err(|e| no(&format!("and the tree could not be read: {e}")))?;
    let rel = target
        .strip_prefix(&tree)
        .map_err(|_| no("which is outside the tree"))?;
    if !target.is_file() {
        return Err(no("which is no file"));
    }
    let listed = tracked(root, &[root.join(rel).as_path()], index).map_err(|why| no(&why))?;
    if listed.files.iter().any(|f| *f == root.join(rel)) {
        Ok(root.join(rel))
    } else {
        Err(no("which is no file git tracks"))
    }
}

/// The finding for a file, or for the listing where `file` is none, that was not read.
fn not_read(file: Option<&Path>, why: &str) -> RegistryFinding {
    RegistryFinding {
        kind:    "references-not-read",
        message: match file {
            Some(_) => format!("not read for references, because {why}"),
            None => {
                format!("the templates and documents were not read for references, because {why}")
            },
        },
        source:  file.map(Path::to_path_buf),
        line:    None,
    }
}

fn is_template(path: &Path) -> bool {
    path.to_string_lossy().ends_with(".md.tmpl")
}

/// Whether a file of this name holds references: a template or a markdown document.
fn holds_references(name: &str) -> bool {
    name.ends_with(".md") || name.ends_with(".md.tmpl")
}

/// What git tracks under some directories: the files, links among them, as absolute paths in
/// order, and the names it lists whose path is not UTF-8, as git spells them.
#[derive(Debug, Default)]
pub(crate) struct Tracked {
    pub(crate) files:    Vec<PathBuf>,
    pub(crate) not_utf8: Vec<String>,
}

/// The files git tracks under each of `under`, in the index `index` where the run was started by a
/// hook that has one, else the repository's. An entry git lists as another repository is left out:
/// only what is a file or a link of this one is listed.
///
/// # Errors
///
/// Why git could not list them: a check that could not run is not a check that passed.
pub(crate) fn tracked(
    root: &Path,
    under: &[&Path],
    index: Option<&Path>,
) -> Result<Tracked, String> {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--stage", "--"]);
    for dir in under {
        let rel = dir.strip_prefix(root).unwrap_or(Path::new("."));
        git.arg(if rel.as_os_str().is_empty() { Path::new(".") } else { rel });
    }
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
    let mut files = BTreeSet::new();
    let mut not_utf8 = BTreeSet::new();
    for record in out.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let Some(tab) = record.iter().position(|b| *b == b'\t') else { continue };
        let (meta, path) = (&record[.. tab], &record[tab + 1 ..]);
        let mode = meta.split(|b| *b == b' ').next().unwrap_or_default();
        if mode == b"160000" {
            continue;
        }
        match std::str::from_utf8(path) {
            Ok(path) => {
                files.insert(root.join(path));
            },
            Err(_) => {
                not_utf8.insert(String::from_utf8_lossy(path).into_owned());
            },
        }
    }
    Ok(Tracked {
        files:    files.into_iter().collect(),
        not_utf8: not_utf8.into_iter().collect(),
    })
}
