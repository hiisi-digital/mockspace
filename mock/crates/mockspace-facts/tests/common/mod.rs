//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the test binaries share: a tree written from a list of files, a run over it, and the
//! difference of two runs.

#![allow(dead_code)]

use std::fs;
use std::path::Path;

use mockspace_facts::{Config, FileRow, RowReader, Run, TableFile, facts};

/// Write `text` to `rel` under `root`, making the directories above it.
pub fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Run over `root` with the config `cfg` (TOML, `""` for the default) and the two shipped readers.
pub fn run(root: &Path, cfg: &str) -> Run {
    let config = Config::from_text(cfg).unwrap();
    let readers: [&dyn RowReader; 2] = [&TableFile, &FileRow];
    facts(root, &config, &readers)
}

/// The lines of a run over `root`.
pub fn lines(root: &Path, cfg: &str) -> Vec<String> {
    let run = run(root, cfg);
    assert!(run.refusals.is_empty(), "refused: {:?}", run.refusals);
    run.facts.iter().map(|f| f.line()).collect()
}

/// The lines only in `before` and the lines only in `after`.
pub fn diff(before: &[String], after: &[String]) -> (Vec<String>, Vec<String>) {
    let gone = before
        .iter()
        .filter(|l| !after.contains(l))
        .cloned()
        .collect();
    let new = after
        .iter()
        .filter(|l| !before.contains(l))
        .cloned()
        .collect();
    (gone, new)
}

/// The first word of each line, the kind.
pub fn kinds(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(|l| l.split('\t').next().unwrap())
        .collect()
}

/// A config that reads `reg` as table files, with the references and citations a test plants.
pub const CFG: &str = r#"
reference_fields = ["needs", "part_of"]
reference_markers = ["for: "]
citation_prefixes = ["notes/", "work/"]

[[source]]
under = "reg"

[[root]]
name = "mock"
under = "mock"
"#;

/// A small tree: two files of rows and the documents they cite.
pub fn sample(root: &Path) {
    write(
        root,
        "reg/a.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"the first\"\ncites = [\"second\"]\nneeds = \"second\"\n\n\
         [[tenet]]\nid = \"second\"\nwhat = \"see notes/202612011200_plan/README.md:12 for it\"\n",
    );
    write(
        root,
        "reg/b.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"first\"\nrelated = [\"tenet::first\", \"mock::research::t202612011200_plan::readme\"]\n",
    );
    write(root, "notes/202612011200_plan/README.md", "# a plan\n");
    write(root, "mock/research/202612011200_plan.md", "# a plan\n");
}
