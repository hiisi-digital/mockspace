//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock test` finds the members of a workspace whose manifest is the repository's root.
//!
//! A repository may keep its workspace manifest at the root, listing its crates under
//! `mock/crates/`, and have no `mock/Cargo.toml` at all. Cargo reaches that workspace from
//! `mock/`, so every other cargo this engine runs finds the members. The test verb looked for
//! the manifest only under `mock/`, found none, and ended `no tree to test` on a repository full
//! of tests, or ran the tool and lint trees alone and exited green.
//!
//! What must not go wrong here is the finding, in both directions. A version that reads any root
//! manifest as the mock workspace would run a launcher's tests as the members, and one that reads
//! none leaves the members out and still exits zero, so the controls matter as much as the arms.
//!
//! Each fixture crate has a name no other arm uses. Every arm builds into one shared
//! `CARGO_TARGET_DIR`, and two crates of one name at different paths collide on cargo's
//! fingerprint.

mod common;

use std::fs;
use std::path::Path;
use std::process::Output;
use std::sync::Mutex;

/// One arm at a time, for the shared build directory.
static LOCK: Mutex<()> = Mutex::new(());

fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

/// A repository with `root_manifest` at its root and the configuration the engine needs.
fn repo(root: &Path, root_manifest: &str) {
    write(&root.join("Cargo.toml"), root_manifest);
    write(&root.join("mockspace.toml"), "[project]\nname = \"fixture\"\n");
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(root.join("mock")).unwrap();
}

/// A package at `dir` below the root, with one test that passes or fails.
fn package(root: &Path, dir: &str, name: &str, passes: bool) {
    write(
        &root.join(dir).join("Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"),
    );
    let body = if passes {
        "#[test]\nfn passes() {}\n"
    } else {
        "#[test]\nfn fails() { panic!(\"this arm must make the run fail\"); }\n"
    };
    write(&root.join(dir).join("src/lib.rs"), body);
}

fn run(root: &Path, extra: &[&str]) -> Output {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    common::mockspace()
        .args(["--dir", "mock", "test"])
        .args(extra)
        .current_dir(root)
        .env("CARGO_BUILD_JOBS", "2")
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

const ROOT_LISTS_MOCK_CRATES: &str = "[workspace]\nresolver = \"2\"\nmembers = [\"mock/crates/*\"]\n";

#[test]
fn it_reaches_the_members_of_a_workspace_at_the_repository_root() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/root-member", "root-member", true);
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        !t.contains("no tree to test"),
        "the members under a root manifest were not found:\n{t}"
    );
    assert!(t.contains("workspace members"), "the members tree was not named:\n{t}");
    assert!(o.status.success(), "a green member did not give a zero exit:\n{t}");
}

#[test]
fn the_member_graph_is_read_from_a_workspace_at_the_repository_root() {
    // What selection and the history are built on, which runs where cargo-nextest is installed
    // and so is not reached by the arms above on a machine without it. Cargo finds the workspace
    // from `mock/`, so the graph holds the member under it.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/graph-member", "graph-member", true);
    let graph = mockspace::suite::graph::Graph::read(&tmp.path().join("mock")).unwrap();
    assert!(
        graph.members.iter().any(|m| m == "graph-member"),
        "the graph did not hold the member: {:?}",
        graph.members
    );
}

#[test]
fn it_runs_a_named_member_of_a_workspace_at_the_repository_root() {
    // The failing test is what shows the member ran. A tree that was named and never entered
    // exits zero, and reads exactly like one that passed.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/root-failing", "root-failing", false);
    let o = run(tmp.path(), &["-p", "root-failing"]);
    let t = text(&o);
    assert!(
        !t.contains("no tree to test"),
        "a named member under a root manifest was not found:\n{t}"
    );
    assert!(!o.status.success(), "a failing member did not fail the run:\n{t}");
}

#[test]
fn a_root_workspace_with_nothing_under_mock_has_no_tree() {
    // The control: a root manifest that lists only a crate outside `mock/` is not the mock's
    // workspace, so the message for a repository with nothing to test stands.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\"]\n");
    package(tmp.path(), "launcher", "launcher-only", false);
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(t.contains("no tree to test"), "a repository with no tree did not say so:\n{t}");
    assert!(!o.status.success(), "a repository with no tree exited zero:\n{t}");
    assert!(
        !t.contains("launcher-only"),
        "the launcher outside `mock/` was run as the mock's members:\n{t}"
    );
}

#[test]
fn the_manifest_under_mock_wins_over_a_root_one() {
    // The root workspace holds a launcher and leaves `mock/` out; `mock/Cargo.toml` is the
    // workspace with the member. The member's failing test must fail the run, and the
    // launcher's must not be what ran.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\"]\nexclude = [\"mock\"]\n",
    );
    package(tmp.path(), "launcher", "launcher-passing", true);
    write(
        &tmp.path().join("mock/Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/mock-failing\"]\n",
    );
    package(tmp.path(), "mock/crates/mock-failing", "mock-failing", false);
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        !o.status.success(),
        "the member under `mock/Cargo.toml` was not the one run:\n{t}"
    );
}

#[test]
fn a_tool_a_root_manifest_lists_is_not_reported_as_unreachable() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), "[workspace]\nresolver = \"2\"\nmembers = [\"mock/tools/listed-tool\"]\n");
    package(tmp.path(), "mock/tools/listed-tool", "listed-tool", true);
    let t = text(&run(tmp.path(), &[]));
    assert!(
        !t.contains("cannot be tested where they sit"),
        "a tool the root manifest lists was reported as unreachable:\n{t}"
    );
    assert!(t.contains("=== tool :"), "the listed tool was not run as a tree:\n{t}");
}

#[test]
fn a_tool_nothing_lists_is_reported_as_unreachable() {
    // The control: the same repository with the tool left out of `members`.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/beside-member", "beside-member", true);
    package(tmp.path(), "mock/tools/unlisted-tool", "unlisted-tool", true);
    let t = text(&run(tmp.path(), &[]));
    assert!(
        t.contains("cannot be tested where they sit") && t.contains("unlisted-tool"),
        "a tool no manifest lists was not reported as unreachable:\n{t}"
    );
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
