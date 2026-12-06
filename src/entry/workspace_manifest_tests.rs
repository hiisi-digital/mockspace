//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn workspace(members: &str) -> String {
    format!("[workspace]\nresolver = \"2\"\nmembers = {members}\n")
}

/// A repository root and its `mock/` directory, with nothing written yet.
fn tree() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let mock = root.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    (tmp, root, mock)
}

#[test]
fn the_manifest_under_mock_comes_first() {
    let (_tmp, root, mock) = tree();
    write(&root.join("Cargo.toml"), &workspace("[\"mock/crates/*\"]"));
    write(&mock.join("Cargo.toml"), &workspace("[\"crates/one\"]"));
    assert_eq!(find(&mock, &root), Some(mock.join("Cargo.toml")));
}

#[test]
fn a_root_manifest_listing_crates_under_mock_is_found() {
    for members in ["[\"mock/crates/*\"]", "[\"./mock/crates/one/\"]", "[\"launcher\", \"mock/tools/t\"]"] {
        let (_tmp, root, mock) = tree();
        write(&root.join("Cargo.toml"), &workspace(members));
        assert_eq!(
            find(&mock, &root),
            Some(root.join("Cargo.toml")),
            "members {members} were not read as under `mock/`"
        );
    }
}

#[test]
fn a_root_manifest_listing_nothing_under_mock_is_not() {
    // A launcher beside the mock tree, and a name that only starts like it.
    for body in [
        "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\"]\nexclude = [\"mock\"]\n",
        "[workspace]\nresolver = \"2\"\nmembers = [\"mockery/crates/*\"]\n",
        "[workspace]\nresolver = \"2\"\n",
    ] {
        let (_tmp, root, mock) = tree();
        write(&root.join("Cargo.toml"), body);
        assert_eq!(find(&mock, &root), None, "read as the mock's workspace:\n{body}");
    }
}

#[test]
fn a_lone_package_under_mock_stays_the_manifest() {
    let (_tmp, root, mock) = tree();
    write(
        &mock.join("Cargo.toml"),
        "[package]\nname = \"lone\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    assert_eq!(find(&mock, &root), Some(mock.join("Cargo.toml")));
}

#[test]
fn a_manifest_above_the_repository_is_not_read() {
    let (_tmp, over, _) = tree();
    let root = over.join("repo");
    let mock = root.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    write(&over.join("Cargo.toml"), &workspace("[\"repo/mock/crates/*\"]"));
    assert_eq!(find(&mock, &root), None);
}

#[test]
fn a_root_manifest_that_declares_no_workspace_is_not_found() {
    let (_tmp, root, mock) = tree();
    write(
        &root.join("Cargo.toml"),
        "[package]\nname = \"top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    assert_eq!(find(&mock, &root), None);
}

#[test]
fn nothing_at_all_is_none() {
    let (_tmp, root, mock) = tree();
    assert_eq!(find(&mock, &root), None);
}
