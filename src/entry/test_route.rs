//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each tree of `mock test` is given of the caller's words.
//!
//! The members run under nextest where it is there, and every other tree runs
//! under plain `cargo test`. A word cargo reads goes to cargo. A word only nextest
//! reads goes to a nextest run and to no `cargo test`, which refuses it: the tree
//! says which word it left out. A profile named with `--profile` is the profile of
//! the workspace's manifest, and reaches a tool, lint or bench tree only where
//! cargo knows it in that tree; the others run in their own test profile and say
//! so. `--release` is cargo's own and goes to every tree.

use std::path::Path;

use crate::suite::flags;

/// The words one tree is given, and what it says of the ones it was not.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Given {
    pub words: Vec<String>,
    pub notes: Vec<String>,
}

/// The profile cargo knows in a tree: one of its own (`dev`, `release`, `test`,
/// `bench`), a `[profile.<name>]` table of the tree's own manifest or, where it is
/// not a cargo root of its own, of the workspace manifest above it, or one of a
/// cargo configuration file in reach (`.cargo/config.toml` upward from the tree,
/// and the cargo home). Read by parsing, never by searching for text.
pub(crate) fn declares(tree: &Path, name: &str) -> bool {
    if matches!(name, "dev" | "release" | "test" | "bench") {
        return true;
    }
    manifests_declare(tree, name) || configs_declare(tree, name)
}

fn has_profile(text: &str, name: &str) -> bool {
    text.parse::<toml_edit::DocumentMut>()
        .is_ok_and(|doc| doc.get("profile").and_then(|p| p.get(name)).is_some())
}

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// The tree's manifest, then, while none is a cargo root, the manifests above it. A tree
/// with no manifest of its own (the bench tree, whose crates are each their own root) is
/// declared in no manifest: the one above it is not its workspace.
fn manifests_declare(tree: &Path, name: &str) -> bool {
    if !tree.join("Cargo.toml").is_file() {
        return false;
    }
    for dir in tree.ancestors() {
        let Some(text) = read(&dir.join("Cargo.toml")) else {
            continue;
        };
        if has_profile(&text, name) {
            return true;
        }
        let root = text
            .parse::<toml_edit::DocumentMut>()
            .is_ok_and(|doc| doc.get("workspace").is_some());
        if root {
            return false;
        }
    }
    false
}

/// A cargo configuration file in reach of the tree.
fn configs_declare(tree: &Path, name: &str) -> bool {
    let home = std::env::var_os("CARGO_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")));
    let dirs = tree.ancestors().map(|d| d.join(".cargo")).chain(home);
    dirs.flat_map(|d| [d.join("config.toml"), d.join("config")])
        .any(|f| read(&f).is_some_and(|t| has_profile(&t, name)))
}

/// The words of a line before a bare `--`, and the test binaries' words from it.
fn split_at_separator(words: &[String]) -> (&[String], &[String]) {
    let at = words.iter().position(|w| w == "--").unwrap_or(words.len());
    words.split_at(at)
}

/// The words with every spelling of the profile taken out, and the profile named
/// last, which is the one cargo takes.
pub(crate) fn take_profile(words: &[String]) -> (Vec<String>, Option<String>) {
    let (before, after) = split_at_separator(words);
    let mut rest = Vec::new();
    let mut profile = None;
    let mut it = before.iter();
    while let Some(w) = it.next() {
        if w == "--profile" || w == "--cargo-profile" {
            if let Some(v) = it.next() {
                profile = Some(v.clone());
                continue;
            }
        } else if let Some(v) = w
            .strip_prefix("--profile=")
            .or_else(|| w.strip_prefix("--cargo-profile="))
        {
            profile = Some(v.to_string());
            continue;
        }
        rest.push(w.clone());
    }
    rest.extend(after.iter().cloned());
    (rest, profile)
}

/// What a tree under plain `cargo test` is given of `words`: what cargo reads,
/// with the profile as `--profile <name>` where the tree is the members' or
/// declares it. `dir` is where cargo is run for the tree.
pub(crate) fn plain(dir: &Path, members: bool, words: &[String]) -> Given {
    let (rest, profile) = take_profile(words);
    let routed = flags::for_cargo(&rest);
    let mut given = Given::default();
    if !routed.left_out.is_empty() {
        given.notes.push(format!(
            "left out of cargo test, which does not read it: {}",
            routed.left_out.join(", ")
        ));
    }
    let (kept, after) = split_at_separator(&routed.kept);
    given.words.extend(kept.iter().cloned());
    if let Some(p) = profile {
        if members || declares(dir, &p) {
            given.words.extend(["--profile".to_string(), p]);
        } else {
            given
                .notes
                .push(format!("profile {p} not declared here; this tree runs in its own test profile"));
        }
    }
    given.words.extend(after.iter().cloned());
    given
}

/// The words of the caller's line that only nextest reads, each with its value:
/// what no `cargo test` can be given, so a run with no tree under nextest refuses
/// them before it starts. The profile is cargo's and is not among them, and the
/// filterset the line was read for is nextest's `-E`.
pub(crate) fn nextest_only_words(inv: &crate::suite::args::Invocation) -> Vec<String> {
    let (rest, _) = take_profile(&inv.passed);
    let mut out = flags::nextest_only(&rest);
    if let Some(f) = &inv.filter {
        out.push(format!("-E {f}"));
    }
    out
}

/// What the bench tree is given of `words`: `--release` and a profile it knows,
/// and nothing else of the line.
pub(crate) fn bench(dir: &Path, words: &[String]) -> Given {
    let (rest, profile) = take_profile(words);
    let mut given = Given::default();
    for unit in flags::units(&rest) {
        if unit.first().is_some_and(|w| w == "--release" || w == "-r") {
            given.words.push(unit[0].clone());
        }
    }
    if let Some(p) = profile {
        if declares(dir, &p) {
            given.words.extend(["--profile".to_string(), p]);
        } else {
            given
                .notes
                .push(format!("profile {p} not declared here; this tree runs in its own test profile"));
        }
    }
    given
}

#[cfg(test)]
#[path = "test_route_tests.rs"]
mod tests;
