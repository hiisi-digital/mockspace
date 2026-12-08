//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn package(dir: &Path, name: &str) {
    write(
        &dir.join("Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"),
    );
    write(&dir.join("src/lib.rs"), "");
}

fn workspace(members: &str, exclude: &str) -> String {
    format!("[workspace]\nresolver = \"2\"\nmembers = {members}\nexclude = {exclude}\n")
}

/// The same path as cargo prints it, which resolves links the temporary directory may hold.
fn same(a: &Path, b: &Path) -> bool {
    a.canonicalize().unwrap() == b.canonicalize().unwrap()
}

#[test]
fn a_workspace_in_the_mock_directory_is_that_manifest() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("mock/Cargo.toml"),
        &workspace("[\"crates/one\"]", "[]"),
    );
    package(&root.join("mock/crates/one"), "ws-here-one");
    let Located::Within(m) = locate(&root.join("mock"), root) else {
        panic!("not found");
    };
    assert!(same(&m, &root.join("mock/Cargo.toml")), "{m:?}");
}

#[test]
fn a_workspace_above_the_mock_directory_is_that_manifest() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("Cargo.toml"),
        &workspace("[\"mock/crates/*\"]", "[]"),
    );
    package(&root.join("mock/crates/one"), "ws-above-one");
    let Located::Within(m) = locate(&root.join("mock"), root) else {
        panic!("not found");
    };
    assert!(same(&m, &root.join("Cargo.toml")), "{m:?}");
}

#[test]
fn a_workspace_outside_the_repository_is_named_and_not_taken() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let over = tmp.path();
    let root = over.join("repo");
    write(
        &over.join("Cargo.toml"),
        &workspace("[\"repo/mock/crates/*\"]", "[]"),
    );
    package(&root.join("mock/crates/one"), "ws-outside-one");
    let found = locate(&root.join("mock"), &root);
    assert!(
        matches!(&found, Located::Outside(m) if same(m, &over.join("Cargo.toml"))),
        "{found:?}"
    );
}

#[test]
fn no_manifest_anywhere_is_nothing() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("repo");
    std::fs::create_dir_all(root.join("mock")).unwrap();
    // Nothing above the temporary directory is a manifest either.
    assert_eq!(locate(&root.join("mock"), &root), Located::Nothing);
}

#[test]
fn a_manifest_in_the_mock_directory_that_does_not_load_is_still_the_answer() {
    // Cargo fails on it, and the run that follows is cargo's own and says why.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("mock/Cargo.toml"), "[workspace\n");
    let found = locate(&root.join("mock"), root);
    assert!(
        matches!(&found, Located::Within(m) if same(m, &root.join("mock/Cargo.toml"))),
        "{found:?}"
    );
}

#[test]
fn a_crate_that_is_a_member_is_not_refused() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("Cargo.toml"),
        &workspace("[\"mock/tools/*\"]", "[]"),
    );
    package(&root.join("mock/tools/glob-member"), "refuse-glob-member");
    assert!(!refuses_where_it_sits(&root.join("mock/tools/glob-member")));
}

#[test]
fn a_crate_the_workspace_excludes_is_not_refused() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("Cargo.toml"),
        &workspace("[\"mock/crates/*\"]", "[\"mock/tools/excluded\"]"),
    );
    package(&root.join("mock/crates/beside"), "refuse-beside-excl");
    package(&root.join("mock/tools/excluded"), "refuse-excluded");
    assert!(!refuses_where_it_sits(&root.join("mock/tools/excluded")));
}

#[test]
fn a_crate_the_workspace_leaves_out_is_refused() {
    // Named only in a comment, which a text search finds and cargo does not.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("Cargo.toml"),
        &format!(
            "# \"mock/tools/left-out\"\n{}",
            workspace("[\"mock/crates/*\"]", "[]")
        ),
    );
    package(&root.join("mock/crates/beside"), "refuse-beside");
    package(&root.join("mock/tools/left-out"), "refuse-left-out");
    assert!(refuses_where_it_sits(&root.join("mock/tools/left-out")));
}

#[test]
fn a_manifest_that_does_not_parse_is_not_a_refusal() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    write(&root.join("mock/tools/broken/Cargo.toml"), "[package\n");
    assert!(!refuses_where_it_sits(&root.join("mock/tools/broken")));
}
