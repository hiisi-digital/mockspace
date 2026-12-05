//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one way registry files are written to a store.
//!
//! A write to a ref skips the commit gate, because nothing is committed in a work tree, so the
//! checks the gate runs over the registry data run here instead, before the write: the files are
//! read back through the carrier and the gather as the loader would read them, and the registry
//! they make must raise no finding
//! of [`validate`], [`validate_row_references`] or [`validate_provenance`] that the registry
//! before the write raised fewer times. A write that fails them is refused and no store
//! is touched. A finding the registry already had, as often as it had it, is not the write's,
//! and does not stop it. The dangling-reference scan
//! (`refs_unresolved`) reads the documents a generation run wrote, which the writer has no way to
//! render, so a row a document names can be removed by a write. A generation run (`cargo mock`)
//! reports it; a plain pre-commit or pre-push run is lint-only and never reaches it, a commit
//! that concludes a merge and the post-merge and post-rewrite hooks run generation and do, and a
//! write to a ref makes no commit. FIXME(9bf0671ca0e0): nothing checks it before a generation run.
//! (`a_known_gap_the_writer_lets_a_row_a_document_names_be_removed`)
//!
//! When another writer moves a ref first, the merge driver of registry files
//! (`merge`) is the race handler: it merges the file as it was when this write began,
//! as this write left it and as the winner left it, by row. The checks then run again on the
//! merged result, so a rebase cannot land what the first attempt would have been refused.

use std::collections::{BTreeMap, BTreeSet};

use mockspace_store::{Applied, Edit, MergeHook, MergeRefusal, Reader};

use super::stores::is_registry_file;
use super::*;
use crate::RegistryEnv;

/// One file of the registry and its text, `None` where it is not text.
type Files = Vec<(String, Option<String>)>;

/// A writer of one project's registry, with the checks of that project's config.
pub struct RegistryWriter<'a> {
    cfg:    &'a dyn RegistryEnv,
    stores: &'a RegistryStores,
}

impl<'a> RegistryWriter<'a> {
    pub fn new(cfg: &'a dyn RegistryEnv, stores: &'a RegistryStores) -> Self {
        Self {
            cfg,
            stores,
        }
    }

    /// Put (`Some`) or remove (`None`) the files at these paths under the registry root, as one
    /// write with `message`. Every path must be held by the same store.
    pub fn write(
        &self,
        changes: &[(String, Option<Vec<u8>>)],
        message: &str,
    ) -> Result<Applied, RegistryStoreError> {
        let (store, held, edit) = self.stores.edit_in(changes)?;
        let on_ref = held != ".";
        let changed: BTreeSet<String> = changes.iter().map(|(p, _)| p.clone()).collect();
        // A directory in the tree is checked by the commit gate over the whole registry, so a write
        // to it reads and checks only the files it touches, as `registry-append` always cost.
        let before = if on_ref {
            self.current(None)?
        } else {
            let mut files = Files::new();
            for rel in &changed {
                let text = self
                    .stores
                    .read(rel)?
                    .and_then(|b| String::from_utf8(b).ok());
                files.push((rel.clone(), text));
            }
            files
        };
        let base: BTreeMap<String, Option<String>> = before
            .iter()
            .filter(|(r, _)| changed.contains(r))
            .cloned()
            .collect();
        let after = overlay(before.clone(), changes);
        let old = self.problems(&before, &BTreeSet::new(), on_ref);
        let now = self.problems(&after, &changed, on_ref);
        refuse_new(&old, now)?;
        let hook = Race {
            writer: self,
            held: held.clone(),
            base,
            changed,
        };
        store.apply(&edit, message, &hook).map_err(|source| {
            RegistryStoreError::Store {
                held,
                source,
            }
        })
    }

    /// Every file of the registry. Where `tip` is given, the files it holds replace those the
    /// directory `held` stood for: the state a race was lost to.
    fn current(&self, tip: Option<(&str, &dyn Reader)>) -> Result<Files, RegistryStoreError> {
        let under = |held: &str, rel: &str| rel.starts_with(&format!("{held}/"));
        let mut out = Files::new();
        for rel in self.stores.files()? {
            if tip.is_some_and(|(held, _)| held != "." && under(held, &rel)) {
                continue;
            }
            let text = self
                .stores
                .read(&rel)?
                .and_then(|b| String::from_utf8(b).ok());
            out.push((rel, text));
        }
        if let Some((held, reader)) = tip.filter(|(h, _)| *h != ".") {
            let fail = |source| {
                RegistryStoreError::Store {
                    held: held.to_string(),
                    source,
                }
            };
            for inner in reader.list("").map_err(fail)? {
                let rel = format!("{held}/{inner}");
                if is_registry_file(&rel) {
                    let text = reader
                        .read(&inner)
                        .map_err(fail)?
                        .and_then(|b| String::from_utf8(b).ok());
                    out.push((rel, text));
                }
            }
            out.sort_by(|a, b| a.0.split('/').cmp(b.0.split('/')));
        }
        Ok(out)
    }

    /// What the checks find in `files`, read back through the carrier and the gather as the loader
    /// would read them. A directory in the tree is read as the files this write touches, every
    /// refusal of their sources and rows among the findings, since a refused row is a row the
    /// write silently lost; a directory on a ref, which no commit gate sees, is read whole and held
    /// to everything the gate holds the tree to.
    fn problems(&self, files: &Files, changed: &BTreeSet<String>, on_ref: bool) -> Vec<String> {
        let cfg = self.cfg;
        let (kinds, _) = Kinds::from_layers(&cfg.declarations());
        let read: Vec<(String, Option<Vec<u8>>)> = files
            .iter()
            .filter(|(r, _)| on_ref || changed.contains(r) || changed.is_empty())
            .map(|(r, t)| (r.clone(), t.clone().map(String::into_bytes)))
            .collect();
        let reg = gathered(self.stores.root(), read, &kinds, None);
        let mut found = validate(&reg);
        if on_ref {
            let (view, cycles) =
                resolve_data(&reg, cfg.roots(), cfg.repo_root(), cfg.docs_dir(), cfg);
            found.extend(validate_row_references(&view, &kinds));
            let resolver = Resolver::for_env(&reg, cfg);
            found.extend(
                References::new(&resolver, &view, cfg.roots())
                    .in_rows(&kinds, &crate::unresolved::from_disk),
            );
            found.extend(validate_provenance(
                cfg.repo_root(),
                cfg.roots(),
                cfg.frozen_roots(),
                &view,
                &kinds,
            ));
            // the gate counts the cycles `resolve_data` names among the registry findings
            found.extend(cycles);
        }
        // A finding is told apart from a standing one by what it says, not by the line it sits
        // on: a write that moves a row down a file has not made its refusal new.
        let line = regex::Regex::new(r":[0-9]+(: |,|$)").expect("a literal pattern");
        found
            .into_iter()
            .map(|f| {
                let file = f
                    .source
                    .as_deref()
                    .map(|p| format!("{}: ", p.display()))
                    .unwrap_or_default();
                format!("[{}] {file}{}", f.kind, line.replace_all(&f.message, "$1"))
            })
            .collect()
    }
}

fn overlay(mut files: Files, changes: &[(String, Option<Vec<u8>>)]) -> Files {
    for (rel, bytes) in changes {
        files.retain(|(r, _)| r != rel);
        if let Some(b) = bytes {
            files.push((rel.clone(), String::from_utf8(b.clone()).ok()));
        }
    }
    files.sort_by(|a, b| a.0.split('/').cmp(b.0.split('/')));
    files
}

fn refuse_new(old: &[String], new: Vec<String>) -> Result<(), RegistryStoreError> {
    // counted, not looked up: a write that adds a second row failing the way a standing one does
    // raises one finding more than before, and that one is the write's
    let mut had: BTreeMap<&str, usize> = BTreeMap::new();
    for p in old {
        *had.entry(p.as_str()).or_default() += 1;
    }
    let fresh: Vec<String> = new
        .into_iter()
        .filter(|p| {
            match had.get_mut(p.as_str()) {
                Some(n) if *n > 0 => {
                    *n -= 1;
                    false
                },
                _ => true,
            }
        })
        .collect();
    if fresh.is_empty() { Ok(()) } else { Err(RegistryStoreError::Refused(fresh)) }
}

/// The race handler: the merge over each file the write touched, then the checks again.
struct Race<'a, 'b> {
    writer:  &'b RegistryWriter<'a>,
    /// The directory the store holds, `.` for the tree.
    held:    String,
    /// The touched files as the write found them.
    base:    BTreeMap<String, Option<String>>,
    changed: BTreeSet<String>,
}

impl Race<'_, '_> {
    fn rel(&self, inner: &str) -> String {
        if self.held == "." {
            inner.to_string()
        } else {
            format!("{}/{inner}", self.held)
        }
    }

    fn text_of(bytes: Option<Vec<u8>>) -> Option<String> {
        bytes.and_then(|b| String::from_utf8(b).ok())
    }
}

impl MergeHook for Race<'_, '_> {
    fn rebase(&self, tip: &dyn Reader, ours: &Edit) -> Result<Edit, MergeRefusal> {
        let refuse = |why: String| MergeRefusal(why);
        let mut next = Edit::new();
        let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
        for (inner, bytes) in ours.entries() {
            let rel = self.rel(inner);
            let base = self.base.get(&rel).cloned().flatten();
            let theirs = Self::text_of(tip.read(inner).map_err(|e| refuse(e.to_string()))?);
            let merged: Option<Vec<u8>> = match (bytes, &theirs) {
                (Some(b), None) if base.is_none() => Some(b.to_vec()),
                (Some(_), None) => {
                    return Err(refuse(format!("{rel} was removed by the other writer")));
                },
                (Some(b), Some(t)) if base.as_deref() == Some(t.as_str()) => Some(b.to_vec()),
                (Some(b), Some(t)) => {
                    let ours = std::str::from_utf8(b)
                        .map_err(|_| refuse(format!("{rel} is not UTF-8")))?;
                    let out = crate::merge::merge_text(
                        base.as_deref().unwrap_or(""),
                        ours,
                        t,
                        crate::merge::DEFAULT_MARKER,
                    )
                    .map_err(|why| refuse(format!("{rel}: {}", why.0)))?;
                    if out.conflicts > 0 {
                        return Err(refuse(format!(
                            "{rel}: {} block(s) changed on both sides",
                            out.conflicts
                        )));
                    }
                    Some(out.text.into_bytes())
                },
                (None, t) if t.as_deref() == base.as_deref() || t.is_none() => None,
                (None, _) => {
                    return Err(refuse(format!(
                        "{rel} was changed by the other writer, and this write removes it"
                    )));
                },
            };
            next = match &merged {
                Some(b) => next.put(inner, b.clone()),
                None => next.remove(inner),
            };
            changes.push((rel, merged));
        }
        let held = (self.held.as_str(), tip);
        let on_tip = self
            .writer
            .current(Some(held))
            .map_err(|e| refuse(e.to_string()))?;
        let after = overlay(on_tip.clone(), &changes);
        let on_ref = self.held != ".";
        let old = self.writer.problems(&on_tip, &BTreeSet::new(), on_ref);
        let now = self.writer.problems(&after, &self.changed, on_ref);
        refuse_new(&old, now).map_err(|e| refuse(e.to_string()))?;
        Ok(next)
    }
}

#[cfg(test)]
#[path = "writer_race_tests.rs"]
mod race_tests;

#[cfg(test)]
#[path = "writer_checks_tests.rs"]
mod checks_tests;
