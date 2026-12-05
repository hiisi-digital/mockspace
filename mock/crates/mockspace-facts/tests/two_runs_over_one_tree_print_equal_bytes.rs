//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two runs over one tree print equal bytes, and so does a run over a copy of it.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/sample.rs"]
mod helper_sample;

#[path = "common/write.rs"]
mod helper_write;

use helper_lines::lines;
use helper_run::run;
use helper_sample::{CFG, sample};
use helper_write::write;
use mockspace_manifest::scratch;

#[test]
fn two_runs_print_the_same_bytes() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let first = run(tmp.path(), CFG).text();
    let second = run(tmp.path(), CFG).text();
    assert!(!first.is_empty());
    assert_eq!(first, second);
}

#[test]
fn a_copy_of_the_tree_prints_the_same_bytes() {
    let one = scratch::tempdir().unwrap();
    let two = scratch::tempdir().unwrap();
    sample(one.path());
    sample(two.path());
    assert_eq!(run(one.path(), CFG).text(), run(two.path(), CFG).text());
}

#[test]
fn the_order_files_were_written_in_changes_nothing() {
    let one = scratch::tempdir().unwrap();
    let two = scratch::tempdir().unwrap();
    write(one.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    write(one.path(), "reg/b.toml", "[[k]]\nid = \"b\"\n");
    write(two.path(), "reg/b.toml", "[[k]]\nid = \"b\"\n");
    write(two.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    assert_eq!(run(one.path(), CFG).text(), run(two.path(), CFG).text());
}

#[test]
fn the_lines_are_sorted_and_each_is_one_line() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    write(
        tmp.path(),
        "reg/c.toml",
        "[[k]]\nid = \"c\"\nwhat = \"two\\nlines\\tand a tab\"\n",
    );
    let all = lines(tmp.path(), CFG);
    let mut sorted = all.clone();
    sorted.sort();
    assert_eq!(all, sorted);
    assert!(all.iter().all(|l| !l.contains('\n')));
    assert!(all.iter().any(|l| l.contains("two\\nlines\\tand a tab")));
}

#[test]
fn a_changed_value_changes_the_bytes() {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = run(tmp.path(), CFG).text();
    write(
        tmp.path(),
        "reg/b.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"second\"\n",
    );
    assert_ne!(before, run(tmp.path(), CFG).text());
}

#[test]
fn sixty_files_in_nested_directories_print_the_same_bytes_whatever_the_order_of_writing_and_of_sources()
 {
    let dirs = ["alpha", "beta/inner", "gamma/deep/er", "delta"];
    let files: Vec<(String, String)> = (0 .. 60)
        .map(|i| {
            (
                format!("reg/{}/f{i:02}.toml", dirs[i % 4]),
                format!(
                    "[[k{}]]\nid = \"r{i}\"\nneeds = \"r{}\"\nwhat = \"see notes/x{i}\"\n",
                    i % 3,
                    (i + 1) % 60
                ),
            )
        })
        .collect();
    let forward = scratch::tempdir().unwrap();
    let backward = scratch::tempdir().unwrap();
    for (path, text) in &files {
        write(forward.path(), path, text);
    }
    for (path, text) in files.iter().rev() {
        write(backward.path(), path, text);
    }
    let config = |order: &[&str]| {
        let sources: String = order
            .iter()
            .map(|d| format!("[[source]]\nunder = \"reg/{d}\"\n"))
            .collect();
        format!("reference_fields = [\"needs\"]\ncitation_prefixes = [\"notes/\"]\n{sources}")
    };
    let mut reversed = dirs;
    reversed.reverse();
    let one = run(forward.path(), &config(&dirs)).text();
    assert!(one.lines().count() > 400);
    assert_eq!(one, run(backward.path(), &config(&reversed)).text());
}
