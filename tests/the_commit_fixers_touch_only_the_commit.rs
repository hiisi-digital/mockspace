//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The commit fixers rewrite the staged files and no other file of the tree.
//!
//! `rustfmt` given a file formats the files that file declares with `mod` as well, so a staged
//! `mod.rs` or `lib.rs` rewrapped every child module beside it, and the commit carried none of
//! them. They stayed in the tree as uncommitted changes nobody had made.

mod common;

use std::fs;

const CHILD: &str = "pub fn  b( )  ->u8{ 1 }\n";

/// A repository with a library file that declares a module, the module's file beside it, and a
/// formatter configuration, all committed, the two source files unformatted.
fn repository(root: &std::path::Path) {
    common::git_init(root);
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"fx\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("a manifest");
    fs::write(
        root.join("rustfmt.toml"),
        "max_width = 100\nuse_small_heuristics = \"Off\"\n",
    )
    .expect("a formatter configuration");
    fs::create_dir_all(root.join("src")).expect("src");
    fs::write(
        root.join("src/lib.rs"),
        "mod child;\npub fn  a( )  ->u8{ 1 }\n",
    )
    .expect("a lib.rs");
    fs::write(root.join("src/child.rs"), CHILD).expect("a child module");
    common::git_in_dir(root, &[
        "add",
        "Cargo.toml",
        "rustfmt.toml",
        "src/lib.rs",
        "src/child.rs",
    ]);
    common::git_in_dir(root, &["commit", "-q", "-m", "chore: start"]);
    assert_eq!(
        common::git_in_dir(root, &["status", "--porcelain"]),
        "",
        "the repository starts clean"
    );
}

#[test]
fn the_commit_fixers_touch_only_the_staged_files() {
    let tmp = mockspace_manifest::scratch::tempdir().expect("a temporary directory");
    let root = tmp.path();
    repository(root);

    fs::write(
        root.join("src/lib.rs"),
        "mod child;\npub fn  a( )  ->u8{ 2 }\n",
    )
    .expect("an edit");
    common::git_in_dir(root, &["add", "src/lib.rs"]);

    let actions = mockspace::autofix::run(root, true, false);

    // the control: the staged file was formatted, or the check below says nothing of the fixers
    let lib = fs::read_to_string(root.join("src/lib.rs")).expect("the staged file after");
    assert!(
        lib.contains("pub fn a() -> u8 {\n    2\n}"),
        "the staged file was not formatted ({actions:?}):\n{lib}"
    );
    assert_eq!(
        common::git_in_dir(root, &["status", "--porcelain"]),
        "M  src/lib.rs\n",
        "the fixers left something in the tree beside the staged file"
    );
    assert_eq!(
        fs::read_to_string(root.join("src/child.rs")).expect("the child after"),
        CHILD,
        "the module the staged file declares was rewritten"
    );
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
