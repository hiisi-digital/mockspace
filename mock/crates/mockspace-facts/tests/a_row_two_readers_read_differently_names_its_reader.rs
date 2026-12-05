//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row two readers read differently names its reader, and a row they read alike names none.
//!
//! The second reader is built here: it reads as the table-file reader does and then reads one
//! field of one row its own way, which is the smallest way two readers can part.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use std::path::Path;

use helper_lines::lines;
use helper_run::run;
use helper_write::write;
use mockspace_facts::{Config, Read, Refusal, RowReader, Run, TableFile, Value, facts};
use mockspace_manifest::scratch;

/// Reads as `TableFile` does, then upcases the `what` of the row `b` and nothing else.
struct Shouting;

impl RowReader for Shouting {
    fn name(&self) -> &str {
        "shouting"
    }

    fn read(&self, file: &str, bytes: &[u8], space: &str) -> Result<Read, Refusal> {
        let mut read = TableFile.read(file, bytes, space)?;
        for row in &mut read.rows {
            let is_b = row
                .fields
                .iter()
                .any(|(k, v)| k == "id" && *v == Value::Text("b".into()));
            for (k, v) in &mut row.fields {
                if let (true, "what", Value::Text(t)) = (is_b, k.as_str(), &mut *v) {
                    *t = t.to_uppercase();
                }
            }
        }
        Ok(read)
    }
}

/// Reads exactly as `TableFile` does, under another name.
struct Twin;

impl RowReader for Twin {
    fn name(&self) -> &str {
        "twin"
    }

    fn read(&self, file: &str, bytes: &[u8], space: &str) -> Result<Read, Refusal> {
        TableFile.read(file, bytes, space)
    }
}

/// Refuses every file.
struct Refuser;

impl RowReader for Refuser {
    fn name(&self) -> &str {
        "refuser"
    }

    fn read(&self, file: &str, _: &[u8], _: &str) -> Result<Read, Refusal> {
        Err(Refusal {
            file:   file.to_string(),
            reason: "this reader reads nothing".to_string(),
        })
    }
}

fn fixture(root: &Path) {
    write(
        root,
        "reg/x.toml",
        "[[k]]\nid = \"a\"\nwhat = \"one\"\n\n[[k]]\nid = \"b\"\nwhat = \"two\"\n",
    );
    write(root, "reg/y.toml", "[[k]]\nid = \"c\"\nwhat = \"three\"\n");
}

/// A run over `root` whose source reads each file by `table-file` and by `second`.
fn readers_run(root: &Path, second: &str) -> Run {
    let cfg = format!("[[source]]\nunder = \"reg\"\nreaders = [\"table-file\", \"{second}\"]\n");
    let config = Config::from_text(&cfg).unwrap();
    let readers: [&dyn RowReader; 4] = [&TableFile, &Shouting, &Twin, &Refuser];
    facts(root, &config, &readers)
}

fn texts(run: &Run) -> Vec<String> {
    run.facts.iter().map(|f| f.line()).collect()
}

#[test]
fn a_row_two_readers_read_differently_names_both_readers() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    let run = readers_run(tmp.path(), "shouting");
    assert!(run.refusals.is_empty());
    let all = texts(&run);
    for kind in ["row", "id", "file"] {
        for reader in ["table-file", "shouting"] {
            let want = format!("{kind}\tk::b\t");
            assert!(
                all.iter()
                    .any(|l| l.starts_with(&want) && l.ends_with(&format!("reader={reader}"))),
                "no {kind} fact of k::b by {reader}: {all:?}"
            );
        }
    }
    assert!(
        all.iter()
            .any(|l| l.starts_with("field\tk::b::what\ttwo\t") && l.ends_with("reader=table-file"))
    );
    assert!(
        all.iter()
            .any(|l| l.starts_with("field\tk::b::what\tTWO\t") && l.ends_with("reader=shouting"))
    );
}

#[test]
fn a_row_the_readers_read_alike_names_no_reader_even_beside_one_they_part_on() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    let all = texts(&readers_run(tmp.path(), "shouting"));
    for id in ["a", "c"] {
        let own: Vec<&String> = all
            .iter()
            .filter(|l| {
                l.split('\t')
                    .nth(1)
                    .is_some_and(|p| p.starts_with(&format!("k::{id}")))
            })
            .collect();
        assert!(!own.is_empty());
        assert!(own.iter().all(|l| !l.contains("reader=")), "{own:?}");
    }
}

#[test]
fn readers_that_agree_name_none() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    let run = readers_run(tmp.path(), "twin");
    assert!(texts(&run).iter().all(|l| !l.contains("reader=")));
    assert_eq!(
        texts(&run),
        lines(tmp.path(), "[[source]]\nunder = \"reg\"\n")
    );
}

#[test]
fn a_run_over_one_reader_never_prints_a_reader() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    assert!(
        run(tmp.path(), "[[source]]\nunder = \"reg\"\n")
            .text()
            .lines()
            .all(|l| !l.contains("reader="))
    );
}

#[test]
fn a_reader_that_refuses_is_a_refusal_and_the_one_that_read_is_named() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    let run = readers_run(tmp.path(), "refuser");
    let files: Vec<&str> = run.refusals.iter().map(|r| r.file.as_str()).collect();
    assert_eq!(files, ["reg/x.toml", "reg/y.toml"]);
    let all = texts(&run);
    assert!(
        all.iter()
            .any(|l| l.starts_with("row\tk::a\t") && l.ends_with("reader=table-file"))
    );
}

#[test]
fn a_reader_the_run_was_not_given_is_a_refusal_naming_it() {
    let tmp = scratch::tempdir().unwrap();
    fixture(tmp.path());
    let run = readers_run(tmp.path(), "nobody");
    assert_eq!(run.refusals.len(), 1);
    assert!(run.refusals[0].reason.contains("nobody"));
    assert!(run.facts.is_empty());
}
