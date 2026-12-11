//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

// ── a file an arm compiles in by path ──

/// The arm's source, which names a file of the repository's own source tree by `#[path]`.
fn arm_naming(path: &str) -> String {
    format!("#[path = \"{path}\"]\nmod shared;\npub fn f() {{}}\n")
}

const ARM: &str = "benches/sample/arms/a/src/lib.rs";
const UP: &str = "../../../../../../";

#[test]
fn a_file_an_arm_compiles_in_by_path_moves_the_digest() {
    let (_t, root, mock) = repo();
    write(&mock.join(ARM), &arm_naming(&format!("{UP}engine/shared.rs")));
    write(&root.join("engine/shared.rs"), "pub fn g() {}\n");
    let before = now(&root, &mock);
    write(&root.join("engine/shared.rs"), "pub fn g() { 1; }\n");
    assert_ne!(before, now(&root, &mock));
}

#[test]
fn a_file_that_file_compiles_in_by_path_moves_the_digest() {
    let (_t, root, mock) = repo();
    write(&mock.join(ARM), &arm_naming(&format!("{UP}engine/shared.rs")));
    write(
        &root.join("engine/shared.rs"),
        "#[path = \"deeper/more.rs\"]\nmod more;\n",
    );
    write(&root.join("engine/deeper/more.rs"), "pub fn g() {}\n");
    let before = now(&root, &mock);
    write(&root.join("engine/deeper/more.rs"), "pub fn g() { 1; }\n");
    assert_ne!(
        before,
        now(&root, &mock),
        "the chain is followed through every file it names"
    );
}

#[test]
fn a_file_beside_the_included_one_that_nothing_names_does_not_move_the_digest() {
    let (_t, root, mock) = repo();
    write(&mock.join(ARM), &arm_naming(&format!("{UP}engine/shared.rs")));
    write(&root.join("engine/shared.rs"), "");
    write(&root.join("engine/other.rs"), "pub fn g() {}\n");
    let before = now(&root, &mock);
    write(&root.join("engine/other.rs"), "pub fn g() { 1; }\n");
    assert_eq!(before, now(&root, &mock));
}

#[test]
fn a_path_that_names_no_file_is_no_input_and_no_failure() {
    let (_t, root, mock) = repo();
    write(&mock.join(ARM), &arm_naming(&format!("{UP}engine/absent.rs")));
    let before = now(&root, &mock);
    write(&root.join("engine/absent.rs"), "pub fn g() {}\n");
    assert_ne!(before, now(&root, &mock), "once the file exists it is an input");
}

#[test]
fn a_path_in_a_comment_is_not_followed() {
    let (_t, root, mock) = repo();
    write(
        &mock.join(ARM),
        &format!("// #[path = \"{UP}engine/shared.rs\"]\npub fn f() {{}}\n"),
    );
    write(&root.join("engine/shared.rs"), "pub fn g() {}\n");
    let before = now(&root, &mock);
    write(&root.join("engine/shared.rs"), "pub fn g() { 1; }\n");
    assert_eq!(before, now(&root, &mock));
}

#[test]
fn files_that_name_each_other_by_path_end_and_are_both_inputs() {
    let (_t, root, mock) = repo();
    write(&mock.join(ARM), &arm_naming(&format!("{UP}engine/a.rs")));
    write(&root.join("engine/a.rs"), "#[path = \"b.rs\"]\nmod b;\n");
    write(&root.join("engine/b.rs"), "#[path = \"a.rs\"]\nmod a;\n");
    let before = now(&root, &mock);
    write(&root.join("engine/b.rs"), "#[path = \"a.rs\"]\nmod a;\n// changed\n");
    assert_ne!(before, now(&root, &mock));
}

#[test]
fn a_path_in_a_file_that_is_not_rust_is_not_followed() {
    let (_t, root, mock) = repo();
    write(
        &mock.join("benches/sample/notes.md"),
        &format!("#[path = \"{UP}engine/shared.rs\"]\n"),
    );
    write(&root.join("engine/shared.rs"), "pub fn g() {}\n");
    let before = now(&root, &mock);
    write(&root.join("engine/shared.rs"), "pub fn g() { 1; }\n");
    assert_eq!(before, now(&root, &mock));
}
