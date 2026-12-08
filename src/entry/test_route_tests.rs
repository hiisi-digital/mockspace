//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::fs;
use std::path::Path;

use super::*;

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

/// `<root>/mock` is a workspace declaring `fast`; `<root>/mock/tools/own` is its
/// own cargo root, `<root>/mock/tools/member` is not one.
fn trees(root: &Path) {
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nmembers = [\"tools/member\"]\n\n[profile.fast]\nopt-level = 1\n",
    );
    write(
        &root.join("mock/tools/own/Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"own\"\nversion = \"0.0.0\"\n",
    );
    write(
        &root.join("mock/tools/member/Cargo.toml"),
        "[package]\nname = \"member\"\nversion = \"0.0.0\"\n",
    );
}

/// What cargo knows in a tree decides where a profile goes: its own profiles,
/// the tree's manifest, the workspace above a tree that is not a root, and a
/// configuration file in reach. The profile of a workspace manifest does not
/// reach a tree that is its own root.
#[test]
fn a_profile_is_declared_where_cargo_knows_it_in_that_tree() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    trees(root);
    let own = root.join("mock/tools/own");
    let member = root.join("mock/tools/member");
    for builtin in ["dev", "release", "test", "bench"] {
        assert!(
            declares(&own, builtin),
            "{builtin} is cargo's own, in every tree"
        );
    }
    assert!(
        !declares(&own, "fast"),
        "a cargo root does not read the manifest above it"
    );
    assert!(
        declares(&member, "fast"),
        "a member reads the workspace's profiles"
    );
    assert!(declares(&root.join("mock"), "fast"));
    assert!(!declares(&own, "nowhere") && !declares(&member, "nowhere"));
    // A profile of the tree's own manifest.
    write(
        &own.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"own\"\nversion = \"0.0.0\"\n\n[profile.mine]\nopt-level = 2\n",
    );
    assert!(declares(&own, "mine"));
    // A configuration file above the tree, and the same name given in text only.
    assert!(!declares(&own, "fromconfig"));
    write(
        &root.join("mock/.cargo/config.toml"),
        "[profile.fromconfig]\nopt-level = 2\n",
    );
    assert!(declares(&own, "fromconfig"));
    assert!(declares(&member, "fromconfig"));
    // Parsed and not searched: the word in a comment or a string declares nothing.
    write(
        &root.join("mock/tools/own/Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"own\"\nversion = \"0.0.0\"\ndescription = \"[profile.texty]\"\n# [profile.commented]\n",
    );
    assert!(!declares(&own, "texty") && !declares(&own, "commented"));
}

/// What a plain `cargo test` in a tree is given: what cargo reads, the profile as
/// `--profile` where the tree knows it, and each word left out or not given, said.
#[test]
fn a_tree_under_plain_cargo_test_is_given_only_what_it_reads_and_says_the_rest() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    trees(root);
    let own = root.join("mock/tools/own");
    // The members' tree takes the profile as the workspace's own.
    let g = plain(
        &root.join("mock"),
        true,
        &words("--features x --cargo-profile fast --retries 2"),
    );
    assert_eq!(g.words, words("--features x --profile fast"));
    assert_eq!(g.notes, vec![
        "left out of cargo test, which does not read it: --retries 2"
    ]);
    // A tool tree that is its own root does not know it, and says so.
    let g = plain(&own, false, &words("--profile=fast --release"));
    assert_eq!(g.words, words("--release"));
    assert_eq!(g.notes, vec![
        "profile fast not declared here; this tree runs in its own test profile"
    ]);
    // One of cargo's own reaches every tree, `--release` too.
    let g = plain(&own, false, &words("--profile release -r"));
    assert_eq!(g.words, words("-r --profile release"));
    assert!(g.notes.is_empty(), "{:?}", g.notes);
    // The test binaries' words are theirs and are never read or moved.
    let g = plain(
        &own,
        false,
        &words("--profile release -- --retries 2 --profile x"),
    );
    assert_eq!(
        g.words,
        words("--profile release -- --retries 2 --profile x")
    );
    assert!(g.notes.is_empty());
}

/// The bench tree is given `--release` and a profile it knows, and nothing else
/// of the caller's line.
#[test]
fn the_bench_tree_is_given_release_and_a_profile_it_knows_and_nothing_else() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    trees(root);
    let dir = root.join("mock/benches");
    fs::create_dir_all(&dir).unwrap();
    let g = bench(&dir, &words("--features x --release --retries 2 -j 4"));
    assert_eq!(g.words, words("--release"));
    let g = bench(&dir, &words("--profile fast"));
    assert!(g.words.is_empty());
    assert_eq!(g.notes.len(), 1, "{:?}", g.notes);
    let g = bench(&dir, &words("--profile bench"));
    assert_eq!(g.words, words("--profile bench"));
}

/// Every spelling of the profile is taken out, the last named wins, and what
/// follows a `--` is never read.
#[test]
fn every_spelling_of_the_profile_is_taken_out_and_the_last_named_wins() {
    for spelling in ["--profile x", "--profile=x", "--cargo-profile x", "--cargo-profile=x"] {
        let (rest, p) = take_profile(&words(&format!("--release {spelling} --features y")));
        assert_eq!(p.as_deref(), Some("x"), "{spelling}");
        assert_eq!(rest, words("--release --features y"), "{spelling}");
    }
    let (rest, p) = take_profile(&words("--profile a --cargo-profile=b"));
    assert_eq!((rest, p.as_deref()), (vec![], Some("b")));
    let (rest, p) = take_profile(&words("-- --profile a"));
    assert_eq!((rest, p), (words("-- --profile a"), None));
}
