//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run loads its registry once, through the registry index, and a second run over an unchanged
//! tree reads no source of it.
//!
//! The run says what its one load read on a line of its own. Over a fixture of two row files, the
//! commit gate's first run reads both, its second reads none and takes both from the index, and a
//! run after one file changed reads that one. A run that generates documents, and one that also
//! lints, say it once: the lints, the gate and the documents read the one load.

mod common;

use std::path::Path;
use std::process::Output;

use common::write;

const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "spike"
title = "Spikes"
description = "A focused implementation that answers a question."

[[registry.namespace.field]]
name = "question"
type = "string"
required = true
description = "The question the spike answers."
"#;

fn fixture(root: &Path) {
    common::git_init(root);
    let mock = root.join("mock");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(&mock.join("mockspace.toml"), CONFIG);
    write(
        &mock.join("registry/a.toml"),
        "[[spike]]\nid = \"first\"\nquestion = \"a\"\n",
    );
    write(
        &mock.join("registry/sub/b.toml"),
        "[[spike]]\nid = \"second\"\nquestion = \"b\"\n",
    );
    common::git_in_dir(root, &["add", "-A"]);
}

fn run(root: &Path, args: &[&str]) -> Output {
    common::mockspace()
        .current_dir(root.join("mock"))
        .env(
            "MOCKSPACE_VERDICTS_DIR",
            root.parent().unwrap().join("verdicts"),
        )
        .env_remove("MOCKSPACE_NO_VERDICTS")
        .args(args)
        .output()
        .expect("the binary runs")
}

/// The lines in which a run says what its load of the registry read.
fn loads(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter(|l| l.starts_with("--- registry index:"))
        .map(str::to_string)
        .collect()
}

const GATE: &[&str] = &["--lint-only", "--commit", "--scope", "infra"];

#[test]
fn a_second_run_over_an_unchanged_tree_reads_no_source_and_a_changed_file_is_read_alone() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    let first = run(&root, GATE);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(loads(&first), [
        "--- registry index: read 2 of 2 sources, 0 from the index ---"
    ]);
    let second = run(&root, GATE);
    assert_eq!(loads(&second), [
        "--- registry index: read 0 of 2 sources, 2 from the index ---"
    ]);
    write(
        &root.join("mock/registry/sub/b.toml"),
        "[[spike]]\nid = \"second\"\nquestion = \"b, asked again\"\n",
    );
    let third = run(&root, GATE);
    assert_eq!(loads(&third), [
        "--- registry index: read 1 of 2 sources, 1 from the index ---"
    ]);
}

#[test]
fn a_run_that_generates_loads_the_registry_once() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    let out = run(&root, &["--generate-only"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        loads(&out).len(),
        1,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_run_that_lints_and_generates_loads_the_registry_once() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    let out = run(&root, &[]);
    assert_eq!(
        loads(&out).len(),
        1,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
