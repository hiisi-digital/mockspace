//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run loads its registry once, from its files.
//!
//! What is counted is every load the run made, through whichever function: the registry crate
//! counts each, and the engine says the count when the run ends. Every run's exit status is
//! asserted. A row file written and never staged is read by a run and by a query.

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

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// A run that went through, and what it said.
fn ran(root: &Path, args: &[&str]) -> Output {
    let out = run(root, args);
    assert!(out.status.success(), "{args:?}: {}", stderr(&out));
    out
}

/// How many loads of the registry the run made, as the count every load moves gives it.
fn loads(out: &Output) -> usize {
    stderr(out)
        .lines()
        .filter_map(|l| l.strip_prefix("--- registry loads this run: "))
        .filter_map(|l| l.strip_suffix(" ---"))
        .map(|n| n.parse::<usize>().expect("a count"))
        .sum()
}

const GATE: &[&str] = &["--lint-only", "--commit", "--scope", "infra"];

#[test]
fn a_run_that_generates_loads_the_registry_once() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    let out = ran(&root, &["--generate-only"]);
    assert_eq!(loads(&out), 1, "{}", stderr(&out));
}

#[test]
fn a_run_that_lints_and_generates_loads_the_registry_once() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    let out = ran(&root, &[]);
    assert_eq!(loads(&out), 1, "{}", stderr(&out));
}

#[test]
fn a_run_reads_a_row_file_written_and_not_staged() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    ran(&root, GATE);
    write(
        &root.join("mock/registry/loose.toml"),
        "[[spike]]\nid = \"loose\"\n",
    );
    let out = run(&root, GATE);
    assert!(
        !out.status.success(),
        "the row missing its question was not read"
    );
    assert!(stderr(&out).contains("loose.toml"), "{}", stderr(&out));
}

#[test]
fn a_query_reads_a_row_file_written_and_not_staged() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    fixture(&root);
    write(
        &root.join("mock/registry/loose.toml"),
        "[[spike]]\nid = \"loose\"\nquestion = \"written, not staged\"\n",
    );
    let out = ran(&root, &["query", "spike"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("loose"), "{said}");
    assert_eq!(loads(&out), 1, "{}", stderr(&out));
}
