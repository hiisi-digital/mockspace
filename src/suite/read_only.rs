//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a `--read-only` run keeps of its failures.
//!
//! The record under `test-history/` holds the last full run's failures and none for a fresh one,
//! and a read-only run writes no record, so what it ended with failed goes to one file under the
//! target directory, rewritten by each run: a line `tree <what> at <dir>` for each tree that
//! failed and a line `test <binary> <name>` for each test that failed. The readiness report reads
//! it after the verb ends and names what it lists; its outcome is the verb's exit code and never
//! a line of this file.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::config::Config;

/// The file, beside the report's own log.
pub fn path(mock_dir: &Path) -> PathBuf {
    crate::build_dir::ensure_under_target(mock_dir, &["mockspace-check"]).join("failed.txt")
}

/// Empties the file, so one run's lines are never read as the next one's.
pub fn clear(mock_dir: &Path) -> std::io::Result<()> {
    std::fs::write(path(mock_dir), "")
}

/// Empties the file at the start of a read-only run.
pub fn start(cfg: &Config) {
    if let Err(e) = clear(&cfg.mock_dir) {
        eprintln!(
            "note: could not write {}: {e}",
            path(&cfg.mock_dir).display()
        );
    }
}

fn append(cfg: &Config, line: &str) {
    let p = path(&cfg.mock_dir);
    let wrote = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .and_then(|mut f| writeln!(f, "{line}"));
    if let Err(e) = wrote {
        eprintln!("note: could not write {}: {e}", p.display());
    }
}

/// A tree the run ended with failed.
pub fn add_tree(cfg: &Config, what: &str, dir: &Path) {
    append(cfg, &format!("tree {what} at {}", dir.display()));
}

/// A test the run saw fail, with the binary it is in.
pub fn add_test(cfg: &Config, binary: &str, name: &str) {
    append(cfg, &format!("test {binary} {name}"));
}

/// What the file lists: the failed trees, as written, and the failed tests as `(binary, name)`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub trees: Vec<String>,
    pub tests: Vec<(String, String)>,
}

/// Reads the file's text. A line of neither kind is ignored.
pub fn parse(text: &str) -> Listed {
    let mut out = Listed::default();
    for line in text.lines() {
        if let Some(tree) = line.strip_prefix("tree ") {
            out.trees.push(tree.to_string());
        } else if let Some(test) = line.strip_prefix("test ")
            && let Some((binary, name)) = test.split_once(' ')
        {
            out.tests.push((binary.to_string(), name.to_string()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_name_keeps_its_spaces_and_the_binary_is_the_first_word() {
        let l =
            parse("tree workspace members at /w/mock\ntest pkg::bin tests::a name with spaces\n");
        assert_eq!(l.trees, vec!["workspace members at /w/mock".to_string()]);
        assert_eq!(l.tests, vec![(
            "pkg::bin".to_string(),
            "tests::a name with spaces".to_string()
        )]);
    }

    #[test]
    fn a_line_of_neither_kind_lists_nothing() {
        assert_eq!(parse("note: x\ntest onlyone\n\n"), Listed::default());
    }
}
