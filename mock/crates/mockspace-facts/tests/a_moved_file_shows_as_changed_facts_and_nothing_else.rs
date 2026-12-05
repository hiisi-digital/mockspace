//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A planted moved file shows as changed facts and nothing else.
//!
//! Two files can move: the file a row is written in, which changes only where the row says it
//! lies, and a file a value cites, which changes only what the citations of it say.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/diff.rs"]
mod helper_diff;

#[path = "common/kinds.rs"]
mod helper_kinds;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/sample.rs"]
mod helper_sample;

#[path = "common/write.rs"]
mod helper_write;

use std::fs;

use helper_diff::diff;
use helper_kinds::kinds;
use helper_lines::lines;
use helper_sample::{CFG, sample};
use helper_write::write;
use mockspace_manifest::scratch;

#[test]
fn a_moved_row_file_changes_its_file_facts_and_nothing_else() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = lines(tmp.path(), CFG);
    fs::create_dir_all(tmp.path().join("reg/deeper")).unwrap();
    fs::rename(
        tmp.path().join("reg/a.toml"),
        tmp.path().join("reg/deeper/renamed.toml"),
    )
    .unwrap();
    let after = lines(tmp.path(), CFG);
    let (gone, new) = diff(&before, &after);
    assert_eq!(gone.len(), 2, "{gone:?}");
    assert_eq!(new.len(), 2, "{new:?}");
    assert!(
        kinds(&gone)
            .iter()
            .chain(kinds(&new).iter())
            .all(|k| *k == "file")
    );
    assert!(new.iter().all(|l| l.contains("reg/deeper/renamed.toml")));
    assert!(gone.iter().all(|l| l.contains("reg/a.toml")));
}

#[test]
fn a_row_file_split_in_two_changes_its_file_facts_and_nothing_else() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "reg/all.toml",
        "[[k]]\nid = \"a\"\nwhat = \"one\"\n\n[[k]]\nid = \"b\"\nwhat = \"two\"\n",
    );
    write(
        tmp.path(),
        "reg/anon.toml",
        "[[move]]\nticket = \"t\"\nto = \"done\"\n",
    );
    let before = lines(tmp.path(), CFG);
    fs::remove_file(tmp.path().join("reg/all.toml")).unwrap();
    write(
        tmp.path(),
        "reg/a.toml",
        "[[k]]\nid = \"a\"\nwhat = \"one\"\n",
    );
    write(
        tmp.path(),
        "reg/b.toml",
        "[[k]]\nid = \"b\"\nwhat = \"two\"\n",
    );
    fs::rename(
        tmp.path().join("reg/anon.toml"),
        tmp.path().join("reg/anon_moved.toml"),
    )
    .unwrap();
    let after = lines(tmp.path(), CFG);
    let (gone, new) = diff(&before, &after);
    assert!(!gone.is_empty() && !new.is_empty());
    assert!(
        kinds(&gone)
            .iter()
            .chain(kinds(&new).iter())
            .all(|k| *k == "file"),
        "{gone:?} {new:?}"
    );
}

#[test]
fn a_moved_cited_file_changes_the_citations_of_it_and_nothing_else() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = lines(tmp.path(), CFG);
    fs::create_dir_all(tmp.path().join("archive")).unwrap();
    fs::rename(
        tmp.path().join("notes/202612011200_plan"),
        tmp.path().join("archive/202612011200_plan"),
    )
    .unwrap();
    let after = lines(tmp.path(), CFG);
    let (gone, new) = diff(&before, &after);
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(gone[0].starts_with("citation\t") && gone[0].contains("state=exists"));
    assert!(new[0].starts_with("citation\t") && new[0].contains("state=missing"));
    assert!(new[0].contains("notes/202612011200_plan/README.md"));
}

#[test]
fn a_moved_file_that_nothing_cites_changes_no_fact() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    write(tmp.path(), "unrelated/x.txt", "x");
    let before = lines(tmp.path(), CFG);
    fs::rename(
        tmp.path().join("unrelated/x.txt"),
        tmp.path().join("unrelated/y.txt"),
    )
    .unwrap();
    assert_eq!(before, lines(tmp.path(), CFG));
}
