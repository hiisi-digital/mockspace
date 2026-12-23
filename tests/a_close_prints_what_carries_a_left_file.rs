//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a close prints beside a flat file it leaves runs as it is printed.
//!
//! The real binary closes a round in a scratch repository, and each command it prints is handed to a
//! shell exactly as it stands in the output, with `cargo mock` shimmed to this build.

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
mod common;

use std::fs;
use std::path::PathBuf;

use common::Repo;

const ROUND: &str = "202610230520";
const COMMAND: &str = "cargo mock close --take ";

fn rounds(r: &Repo) -> PathBuf {
    r.root.join("mock/design_rounds")
}

/// A repository whose round is locked whole, with `extra` flat beside it.
fn locked(extra: &[&str]) -> Repo {
    let r = Repo::new();
    fs::create_dir_all(rounds(&r)).unwrap();
    let locks = [
        format!("{ROUND}_changelist.doc.lock.md"),
        format!("{ROUND}_changelist.src.lock.md"),
    ];
    for name in locks
        .iter()
        .map(String::as_str)
        .chain(extra.iter().copied())
    {
        fs::write(
            rounds(&r).join(name),
            "# a changelist: x\n\nIt says something.\n",
        )
        .unwrap();
    }
    r
}

/// Run `line` in a shell at the root and hand back what it said, having succeeded.
fn shell(r: &Repo, line: &str) -> String {
    let out = r
        .cmd("sh")
        .current_dir(&r.root)
        .args(["-c", line])
        .output()
        .unwrap();
    assert!(out.status.success(), "`{line}`: {}", Repo::failure(&out));
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn commands(said: &str) -> Vec<String> {
    said.lines()
        .filter_map(|l| l.find(COMMAND).map(|at| l[at ..].to_string()))
        .collect()
}

#[test]
fn every_command_a_close_prints_files_its_topic_when_run_as_printed() {
    let left = ["202610230518_topic.it's one with a space.md", "202610230519_topic.plain.md"];
    let r = locked(&left);
    let said = shell(&r, "cargo mock close");
    let printed = commands(&said);
    assert_eq!(
        printed.len(),
        left.len(),
        "one command for each topic left:\n{said}"
    );
    for command in &printed {
        shell(&r, command);
    }
    for name in left {
        assert!(!rounds(&r).join(name).exists(), "{name} is still flat");
        assert!(
            rounds(&r).join(ROUND).join(name).is_file(),
            "{name} is not in the round"
        );
    }
}

#[test]
fn an_archive_beside_another_closed_round_prints_no_command_that_files_there() {
    let left = "202610230519_topic.plain.md";
    let r = locked(&[left]);
    let closed = rounds(&r).join("202610010000");
    fs::create_dir_all(&closed).unwrap();
    fs::write(
        closed.join(".meta"),
        "round: 202610010000\nclose_at: 202610250000\n",
    )
    .unwrap();
    let said = shell(&r, "cargo mock archive");
    assert!(
        said.contains(left) && said.contains("202610010000"),
        "{said}"
    );
    assert!(commands(&said).is_empty(), "{said}");
}

#[test]
fn a_close_that_leaves_only_a_file_archive_cannot_take_does_not_offer_archive() {
    let r = locked(&["notes.md"]);
    let said = shell(&r, "cargo mock close");
    assert!(said.contains("notes.md"), "{said}");
    assert!(!said.contains("cargo mock archive"), "{said}");
    // the premise: it does refuse
    let out = r
        .cmd("sh")
        .current_dir(&r.root)
        .args(["-c", "cargo mock archive"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", Repo::failure(&out));
}
