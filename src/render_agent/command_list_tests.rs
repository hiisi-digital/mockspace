//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a relative `cd` leads by way of `CDPATH`, to the write guard.
//!
//! Every command is asked of the guard and of the guard with the list unread, which is what it was.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use super::command_hooks_tests::{programs, run_with};
use super::command_tree_tests::TOPIC;
use super::write_guard_phase_tests::{bash_payload, guard_for, refused, repo_with_rounds};

/// A clone in TOPIC, where nothing under the crates may be written, with a crate that has its source
/// directory and a directory of the crate's name at the root.
fn clone() -> PathBuf {
    let repo = repo_with_rounds("r", TOPIC);
    std::fs::create_dir_all(repo.join("mock/crates/x/src")).unwrap();
    std::fs::create_dir_all(repo.join("x/src")).unwrap();
    repo
}

/// `hook` with a relative `cd` read against the directory the shell stands in alone.
fn list_unread(hook: &str) -> String {
    let off = hook.replace(
        "move(by_list(dir, words[j], list_at(k)))",
        "move(join_dir(dir, words[j]))",
    );
    assert_ne!(off, hook);
    off
}

/// Commands that write under the crates from a directory `CDPATH` leads to.
fn moved_by_the_list() -> Vec<String> {
    [
        "CDPATH=mock/crates cd x",
        "CDPATH=mock/crates; cd x",
        "CDPATH=mock/crates\ncd x",
        "export CDPATH=mock/crates; cd x",
        "CDPATH=\"$PWD/mock/crates\"; cd x",
        "CDPATH=/nowhere:mock/crates:; cd x",
        "CDPATH=/nowhere; CDPATH+=:mock/crates cd $PWD/mock/crates && cd x",
        "D=mock/crates; CDPATH=$D cd x",
        "CDPATH=mock/crates; pushd x",
        "if a; then CDPATH=mock/crates; fi; cd x",
        "CDPATH=mock/crates; (CDPATH=); cd x",
        "(CDPATH=mock/crates; cd x && cat > src/lib.rs)",
        "CDPATH=mock; cd crates/x",
        "CDPATH=mock/crates; cd x/../x",
    ]
    .iter()
    .map(|m| if m.ends_with(')') { m.to_string() } else { format!("{m}\ncat > src/lib.rs") })
    .collect()
}

#[test]
fn a_write_from_a_directory_the_list_leads_to_is_judged_there() {
    let repo = clone();
    let hook = guard_for(&repo);
    let off = list_unread(&hook);
    let none = programs(&[]);
    for command in moved_by_the_list() {
        let out = run_with(&repo, &none, &hook, &bash_payload(&command));
        assert!(refused(&out), "{command}: {out}");
    }
    let before: Vec<String> = moved_by_the_list()
        .into_iter()
        .filter(|c| !refused(&run_with(&repo, &none, &off, &bash_payload(c))))
        .collect();
    assert_eq!(
        before.len(),
        moved_by_the_list().len() - 1,
        "with the change off all but the one that stands in the crates is let by: {before:#?}"
    );
}

#[test]
fn a_move_the_list_does_not_reach_is_read_as_before() {
    // With the change off each is answered the same.
    let repo = clone();
    let hook = guard_for(&repo);
    let none = programs(&[]);
    for (command, is_refused) in [
        // an empty list, as a script sets one before a move of its own
        ("CDPATH= cd x && cat > src/lib.rs", false),
        ("CDPATH=; cd x; cat > src/lib.rs", false),
        (
            "CDPATH=mock/crates; unset CDPATH; cd x; cat > src/lib.rs",
            false,
        ),
        (
            "D=$(unset CDPATH; cd x && pwd); cd x; cat > src/lib.rs",
            false,
        ),
        ("CDPATH=mock/crates; CDPATH= cd x; cat > src/lib.rs", false),
        // a target the shell does not look for in it
        ("CDPATH=mock/crates; cd ./x; cat > src/lib.rs", false),
        ("CDPATH=mock/crates; cd \"$PWD/x\"; cat > src/lib.rs", false),
        ("CDPATH=mock/crates; cd .; cat > src/lib.rs", false),
        // a list set in a shell that has ended, or after the move
        ("(CDPATH=mock/crates); cd x; cat > src/lib.rs", false),
        ("cd x; CDPATH=mock/crates; cat > src/lib.rs", false),
        // what a sourced file sets is not supposed
        (". ./env.sh; cd x; cat > src/lib.rs", false),
        // and a write under the crates is refused as it was
        ("CDPATH= cd mock/crates/x; cat > src/lib.rs", true),
        ("CDPATH=/tmp; cd mock/crates/x; cat > src/lib.rs", true),
    ] {
        for (which, text) in [("now", hook.clone()), ("before", list_unread(&hook))] {
            let out = run_with(&repo, &none, &text, &bash_payload(command));
            assert_eq!(refused(&out), is_refused, "{which}: {command}: {out}");
        }
    }
}

#[test]
fn a_list_of_the_environment_is_read_as_one_the_call_sets() {
    let repo = clone();
    let file = mockspace_manifest::scratch::held().join("hook.sh");
    std::fs::write(&file, guard_for(&repo)).unwrap();
    let says = |list: Option<&str>| {
        let mut c = Command::new("bash");
        c.arg(&file).current_dir(&repo).env_remove("CDPATH");
        if let Some(list) = list {
            c.env("CDPATH", list);
        }
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let payload = bash_payload("cd x; cat > src/lib.rs");
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), payload.as_bytes()).unwrap();
        String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).to_string()
    };
    assert!(refused(&says(Some("mock/crates"))));
    assert!(!refused(&says(None)), "the control, with none");
}

/// Commands that write or remove a gated path from where the shell stands without the list, each
/// with a list set. They were refused before the list was read.
fn refused_without_the_list() -> Vec<String> {
    let mut all = Vec::new();
    for list in ["/tmp", "..", ".:..", "/nowhere", "$ELSEWHERE", "/tmp:$PWD"] {
        for set in [format!("CDPATH={list} "), format!("export CDPATH={list}; ")] {
            for then in [
                "cd crates; rm -rf ..",
                "cd crates/x; rm -rf ../..",
                "cd crates; rm -rf \"$PWD/..\"",
                "cd crates; W=$PWD; rm -rf $W/..",
                "cd crates/x; cat > $PWD/src/lib.rs",
                "cd crates/x; cat > src/lib.rs",
                "pushd crates/x; touch src/lib.rs",
                "cd crates; cd x; cp /etc/hostname src/lib.rs",
                "cd crates/x && git checkout main~0 src/lib.rs",
                "cd crates/x; for f in lib; do rm src/$f.rs; done",
            ] {
                all.push(format!("cd mock; {set}{then}"));
            }
            all.push(format!(
                "cd mock; {set}cd .; D=$(cd crates/x && pwd); cat > $D/src/lib.rs"
            ));
            all.push(format!(
                "cd mock; {set}cd .; D=\"$(cd crates && pwd)\"; rm -rf \"$D/..\""
            ));
        }
    }
    all
}

#[test]
fn no_list_lets_by_what_is_refused_without_it() {
    let repo = clone();
    let hook = guard_for(&repo);
    let off = list_unread(&hook);
    let none = programs(&[]);
    let mut bad = Vec::new();
    let mut said = 0;
    for command in refused_without_the_list() {
        // the row says nothing where the guard let it by before as well
        let payload = bash_payload(&command);
        if refused(&run_with(&repo, &none, &off, &payload)) {
            said += 1;
            if !refused(&run_with(&repo, &none, &hook, &payload)) {
                bad.push(command);
            }
        }
    }
    let all = refused_without_the_list().len();
    assert!(
        said * 10 >= all * 8,
        "{said} of {all} rows were refused before"
    );
    assert!(bad.is_empty(), "let by with the list read: {bad:#?}");
}

#[test]
fn a_directory_of_the_list_that_is_not_there_is_passed_over() {
    let repo = clone();
    let hook = guard_for(&repo);
    let none = programs(&[]);
    for (command, is_refused) in [
        // the shell stands in the plain one, whose `mock` is none of this repository's
        ("CDPATH=mock/crates/none; cd x; cat > src/lib.rs", false),
        // the command makes it first
        (
            "mkdir -p mock/crates/y/src; CDPATH=mock/crates; cd y; cat > src/lib.rs",
            true,
        ),
        (
            "git worktree add w; CDPATH=w/mock/crates; cd y; cat > src/lib.rs",
            true,
        ),
    ] {
        let out = run_with(&repo, &none, &hook, &bash_payload(command));
        assert_eq!(refused(&out), is_refused, "{command}: {out}");
    }
}

#[test]
fn a_list_that_leads_to_more_places_than_can_be_judged_refuses_soon() {
    // Each move doubles the places of a list that names the directory and the one above it.
    let repo = clone();
    let mut deep = repo.join("deep");
    for _ in 0 .. 12 {
        deep = deep.join("d");
    }
    std::fs::create_dir_all(&deep).unwrap();
    let moves = "cd d; ".repeat(12);
    let command = format!("cd deep; CDPATH=.:..:../..:../../..; {moves}cat > notes.md");
    let began = std::time::Instant::now();
    let out = run_with(
        &repo,
        &programs(&[]),
        &guard_for(&repo),
        &bash_payload(&command),
    );
    // far above what it takes, and far below what the places without a limit take
    assert!(began.elapsed().as_secs() < 30, "{:?}", began.elapsed());
    let plain = format!("cd deep; CDPATH=.; {moves}cat > notes.md");
    let plain = run_with(
        &repo,
        &programs(&[]),
        &guard_for(&repo),
        &bash_payload(&plain),
    );
    assert!(!refused(&plain), "the control: {plain}");
    // whichever way it went, it was answered
    assert!(
        serde_json::from_str::<serde_json::Value>(&out).is_ok(),
        "{out}"
    );
}
