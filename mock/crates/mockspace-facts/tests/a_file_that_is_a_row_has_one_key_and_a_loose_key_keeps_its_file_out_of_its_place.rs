//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two files that are rows of one key are refused, and a loose key's file is a `file` fact, so
//! moving the file changes that fact and nothing else.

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

#[path = "common/write.rs"]
mod helper_write;

use std::fs;

use helper_diff::diff;
use helper_kinds::kinds;
use helper_lines::lines;
use helper_run::run;
use helper_write::write;
use mockspace_manifest::scratch;

const FILE_ROWS: &str = "[[source]]\nunder = \"closed\"\nreaders = [\"file-row\"]\nextension = \"\"\nspace = \"closed\"\n";

#[test]
fn two_files_with_one_key_are_refused_naming_both_and_the_first_is_read() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "closed/a/same", "done first\n");
    write(tmp.path(), "closed/b/same", "done second\n");
    let run = run(tmp.path(), FILE_ROWS);
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    let refusal = &run.refusals[0];
    assert_eq!(refusal.file, "closed/b/same");
    assert!(
        refusal.reason.contains("closed/a/same"),
        "{}",
        refusal.reason
    );
    let all: Vec<String> = run.facts.iter().map(|f| f.line()).collect();
    assert_eq!(
        all.iter()
            .filter(|l| l.starts_with("row\tclosed::same\t"))
            .count(),
        1
    );
    assert_eq!(
        all.iter()
            .filter(|l| l.starts_with("field\tclosed::same::text\t"))
            .count(),
        1
    );
    assert!(
        all.iter().any(|l| l == "file\tclosed::same\tclosed/a/same"),
        "{all:?}"
    );
}

#[test]
fn files_with_different_keys_are_all_read() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "closed/a/one", "x\n");
    write(tmp.path(), "closed/b/two", "y\n");
    let run = run(tmp.path(), FILE_ROWS);
    assert!(run.refusals.is_empty());
    assert_eq!(
        run.facts
            .iter()
            .filter(|f| f.line().starts_with("row\t"))
            .count(),
        2
    );
}

#[test]
fn a_table_file_that_writes_one_id_twice_keeps_its_equal_pair_of_lines() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", "[[k]]\nid = \"a\"\n");
    write(tmp.path(), "b.toml", "[[k]]\nid = \"a\"\n");
    let run = run(tmp.path(), "");
    assert!(run.refusals.is_empty());
    assert_eq!(
        run.facts
            .iter()
            .filter(|f| f.line() == "row\tk::a\t1")
            .count(),
        2
    );
}

#[test]
fn a_loose_key_is_no_path_and_its_file_is_a_file_fact() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", "title = \"x\"\n\n[[k]]\nid = \"a\"\n");
    let all = lines(tmp.path(), "");
    assert!(
        all.contains(&"loose\tloose::title\tscalar".to_string()),
        "{all:?}"
    );
    assert!(
        all.contains(&"file\tloose::title\ta.toml\tholds=scalar".to_string()),
        "{all:?}"
    );
    for line in all
        .iter()
        .filter(|l| !l.starts_with("file\t") && !l.starts_with("citation\t"))
    {
        assert!(!line.contains("a.toml"), "a path stands in {line:?}");
    }
}

#[test]
fn a_moved_file_with_a_loose_key_changes_its_file_facts_and_nothing_else() {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "a.toml",
        "title = \"x\"\n\n[tool]\nname = \"y\"\n\n[[k]]\nid = \"a\"\n",
    );
    let before = lines(tmp.path(), "");
    fs::create_dir_all(tmp.path().join("sub")).unwrap();
    fs::rename(tmp.path().join("a.toml"), tmp.path().join("sub/b.toml")).unwrap();
    let after = lines(tmp.path(), "");
    let (gone, new) = diff(&before, &after);
    assert_eq!(gone.len(), 3, "{gone:?}");
    assert_eq!(new.len(), 3, "{new:?}");
    assert!(
        kinds(&gone)
            .iter()
            .chain(kinds(&new).iter())
            .all(|k| *k == "file")
    );
    assert!(new.iter().all(|l| l.contains("\tsub/b.toml")));
}

/// A tree of two files, `a.toml` and `b.toml`, each holding the loose key `meta`.
fn two_loose(a: &str, b: &str) -> Vec<String> {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", a);
    write(tmp.path(), "b.toml", b);
    lines(tmp.path(), "")
}

#[test]
fn two_files_with_their_loose_keys_swapped_print_different_bytes() {
    let one = two_loose("meta = \"x\"\n", "[meta]\nk = 1\n");
    let other = two_loose("[meta]\nk = 1\n", "meta = \"x\"\n");
    assert_ne!(one, other);
    assert!(
        one.contains(&"file\tloose::meta\ta.toml\tholds=scalar".to_string()),
        "{one:?}"
    );
    assert!(
        one.contains(&"file\tloose::meta\tb.toml\tholds=table".to_string()),
        "{one:?}"
    );
    assert!(
        other.contains(&"file\tloose::meta\ta.toml\tholds=table".to_string()),
        "{other:?}"
    );
}

#[test]
fn the_loose_line_holds_no_path_and_the_pair_is_told_by_the_file_line() {
    let all = two_loose("meta = \"x\"\n", "[meta]\nk = 1\n");
    let loose: Vec<&String> = all.iter().filter(|l| l.starts_with("loose\t")).collect();
    assert_eq!(loose.len(), 2);
    assert!(loose.iter().all(|l| !l.contains(".toml")), "{loose:?}");
}

#[test]
fn two_files_with_one_loose_key_in_one_shape_print_two_file_lines() {
    let all = two_loose("meta = \"x\"\n", "meta = \"y\"\n");
    assert_eq!(
        all.iter()
            .filter(|l| l.as_str() == "loose\tloose::meta\tscalar")
            .count(),
        2
    );
    assert!(all.contains(&"file\tloose::meta\ta.toml\tholds=scalar".to_string()));
    assert!(all.contains(&"file\tloose::meta\tb.toml\tholds=scalar".to_string()));
}

#[test]
fn a_moved_file_with_a_loose_key_in_two_shapes_changes_only_its_file_fact() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", "meta = \"x\"\n");
    write(tmp.path(), "b.toml", "[meta]\nk = 1\n");
    let before = lines(tmp.path(), "");
    fs::create_dir_all(tmp.path().join("sub")).unwrap();
    fs::rename(tmp.path().join("b.toml"), tmp.path().join("sub/c.toml")).unwrap();
    let (gone, new) = diff(&before, &lines(tmp.path(), ""));
    assert_eq!(gone, ["file\tloose::meta\tb.toml\tholds=table"]);
    assert_eq!(new, ["file\tloose::meta\tsub/c.toml\tholds=table"]);
}

#[test]
fn of_forty_files_of_one_key_the_first_in_sorted_order_is_the_one_read() {
    let tmp = scratch::tempdir().unwrap();
    for i in (0 .. 40).rev() {
        write(tmp.path(), &format!("closed/d{i:02}/same"), "x\n");
    }
    let run = run(tmp.path(), FILE_ROWS);
    assert_eq!(run.refusals.len(), 39);
    let all: Vec<String> = run.facts.iter().map(|f| f.line()).collect();
    assert!(
        all.contains(&"file\tclosed::same\tclosed/d00/same".to_string()),
        "{all:?}"
    );
    assert!(run.refusals.iter().all(|r| r.file != "closed/d00/same"));
}
