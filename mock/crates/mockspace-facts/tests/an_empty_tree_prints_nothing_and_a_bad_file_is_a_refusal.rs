//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree with no rows prints nothing and exits 0; a file that cannot be read is a named refusal
//! on stderr and a non-zero exit, never a silent skip, and the facts of the other files still
//! print.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use std::fs;
use std::process::{Command, Output};

use helper_run::run;
use helper_write::write;
use mockspace_manifest::scratch;

const BIN: &str = env!("CARGO_BIN_EXE_mockspace-facts");

fn binary(root: &std::path::Path, extra: &[&str]) -> Output {
    Command::new(BIN).arg(root).args(extra).output().unwrap()
}

#[test]
fn an_empty_tree_prints_nothing_and_exits_zero() {
    let tmp = scratch::tempdir().unwrap();
    let out = binary(tmp.path(), &[]);
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    assert_eq!(out.status.code(), Some(0));
    let lib = run(tmp.path(), "");
    assert!(lib.facts.is_empty() && lib.refusals.is_empty());
}

#[test]
fn files_with_no_rows_in_them_print_nothing_and_exit_zero() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", "# a file of comments\n");
    write(tmp.path(), "b.md", "not read at all\n");
    let out = binary(tmp.path(), &[]);
    assert!(out.stdout.is_empty());
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn a_file_that_is_no_toml_is_refused_by_name_and_the_rest_still_prints() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "good.toml", "[[k]]\nid = \"a\"\n");
    write(tmp.path(), "bad.toml", "[[k]]\nid = \"a\n");
    let out = binary(tmp.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("refused: bad.toml: "), "{err}");
    assert!(err.contains("line 2"), "{err}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("row\tk::a\t1\n"), "{text}");
}

#[test]
fn a_file_that_is_not_utf8_is_refused_by_name() {
    let tmp = scratch::tempdir().unwrap();
    fs::write(tmp.path().join("odd.toml"), [0xFF, 0xFE, 0x5B, 0x5B]).unwrap();
    let run = run(tmp.path(), "");
    assert_eq!(run.refusals.len(), 1);
    assert_eq!(run.refusals[0].file, "odd.toml");
}

#[test]
fn a_source_directory_that_is_not_there_is_refused_by_name() {
    let tmp = scratch::tempdir().unwrap();
    let run = run(tmp.path(), "[[source]]\nunder = \"nowhere\"\n");
    assert_eq!(run.refusals.len(), 1);
    assert_eq!(run.refusals[0].file, "nowhere");
    assert!(run.facts.is_empty());
}

#[test]
fn a_file_row_source_with_no_space_is_refused_and_one_with_a_space_reads() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "closed/the_key",
        "done 2026-12-05T00:00Z coord: finished\n",
    );
    let none = run(
        tmp.path(),
        "[[source]]\nunder = \"closed\"\nreaders = [\"file-row\"]\nextension = \"\"\n",
    );
    assert_eq!(none.refusals.len(), 1);
    assert!(none.refusals[0].reason.contains("space"));
    let some = run(
        tmp.path(),
        "[[source]]\nunder = \"closed\"\nreaders = [\"file-row\"]\nextension = \"\"\nspace = \"closed\"\n",
    );
    assert!(some.refusals.is_empty());
    let lines: Vec<String> = some.facts.iter().map(|f| f.line()).collect();
    assert!(
        lines.iter().any(|l| l == "id\tclosed::the_key\tkey"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("field\tclosed::the_key::text\tdone ") && l.contains("\\n"))
    );
}

#[test]
fn a_top_level_key_that_is_no_array_of_tables_is_a_loose_fact_and_never_dropped() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "a.toml",
        "title = \"x\"\n\n[tool]\nname = \"y\"\n\n[[k]]\nid = \"a\"\n",
    );
    let lines: Vec<String> = run(tmp.path(), "").facts.iter().map(|f| f.line()).collect();
    assert!(
        lines.contains(&"loose\tloose::title\tscalar".to_string()),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"loose\tloose::tool\ttable".to_string()),
        "{lines:?}"
    );
    assert!(lines.contains(&"row\tk::a\t1".to_string()));
}

#[test]
fn a_usage_fault_is_exit_two() {
    let none = Command::new(BIN).output().unwrap();
    assert_eq!(none.status.code(), Some(2));
    let tmp = scratch::tempdir().unwrap();
    let flag = binary(tmp.path(), &["--nonsense"]);
    assert_eq!(flag.status.code(), Some(2));
    write(tmp.path(), "cfg.toml", "no_such_key = 1\n");
    let cfg = binary(tmp.path(), &[
        "--config",
        tmp.path().join("cfg.toml").to_str().unwrap(),
    ]);
    assert_eq!(cfg.status.code(), Some(2));
    assert!(
        String::from_utf8(cfg.stderr)
            .unwrap()
            .contains("unknown key `no_such_key`")
    );
}
