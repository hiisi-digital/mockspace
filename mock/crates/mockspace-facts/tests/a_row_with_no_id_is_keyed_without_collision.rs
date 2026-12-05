//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The key of a row with no id is a digest over what the row holds, and two rows that hold
//! different things never share one, whatever bytes their values contain.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use helper_lines::lines;
use helper_write::write;
use mockspace_manifest::scratch;

/// The key of the one row of `rows`, which has no id.
fn key_of(rows: &str) -> String {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", rows);
    let all = lines(tmp.path(), "");
    let row = all
        .iter()
        .find(|l| l.starts_with("row\tk::~"))
        .unwrap_or_else(|| panic!("{all:?}"));
    row.split('\t').nth(1).unwrap().to_string()
}

#[test]
fn a_value_holding_the_old_separators_does_not_make_two_rows_one() {
    let joined = key_of("[[k]]\na = \"x\\u001Eb\\u001Fy\"\n");
    let split = key_of("[[k]]\na = \"x\"\nb = \"y\"\n");
    assert_ne!(joined, split);
}

#[test]
fn a_string_and_an_integer_that_print_alike_are_two_rows() {
    assert_ne!(key_of("[[k]]\nn = 1\n"), key_of("[[k]]\nn = \"1\"\n"));
}

#[test]
fn a_float_and_an_integer_that_print_alike_are_two_rows() {
    assert_ne!(key_of("[[k]]\nn = 1\n"), key_of("[[k]]\nn = 1.0\n"));
}

#[test]
fn a_name_that_runs_into_a_value_does_not_make_two_rows_one() {
    assert_ne!(key_of("[[k]]\nab = \"c\"\n"), key_of("[[k]]\na = \"bc\"\n"));
}

#[test]
fn the_same_row_written_twice_has_one_key() {
    assert_eq!(
        key_of("[[k]]\na = \"x\"\nb = 2\n"),
        key_of("[[k]]\na = \"x\"\nb = 2\n")
    );
}
