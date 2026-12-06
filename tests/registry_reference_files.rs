//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which files the gates read for references to rows: the ones git tracks, whole, whatever their
//! size. An untracked file and an ignored one are not read, and a link is read as the tracked file
//! of the tree it reaches or said not read. Each arm has its control, the same fault in a tracked
//! file, which is red, so that the quiet arms are not a gate that reads nothing. A tracked file that
//! cannot be read, missing from the working tree or not UTF-8 in its path or its text, is never
//! passed over: it fails the commit gate, the push gate and a plain run, named.

mod common;
mod reference_gate;

use std::process::Output;

use common::{push_base, stderr, taplo_present, write};
use reference_gate::{commit, gate, plain, repo, stage};

const FAULT: &str = "# Note\n\nSee {{ slot::nosuch }} here.\n";

fn red_at(out: &Output, at: &str) -> bool {
    let err = stderr(out);
    out.status.code() == Some(1)
        && err
            .lines()
            .any(|l| l.contains("ERROR [unresolved-reference]") && l.contains(at))
}

fn quiet(out: &Output) -> bool {
    out.status.code() == Some(0) && !stderr(out).contains("unresolved-reference")
}

#[test]
fn an_untracked_file_and_an_ignored_one_are_not_read_and_a_tracked_one_is() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    write(&tmp.root.join(".gitignore"), "mock/research/ignored.md\n");
    stage(&tmp, "research/tracked.md", "# Fine\n");
    commit(&tmp);
    push_base(&tmp.root);
    write(&tmp.mock("research/untracked.md"), FAULT);
    write(&tmp.mock("research/ignored.md"), FAULT);
    write(&tmp.mock("research/tracked.md"), "# Fine, edited\n");
    common::git_in_dir(&tmp.root, &["add", "mock/research/tracked.md"]);
    assert!(quiet(&gate(&tmp, "--commit")), "{}", stderr(&gate(&tmp, "--commit")));
    assert!(quiet(&plain(&tmp)), "{}", stderr(&plain(&tmp)));
    // The control: the same fault in a tracked file is read.
    write(&tmp.mock("research/tracked.md"), FAULT);
    common::git_in_dir(&tmp.root, &["add", "mock/research/tracked.md"]);
    assert!(red_at(&gate(&tmp, "--commit"), "research/tracked.md:3:"));
    commit(&tmp);
    assert!(red_at(&gate(&tmp, "--strict"), "research/tracked.md:3:"));
}

/// A tracked link to a file git tracks in the tree is read as that file, under its own path, once,
/// whether the file is among those a run reads or not, and says nothing of its own. A tracked link
/// to anything else, a document outside the tree or a directory, is said not read, naming the link,
/// and what it reaches is not read. A link whose name holds no references is not looked at.
#[test]
fn a_link_to_a_tracked_file_is_read_as_that_file_and_any_other_link_is_said_not_read() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[("research/note.md", FAULT)]);
    write(&tmp.root.join("TOP.md"), "# Top\n\nSee {{ slot::attop }} here.\n");
    let outside = mockspace_manifest::scratch::tempdir().unwrap();
    write(&outside.path().join("target.md"), "x {{ slot::vialink }}\n");
    std::fs::create_dir_all(outside.path().join("d")).unwrap();
    std::os::unix::fs::symlink("../..", tmp.mock("research/up")).unwrap();
    std::os::unix::fs::symlink("note.md", tmp.mock("research/copy.md")).unwrap();
    std::os::unix::fs::symlink("../../TOP.md", tmp.mock("research/top.md")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("target.md"), tmp.mock("research/link.md")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("d"), tmp.mock("research/dirlink.md")).unwrap();
    common::git_in_dir(&tmp.root, &["add", "-A"]);
    let commit_gate = gate(&tmp, "--commit");
    commit(&tmp);
    for (name, out) in [("commit", commit_gate), ("plain", plain(&tmp))] {
        let err = stderr(&out);
        assert!(red_at(&out, "research/note.md:3:"), "{name}: {err}");
        assert!(red_at(&out, "TOP.md:3:"), "{name}: the file a link reaches was not read: {err}");
        let said = err.lines().filter(|l| l.contains("[unresolved-reference]")).count();
        assert_eq!(said, 2, "{name}: each fault is said once, under its own path: {err}");
        for link in ["research/link.md", "research/dirlink.md"] {
            assert!(
                err.lines().any(|l| l.contains("ERROR [references-not-read]") && l.contains(link)),
                "{name}: {link} was passed over: {err}"
            );
        }
        assert!(!err.contains("vialink"), "{name}: a file outside the tree was read: {err}");
        assert!(!err.contains("research/up"), "{name}: a link to a directory was followed: {err}");
        assert!(!err.contains("copy.md"), "{name}: a link said something of its own: {err}");
    }
}

/// The files a commit gate reads are the ones the index lists, and their text is the working
/// tree's, the limit of every gate of the engine: a fault staged and put right in the working tree
/// passes, and a fault only in the working tree is red. The push gate reads the working tree too, so
/// a committed fault put right there and not committed passes.
#[test]
fn a_gate_judges_the_text_of_the_working_tree() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    const GOOD: &str = "# Note\n\nSee {{ slot::display }} here.\n";
    let staged = repo(&[("research/note.md", GOOD)]);
    stage(&staged, "research/note.md", FAULT);
    write(&staged.mock("research/note.md"), GOOD);
    assert!(quiet(&gate(&staged, "--commit")), "{}", stderr(&gate(&staged, "--commit")));
    let on_disk = repo(&[("research/note.md", GOOD)]);
    stage(&on_disk, "research/other.md", "# Other\n");
    write(&on_disk.mock("research/note.md"), FAULT);
    assert!(red_at(&gate(&on_disk, "--commit"), "research/note.md:3:"));
    let pushed = repo(&[("research/note.md", GOOD)]);
    push_base(&pushed.root);
    stage(&pushed, "research/note.md", FAULT);
    commit(&pushed);
    write(&pushed.mock("research/note.md"), GOOD);
    assert!(quiet(&gate(&pushed, "--strict")), "{}", stderr(&gate(&pushed, "--strict")));
}

/// The commit gate, then the push gate and a plain run after the commit, each failing on a file
/// that was not read, named with why.
fn each_run_says_not_read(tmp: &reference_gate::Fixture, at: &str, why: &str) {
    let commit_gate = gate(tmp, "--commit");
    commit(tmp);
    for (name, out) in [("commit", commit_gate), ("push", gate(tmp, "--strict")), ("plain", plain(tmp))] {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(
            err.lines()
                .any(|l| l.contains("ERROR [references-not-read]") && l.contains(at) && l.contains(why)),
            "{name}: no `references-not-read` at {at} saying {why:?}: {err}"
        );
    }
}

#[test]
fn a_tracked_file_deleted_from_the_working_tree_is_said_not_read() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[("research/gone.md", "# Gone\n")]);
    push_base(&tmp.root);
    std::fs::remove_file(tmp.mock("research/gone.md")).unwrap();
    write(&tmp.mock("research/other.md"), "# Other\n");
    common::git_in_dir(&tmp.root, &["add", "mock/research/other.md"]);
    // Still tracked: the deletion is not staged, so the index lists a file the tree does not hold.
    each_run_says_not_read(&tmp, "research/gone.md", "not in the working tree");
}

#[test]
fn a_tracked_file_whose_path_is_not_utf8_is_said_not_read() {
    use std::os::unix::ffi::OsStrExt;
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    push_base(&tmp.root);
    let odd = tmp.mock("research").join(std::ffi::OsStr::from_bytes(b"odd-\xff.md"));
    std::fs::create_dir_all(tmp.mock("research")).unwrap();
    std::fs::write(&odd, FAULT).unwrap();
    common::git_in_dir(&tmp.root, &["add", "-A"]);
    each_run_says_not_read(&tmp, "research/odd-", "path is not UTF-8");
}

#[test]
fn a_tracked_document_that_is_not_utf8_is_said_not_read_and_a_very_large_one_is_read_whole() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    push_base(&tmp.root);
    let mut bytes = b"\xff\xfe# Note\n\nSee {{ slot::nosuch }} here.\n".to_vec();
    bytes.extend_from_slice(&[0xc3, 0x28]);
    std::fs::create_dir_all(tmp.mock("research")).unwrap();
    std::fs::write(tmp.mock("research/binary.md"), bytes).unwrap();
    common::git_in_dir(&tmp.root, &["add", "-A"]);
    each_run_says_not_read(&tmp, "research/binary.md", "text is not UTF-8");
    common::git_in_dir(&tmp.root, &["rm", "-q", "mock/research/binary.md"]);
    commit(&tmp);
    // A file of three megabytes holds its fault on the last line, and it is found there.
    let filler = "a line of filler text that is neither a placeholder nor a fence\n".repeat(48_000);
    let lines = filler.lines().count();
    assert!(filler.len() > 3_000_000, "the control: the file is large");
    stage(&tmp, "research/large.md", &format!("{filler}See {{{{ slot::nosuch }}}} here.\n"));
    let at = format!("research/large.md:{}:", lines + 1);
    assert!(red_at(&gate(&tmp, "--commit"), &at));
}

/// A tree in no repository has no list of tracked files to read, and a run that could not read
/// the templates and documents does not pass for one that read them: it says so and fails.
#[test]
fn a_tree_in_no_repository_says_its_files_were_not_read() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = dir.path().join("mock");
    write(&mock.join("Cargo.toml"), "[workspace]\nmembers = []\nresolver = \"2\"\n");
    write(&mock.join("mockspace.toml"), reference_gate::CONFIG);
    write(&mock.join("registry/slots.toml"), "[[slot]]\nid = \"display\"\n");
    let out = common::mockspace()
        .current_dir(&mock)
        .args(["--lint-only", "--scope", "infra"])
        .output()
        .unwrap();
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("ERROR [references-not-read]"), "{err}");
}
