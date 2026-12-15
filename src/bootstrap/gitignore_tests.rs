//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[test]
fn adds_catch_all_target_to_empty_repo() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let mut actions = Vec::new();
    ensure_gitignore(dir.path(), &mut actions);
    let content = fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    assert!(
        content.lines().any(|l| l.trim() == "target/"),
        "expected a catch-all `target/` line, got:\n{content}"
    );
    assert_eq!(actions.len(), 1, "expected one action recorded");
}

#[test]
fn preserves_existing_entries() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    fs::write(dir.path().join(".gitignore"), "/target\n.DS_Store\n*.swp\n").unwrap();
    let mut actions = Vec::new();
    ensure_gitignore(dir.path(), &mut actions);
    let content = fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    assert!(
        content.contains(".DS_Store"),
        "clobbered existing entries:\n{content}"
    );
    assert!(
        content.contains("*.swp"),
        "clobbered existing entries:\n{content}"
    );
    assert!(
        content.lines().any(|l| l.trim() == "target/"),
        "did not add catch-all target/:\n{content}"
    );
}

#[test]
fn idempotent_when_catch_all_present() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let mut actions = Vec::new();
    ensure_gitignore(dir.path(), &mut actions);
    let after_first = fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    let mut actions2 = Vec::new();
    ensure_gitignore(dir.path(), &mut actions2);
    let after_second = fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    assert_eq!(after_first, after_second, "second run mutated the file");
    assert!(
        actions2.is_empty(),
        "second run recorded an action: {actions2:?}"
    );
}

/// A repository with a bench tree gets the one anchored line for its index,
/// beside what its `.gitignore` held, once however often the bootstrap runs;
/// one with no bench tree gets nothing. The mock directory is taken as given,
/// absolute or relative to the root.
#[test]
fn the_results_index_is_ignored_where_there_is_a_bench_tree() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(".gitignore"), ".DS_Store\n").unwrap();
    let mut actions = Vec::new();
    ensure_results_index_ignored(root, &root.join("mock"), &mut actions);
    assert_eq!(fs::read_to_string(root.join(".gitignore")).unwrap(), ".DS_Store\n");
    assert!(actions.is_empty(), "no bench tree, no action: {actions:?}");

    fs::create_dir_all(root.join("mock/benches")).unwrap();
    ensure_results_index_ignored(root, &root.join("mock"), &mut actions);
    let first = fs::read_to_string(root.join(".gitignore")).unwrap();
    assert!(first.starts_with(".DS_Store\n"), "{first}");
    assert_eq!(
        first.lines().filter(|l| *l == "/mock/benches/results/INDEX.md").count(),
        1,
        "{first}"
    );
    assert_eq!(actions.len(), 1, "{actions:?}");

    ensure_results_index_ignored(root, Path::new("mock"), &mut actions);
    assert_eq!(fs::read_to_string(root.join(".gitignore")).unwrap(), first, "second run changed it");
    assert_eq!(actions.len(), 1, "second run recorded an action: {actions:?}");
}
