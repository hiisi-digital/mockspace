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
    write(
        &root.join("mockspace.toml"),
        "[project]\nname = \"fixture\"\n",
    );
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
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

const ROOT_LISTS_MOCK_CRATES: &str =
    "[workspace]\nresolver = \"2\"\nmembers = [\"mock/crates/*\"]\n";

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
    assert!(
        t.contains("workspace members"),
        "the members tree was not named:\n{t}"
    );
    assert!(
        o.status.success(),
        "a green member did not give a zero exit:\n{t}"
    );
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
    package(
        tmp.path(),
        "mock/crates/root-failing",
        "root-failing",
        false,
    );
    let o = run(tmp.path(), &["-p", "root-failing"]);
    let t = text(&o);
    assert!(
        !t.contains("no tree to test"),
        "a named member under a root manifest was not found:\n{t}"
    );
    assert!(
        !o.status.success(),
        "a failing member did not fail the run:\n{t}"
    );
}

#[test]
fn a_root_workspace_with_nothing_under_mock_has_no_tree() {
    // The control: a root manifest that lists only a crate outside `mock/` is not the mock's
    // workspace, so the message for a repository with nothing to test stands.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\"]\n",
    );
    package(tmp.path(), "launcher", "launcher-only", false);
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        t.contains("no tree to test"),
        "a repository with no tree did not say so:\n{t}"
    );
    assert!(
        !o.status.success(),
        "a repository with no tree exited zero:\n{t}"
    );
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
    package(
        tmp.path(),
        "mock/crates/mock-failing",
        "mock-failing",
        false,
    );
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
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"mock/tools/listed-tool\"]\n",
    );
    package(tmp.path(), "mock/tools/listed-tool", "listed-tool", true);
    let t = text(&run(tmp.path(), &[]));
    assert!(
        !t.contains("cannot be tested where they sit"),
        "a tool the root manifest lists was reported as unreachable:\n{t}"
    );
    assert!(
        t.contains("=== tool :"),
        "the listed tool was not run as a tree:\n{t}"
    );
}

#[test]
fn a_tool_nothing_lists_is_reported_as_unreachable() {
    // The control: the same repository with the tool left out of `members`.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(
        tmp.path(),
        "mock/crates/beside-member",
        "beside-member",
        true,
    );
    package(
        tmp.path(),
        "mock/tools/unlisted-tool",
        "unlisted-tool",
        true,
    );
    let t = text(&run(tmp.path(), &[]));
    assert!(
        t.contains("cannot be tested where they sit") && t.contains("unlisted-tool"),
        "a tool no manifest lists was not reported as unreachable:\n{t}"
    );
}

/// A root manifest that is a package and a workspace listing `mock/crates/*` and whatever else.
fn root_package(root: &Path, more_members: &str) {
    repo(
        root,
        &format!(
            "[package]\nname = \"root-pkg\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [workspace]\nresolver = \"2\"\nmembers = [\"mock/crates/*\"{more_members}]\n"
        ),
    );
    write(&root.join("src/lib.rs"), "#[test]\nfn root_passes() {}\n");
}

#[test]
fn a_glob_that_reaches_the_mock_directory_is_a_workspace_with_members() {
    // `mock/*` reaches a crate directly under `mock/`, `*/crates/*` one under `mock/crates/`.
    // Neither is a prefix of the other's text, and both are members to cargo.
    for (glob, dir, name) in [
        ("mock/*", "mock/glob-a-member", "glob-a-member"),
        ("*/crates/*", "mock/crates/glob-b-member", "glob-b-member"),
    ] {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        repo(
            tmp.path(),
            &format!("[workspace]\nresolver = \"2\"\nmembers = [\"{glob}\"]\n"),
        );
        package(tmp.path(), dir, name, false);
        let o = run(tmp.path(), &[]);
        let t = text(&o);
        assert!(
            !t.contains("no tree to test"),
            "members reached by `{glob}` were not found:\n{t}"
        );
        assert!(
            !o.status.success(),
            "the member reached by `{glob}` was not run:\n{t}"
        );
    }
}

#[test]
fn a_glob_that_reaches_nothing_under_mock_has_no_tree() {
    // The control: the same shape of glob, the crate beside `mock/` and not under it.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"*/crates/*\"]\n",
    );
    package(
        tmp.path(),
        "other/crates/glob-c-control",
        "glob-c-control",
        false,
    );
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        t.contains("no tree to test"),
        "a crate outside `mock/` made a tree:\n{t}"
    );
    assert!(
        !t.contains("glob-c-control"),
        "the crate outside `mock/` was run:\n{t}"
    );
}

#[test]
fn a_crate_a_members_glob_reaches_is_a_member() {
    // The control for the arm below: with no `exclude`, the one crate under `mock/crates/` is a
    // member, and its failing test fails the run.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\", \"mock/crates/*\"]\n",
    );
    package(tmp.path(), "launcher", "launcher-excl", true);
    package(
        tmp.path(),
        "mock/crates/skipped-crate",
        "skipped-crate",
        false,
    );
    let o = run(tmp.path(), &[]);
    assert!(
        !o.status.success(),
        "the member under `mock/crates/` was not run:\n{}",
        text(&o)
    );
}

#[test]
fn an_excluded_crate_under_a_members_glob_is_no_member() {
    // Every crate `mock/crates/*` reaches is excluded, so the workspace holds nothing under
    // `mock/` and the launcher beside it is not the mock's members. A manifest read as text
    // sees `mock/crates/*` and calls it the mock's workspace.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\", \"mock/crates/*\"]\n\
         exclude = [\"mock/crates/skipped-crate\"]\n",
    );
    package(tmp.path(), "launcher", "launcher-excl", true);
    package(
        tmp.path(),
        "mock/crates/skipped-crate",
        "skipped-crate",
        false,
    );
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        t.contains("no tree to test"),
        "an excluded crate made a tree:\n{t}"
    );
    assert!(
        !t.contains("launcher-excl"),
        "the launcher beside `mock/` was run as the mock's:\n{t}"
    );
}

#[test]
fn a_tool_a_glob_reaches_is_a_tree() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"mock/tools/*\"]\n",
    );
    package(tmp.path(), "mock/tools/glob-tool", "glob-tool", true);
    let t = text(&run(tmp.path(), &[]));
    assert!(
        !t.contains("cannot be tested where they sit"),
        "a tool a glob reaches was reported as unreachable:\n{t}"
    );
    assert!(
        t.contains("=== tool :"),
        "the tool was not run as a tree:\n{t}"
    );
}

#[test]
fn a_tool_named_only_in_exclude_is_run_where_it_sits() {
    // Cargo builds an excluded crate as a workspace of its own, so it is no orphan, and the
    // text of the manifest naming it is no reason to say it is a member.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"mock/crates/*\"]\n\
         exclude = [\"mock/tools/excluded-tool\"]\n",
    );
    package(tmp.path(), "mock/crates/excl-beside", "excl-beside", true);
    package(
        tmp.path(),
        "mock/tools/excluded-tool",
        "excluded-tool",
        true,
    );
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        !t.contains("cannot be tested where they sit"),
        "an excluded tool was reported as unreachable:\n{t}"
    );
    assert!(
        t.contains("=== tool :"),
        "the excluded tool was not run as a tree:\n{t}"
    );
    assert!(
        o.status.success(),
        "the run with an excluded tool was not green:\n{t}"
    );
}

#[test]
fn a_tool_a_comment_names_is_still_unreachable() {
    // The control: the tool's path is in the manifest as a comment, and cargo refuses the tool
    // where it sits all the same.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(
        tmp.path(),
        "# \"mock/tools/commented-tool\" is not a member\n\
         [workspace]\nresolver = \"2\"\nmembers = [\"mock/crates/*\"]\n",
    );
    package(tmp.path(), "mock/crates/comm-beside", "comm-beside", true);
    package(
        tmp.path(),
        "mock/tools/commented-tool",
        "commented-tool",
        true,
    );
    let t = text(&run(tmp.path(), &[]));
    assert!(
        t.contains("cannot be tested where they sit") && t.contains("commented-tool"),
        "a tool only a comment names was not reported as unreachable:\n{t}"
    );
}

#[test]
fn a_root_that_is_a_package_runs_the_members_under_mock() {
    // A bare `cargo test` from `mock/` reaches only the root package of such a manifest, whose
    // test passes, so a failing member goes unrun and the run is green.
    // Under the runner with selection, where it is installed, and under plain `cargo test`.
    for extra in [&[][..], &["--plain"][..]] {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        root_package(tmp.path(), "");
        package(tmp.path(), "mock/crates/pkg-failing", "pkg-failing", false);
        let o = run(tmp.path(), extra);
        let t = text(&o);
        assert!(
            !o.status.success(),
            "the failing member under `mock/` was passed over (extra {extra:?}):\n{t}"
        );
    }
}

#[test]
fn a_root_that_is_a_package_runs_the_named_member() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    root_package(tmp.path(), "");
    package(tmp.path(), "mock/crates/pkg-named", "pkg-named", false);
    let o = run(tmp.path(), &["-p", "pkg-named"]);
    assert!(
        !o.status.success(),
        "the named member was not run:\n{}",
        text(&o)
    );
}

#[test]
fn a_root_that_is_a_package_runs_no_launcher_beside_mock() {
    // The control: the members under `mock/` pass and a member outside it fails. Only the first
    // are the tree, so the run is green, and `--workspace` does not widen it.
    for extra in [&[][..], &["--workspace"][..]] {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        root_package(tmp.path(), ", \"launcher\"");
        package(tmp.path(), "mock/crates/pkg-passing", "pkg-passing", true);
        package(tmp.path(), "launcher", "launcher-failing", false);
        let o = run(tmp.path(), extra);
        let t = text(&o);
        assert!(
            o.status.success() && !t.contains("launcher-failing"),
            "a member outside `mock/` was run as the mock's (extra {extra:?}):\n{t}"
        );
    }
}

#[test]
fn a_run_that_excludes_every_member_runs_no_root_package() {
    // The one member under `mock/crates/` is excluded, so the members tree is empty. A bare
    // `cargo test` from `mock/` would run the root package in its place and end green. Under the
    // runner with selection, where it is installed, and under plain `cargo test`.
    for extra in [
        &["--exclude", "all-excluded"][..],
        &["--plain", "--exclude", "all-excluded"][..],
    ] {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        root_package(tmp.path(), "");
        package(tmp.path(), "mock/crates/all-excluded", "all-excluded", true);
        let o = run(tmp.path(), extra);
        let t = text(&o);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert!(
            !t.contains("root_passes") && !t.contains("root_pkg"),
            "the root package was run in place of the excluded members (extra {extra:?}):\n{t}"
        );
        assert!(
            stderr.contains("every member was excluded and nothing of the members was run"),
            "the run did not say on standard error that every member was excluded (extra {extra:?}):\n{t}"
        );
        assert!(
            t.contains("no tree to test") && !o.status.success(),
            "a run with no tree left did not end `no tree to test` (extra {extra:?}):\n{t}"
        );
    }
}

#[test]
fn a_run_that_excludes_one_of_two_members_runs_the_other() {
    // The control: the member left is the failing one, so the run fails on it and says nothing
    // of every member excluded.
    for extra in [
        &["--exclude", "ctl-excluded"][..],
        &["--plain", "--exclude", "ctl-excluded"][..],
    ] {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        root_package(tmp.path(), "");
        package(tmp.path(), "mock/crates/ctl-excluded", "ctl-excluded", true);
        package(tmp.path(), "mock/crates/ctl-failing", "ctl-failing", false);
        let o = run(tmp.path(), extra);
        let t = text(&o);
        assert!(
            !o.status.success(),
            "the member left after `--exclude` was not run (extra {extra:?}):\n{t}"
        );
        assert!(
            !t.contains("every member was excluded"),
            "a run with a member left said every member was excluded (extra {extra:?}):\n{t}"
        );
    }
}

#[test]
fn a_green_plain_run_leaves_no_history_at_the_repository_root() {
    // The plain run keeps no history, which the guide says, and what it keeps of its own is
    // under `mock/target/`. A history at the repository's root is where a reader of the
    // workspace's manifest would put it.
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/hist-plain", "hist-plain", true);
    let o = run(tmp.path(), &["--plain"]);
    let t = text(&o);
    assert!(
        o.status.success(),
        "a green member did not give a zero exit:\n{t}"
    );
    assert!(
        !tmp.path().join("test-history").exists(),
        "a history was written at the repository's root:\n{t}"
    );
    assert!(
        tmp.path().join("mock/target/mockspace-test-state").is_dir(),
        "the run kept nothing under `mock/target/`:\n{t}"
    );
}

fn nextest_here() -> bool {
    std::process::Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn the_runner_with_selection_records_its_history_under_mock() {
    if !nextest_here() {
        eprintln!("cargo-nextest is not installed; the nextest path is not exercised here");
        return;
    }
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    repo(tmp.path(), ROOT_LISTS_MOCK_CRATES);
    package(tmp.path(), "mock/crates/hist-nextest", "hist-nextest", true);
    // Selection reads what git tracks, so this one is a repository in fact.
    fs::remove_dir_all(tmp.path().join(".git")).unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(tmp.path())
        .status()
        .unwrap();
    assert!(init.success(), "git init");
    let o = run(tmp.path(), &[]);
    let t = text(&o);
    assert!(
        o.status.success(),
        "a green member did not give a zero exit:\n{t}"
    );
    assert!(
        tmp.path().join("mock/test-history").is_dir(),
        "a green run recorded no history under `mock/`:\n{t}"
    );
    assert!(
        !tmp.path().join("test-history").exists(),
        "a history was written at the repository's root:\n{t}"
    );
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
