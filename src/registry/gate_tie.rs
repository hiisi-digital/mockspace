//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What ties a run of the registry bench to the code: the build inputs of that one bench, with
//! the lock entries of the packages its crates resolve to in place of the workspace's locks
//! whole, compared between the run's commit and the tree. A bump of a crate the bench does not
//! build, or a change to another bench, is no change to what the run measured.
//!
//! The lock a bench's build reads is the one cargo writes beside each generated arm and driver
//! manifest under the build directory, since each carries a `[workspace]` header of its own; no
//! commit holds it, so the tie cannot compare it. The locks a commit does hold, the repository's,
//! the mock directory's and the ones under the bench tree, are compared narrowed to the packages
//! the bench's own crates resolve to. The lock a build resolved is not compared.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::entry::test_benches;

/// The measured inputs of the bench at `bench_dir`, by label: its files and those of the crates
/// it takes by path, and the entries of the locks of the packages it resolves to.
pub(crate) fn measured(
    repo_root: &Path,
    mock_dir: &Path,
    bench_dir: &Path,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    // The bench is a member of the tree beside it, and the manifests generated for its arms are
    // planned from that tree.
    let (Some(tree_dir), Some(bench)) = (
        bench_dir.parent(),
        bench_dir.file_name().and_then(|n| n.to_str()),
    ) else {
        return Err(format!("{} is no bench of a tree", bench_dir.display()));
    };
    let entries = test_benches::entries_of(repo_root, mock_dir, tree_dir, bench)?;
    // The seeds are the names the bench's own crates take, never those of the manifests every
    // build reads: the repository's own package at the root is no crate of the bench.
    let mut seeds = BTreeSet::new();
    for (label, bytes) in test_benches::own_entries_of(repo_root, mock_dir, tree_dir, bench)? {
        if Path::new(&label)
            .file_name()
            .is_some_and(|n| n == "Cargo.toml")
        {
            manifest_names(&String::from_utf8_lossy(&bytes), &mut seeds);
        }
    }
    let mut out = BTreeMap::new();
    for (label, bytes) in entries {
        if Path::new(&label)
            .file_name()
            .is_some_and(|n| n == "Cargo.lock")
        {
            for (entry, text) in narrowed_lock(&String::from_utf8_lossy(&bytes), &seeds) {
                out.insert(format!("{label}: {entry}"), text.into_bytes());
            }
        } else if label.starts_with("generated/") {
            // What `mock bench` writes names the directory it is made in, which is no input.
            let text = String::from_utf8_lossy(&bytes)
                .replace(repo_root.to_string_lossy().as_ref(), "<root>");
            out.insert(label, text.into_bytes());
        } else {
            out.insert(label, bytes);
        }
    }
    Ok(out)
}

/// The names a manifest holds: its package's, and every dependency it takes.
fn manifest_names(text: &str, into: &mut BTreeSet<String>) {
    let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else {
        return;
    };
    if let Some(name) = doc
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
    {
        into.insert(name.to_string());
    }
    const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
    let mut tables: Vec<&toml_edit::Table> = Vec::new();
    for k in KINDS {
        tables.extend(doc.get(k).and_then(|i| i.as_table()));
    }
    for (_, t) in doc
        .get("target")
        .and_then(|t| t.as_table())
        .into_iter()
        .flat_map(|t| t.iter())
    {
        for k in KINDS {
            tables.extend(t.get(k).and_then(|i| i.as_table()));
        }
    }
    for table in tables {
        into.extend(table.iter().map(|(name, _)| name.to_string()));
    }
}

/// The entries of a lock for the packages named in `seeds` and every package they resolve to,
/// each as `(name and version, canonical text)`. The text holds the version, the source, the
/// checksum and the sorted names of what it depends on, so a bump of any of them changes it.
pub(crate) fn narrowed_lock(lock: &str, seeds: &BTreeSet<String>) -> Vec<(String, String)> {
    let Ok(doc) = lock.parse::<toml_edit::DocumentMut>() else {
        return Vec::new();
    };
    let Some(packages) = doc.get("package").and_then(|p| p.as_array_of_tables()) else {
        return Vec::new();
    };
    let field = |p: &toml_edit::Table, key: &str| {
        p.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let all: Vec<(String, String, &toml_edit::Table)> = packages
        .iter()
        .map(|p| (field(p, "name"), field(p, "version"), p))
        .collect();
    let deps_of = |p: &toml_edit::Table| -> Vec<String> {
        let mut d: Vec<String> = p
            .get("dependencies")
            .and_then(|d| d.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        d.sort();
        d
    };
    let mut taken: BTreeSet<usize> = (0 .. all.len())
        .filter(|&i| seeds.contains(&all[i].0))
        .collect();
    let mut todo: Vec<usize> = taken.iter().copied().collect();
    while let Some(i) = todo.pop() {
        for dep in deps_of(all[i].2) {
            let mut words = dep.split_whitespace();
            let (Some(name), version) = (words.next(), words.next()) else {
                continue;
            };
            for (j, (n, v, _)) in all.iter().enumerate() {
                if n == name && version.is_none_or(|ver| ver == v) && taken.insert(j) {
                    todo.push(j);
                }
            }
        }
    }
    let mut entries: Vec<(String, String)> = taken
        .into_iter()
        .map(|i| {
            let (name, version, p) = &all[i];
            let text = format!(
                "{version} {} {} [{}]",
                field(p, "source"),
                field(p, "checksum"),
                deps_of(p).join(", ")
            );
            (format!("{name} {version}"), text)
        })
        .collect();
    entries.sort();
    entries
}

/// The labels of the measured inputs that differ between `commit` and the tree at `repo_root`,
/// where the bench is at `bench_rel` under it. The commit is taken out into a directory of its
/// own, so the same listing is made of it as of the tree. A commit the repository does not hold
/// is one change, saying so.
pub(crate) fn changed_since(
    repo_root: &Path,
    mock_rel: &Path,
    bench_rel: &Path,
    commit: &str,
) -> Result<Vec<String>, String> {
    let there = mockspace_manifest::scratch::tempdir().map_err(|e| e.to_string())?;
    let held = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["cat-file", "-e"])
        .arg(format!("{commit}^{{commit}}"))
        .stderr(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    if !held.success() {
        return Ok(vec![format!(
            "the run's commit {commit} is not in this repository"
        )]);
    }
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["archive", commit])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let extracted = Command::new("tar")
        .arg("-x")
        .arg("-C")
        .arg(there.path())
        .stdin(archive.stdout.take().ok_or("no archive")?)
        .status()
        .map_err(|e| e.to_string())?;
    if !(archive.wait().map_err(|e| e.to_string())?.success() && extracted.success()) {
        return Err(format!("the commit {commit} could not be taken out"));
    }
    for args in [&["init", "-q"][..], &["add", "-A"][..]] {
        let ok = Command::new("git")
            .arg("-C")
            .arg(there.path())
            .args(args)
            .status()
            .map_err(|e| e.to_string())?;
        if !ok.success() {
            return Err(format!("git {args:?} failed in the commit's copy"));
        }
    }
    let then = measured(
        there.path(),
        &there.path().join(mock_rel),
        &there.path().join(bench_rel),
    )?;
    let now = measured(
        repo_root,
        &repo_root.join(mock_rel),
        &repo_root.join(bench_rel),
    )?;
    let labels: BTreeSet<&String> = then.keys().chain(now.keys()).collect();
    Ok(labels
        .into_iter()
        .filter(|l| then.get(*l) != now.get(*l))
        .cloned()
        .collect())
}
