//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which values a variable of a command may have where a path is read from it, and where the shell
//! says it stands.
//!
//! The clone the call is made in may be written, and the tree a path leads to may not, so a value
//! that is dropped lets the write by.

use super::command_tree_tests::{IMPL, TOPIC, clone_and_tree, wrong};
use super::write_guard_phase_tests::{passed, refused};

const L: &str = "mock/crates/x/src/lib.rs";

#[test]
fn a_variable_that_grows_has_more_values_than_the_reader_saw() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let t = tree.display();
    let up = "/..".repeat(9);
    let all = vec![
        // each turn of the loop puts one more to its end
        format!("d=.; for i in 1 2; do d+=/..; done; d+=/IT/tree; rm $d/{L}"),
        format!(
            "d=$PWD/mock/crates; while [ ! -d $d/../tree ]; do d+=/..; done; d+=/../tree; rm $d/{L}"
        ),
        format!("d=/tmp/q; while [ ! -d $d/home ]; do d+=/..; done; d+={t}; rm $d/{L}"),
        format!("d=/a{up}; for i in 1 2; do d+=/..; done; rm $d/{L}"),
        format!("d=/a; until [ -d $d/home ]; do d=$d/..; done; rm \"$d/{L}\""),
        format!("d=/a; until [ -d $d/home ]; do d=\"${{d}}/..\"; done; rm \"$d/{L}\""),
        // and what a call of a function or another name of it sets is not followed
        format!("f() {{ W={t}; }}; W=/tmp; [ a ] && W=/var; f; W+=/.; rm $W/{L}"),
        format!("W=/tmp; [ a ] && W=/var; declare -n R=W; R={t}; W+=/.; rm $W/{L}"),
        // several values put to the end of several, where what they were is what they are put to
        format!(
            "W={}; E=/tree/mock; [ a ] && E=/x; W+=$E; rm $W/crates/x/src/lib.rs",
            tree.parent().unwrap().display()
        ),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "a value it may have was dropped: {bad:#?}");
    // the controls: one that is set anew in each turn, or grows into another place for certain
    let all = vec![
        format!("for i in a b; do d=/tmp/x; rm $d/{L}; done"),
        format!("d=/tmp; d+=/x; rm $d/{L}"),
        format!("e=/tmp; d=/tmp; for i in 1 2; do e=$d/x; done; rm $e/{L}"),
        // `PWD` only begins as the name does
        format!("P=/tmp; for i in 1 2; do P=$PWD; done; rm $P/{L}"),
    ];
    let bad = wrong(&repo, all, passed);
    assert!(bad.is_empty(), "a value it cannot have was read: {bad:#?}");
}

/// Commands that say `PWD` is another place on a way that is over, or may not have been gone, and
/// then write where the shell stands.
fn said_elsewhere() -> Vec<String> {
    [
        "(PWD=/tmp; make)",
        "x=$(PWD=/tmp; echo a)",
        "[ -n \"$1\" ] && PWD=$1",
        "[ -n \"$1\" ] && PWD=/tmp",
        "if a; then PWD=/tmp; fi",
        "f() { local PWD=/tmp; ls; }",
        "for i in a b; do PWD=/tmp; done",
        "PWD=/tmp | cat",
        "echo a | PWD=/tmp",
        "PWD=/tmp &",
        "true && PWD=/tmp &",
        "PWD=/tmp | cat || exit 1",
        "if a; then PWD=/tmp; else PWD=/tmp; fi | cat",
        "true | if a; then PWD=/tmp; else PWD=/tmp; fi",
        "a && if b; then PWD=/tmp; else PWD=/tmp; fi",
        "if a; then PWD=/tmp; else PWD=/tmp; fi &",
        "for PWD in /tmp; do :; done | cat",
        "f() if a; then PWD=/tmp; else PWD=/tmp; fi",
        "f() for PWD in /tmp; do :; done",
        // only the shell can tell what it is, and most often it is where it stands
        "PWD=$(realpath .)",
        "PWD=`pwd -P`",
        "PWD=$W; cd \"$PWD\"",
        "read -r PWD < x",
        "unset PWD",
        // a move sets it
        "PWD=/tmp; cd .",
        "PWD=/tmp; pushd .",
    ]
    .iter()
    .map(|c| c.to_string())
    .collect()
}

#[test]
fn where_the_shell_stands_is_read_after_a_name_for_it_that_is_over() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    // From a clone whose own trees agree, a place only the shell knows is let by, so the other
    // repository answers only where it is named.
    let (alike, _) = clone_and_tree(IMPL, IMPL);
    let (other, _) = clone_and_tree(TOPIC, TOPIC);
    for (from, place) in [(&repo, tree.display()), (&alike, other.display())] {
        let mut all = vec![
            format!("PWD=/tmp; cd {place}; rm $PWD/{L}"),
            format!("PWD=/tmp; pushd {place}; rm $PWD/{L}"),
            format!("PWD={place}; false && cd \"$X\"; rm $PWD/{L}"),
            format!("PWD={place}; cd /tmp/nothere; rm $PWD/{L}"),
            format!("cd {place}; popd; rm {L}"),
            format!("PWD={place}; cd /tmp; cd -; rm {L}"),
            format!("cd {place}; W=/tmp; [ a ] && W=/var; pushd $W; popd; popd; rm {L}"),
        ];
        for said in said_elsewhere() {
            let apart = if said.ends_with('&') { "" } else { ";" };
            all.push(format!("cd {place}; {said}{apart} rm $PWD/{L}"));
            all.push(format!(
                "cd {place}; {said}{apart} sed -i s/a/b/ \"${{PWD}}/{L}\""
            ));
        }
        let bad = wrong(from, all, refused);
        assert!(bad.is_empty(), "let by in {place}: {bad:#?}");
    }
    // the controls: where it is said for certain, it is what was said
    let t = tree.display();
    let all = vec![
        format!("cd {t}; PWD=/tmp; rm $PWD/{L}"),
        format!("cd {t}; if a; then PWD=/tmp; rm $PWD/{L}; fi"),
        format!("cd {t}; (PWD=/tmp; rm $PWD/{L})"),
        format!("PWD={t}; cd {}; rm $PWD/{L}", repo.display()),
        // a text that is run is not supposed to say it is another place
        format!("cd {}; eval \"$(ssh-agent)\"; rm $PWD/{L}", repo.display()),
        format!("eval \"$X\"; rm $PWD/{L}"),
        format!("source ./env.sh; rm $PWD/{L}"),
        format!(". ./env.sh && rm $PWD/{L}"),
    ];
    let bad = wrong(&repo, all, passed);
    assert!(bad.is_empty(), "a place it is not was read: {bad:#?}");
}

#[test]
fn a_variable_set_in_a_shell_of_its_own_keeps_what_it_was() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let t = tree.display();
    let all = vec![
        format!("W={t}; W=/tmp | cat; rm $W/{L}"),
        format!("W={t}; W=/tmp & rm $W/{L}"),
        format!("W={t}; W=/tmp && W=/var & rm $W/{L}"),
        format!("W={t}; W=/tmp | cat || exit 1; rm $W/{L}"),
        format!("W={t}; W=/tmp | cat && rm $W/{L}"),
        format!("W={t}; echo a | W=/tmp && rm $W/{L}"),
        format!("W={t}; if a; then W=/tmp; else W=/var; fi | cat; rm $W/{L}"),
        format!("W={t}; if a; then W=/tmp; else W=/var; fi & rm $W/{L}"),
        format!("W={t}; for W in /tmp; do :; done | cat; rm $W/{L}"),
        format!("W={t}; true && W=/tmp & rm $W/{L}"),
        format!("W={t}; {{ W=/tmp; ls; }} & rm $W/{L}"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "taken for the shell's own: {bad:#?}");
    // the control: in the background it is set for what runs there alone
    let r = repo.display();
    let all = vec![
        format!("W={r}; W={t} & rm $W/{L}"),
        format!("W={r}; W={t} && ls & rm $W/{L}"),
        // and what the list set before the pipeline is set after it
        format!("W={t}; W={r} && ls | cat && rm $W/{L}"),
    ];
    let bad = wrong(&repo, all, passed);
    assert!(bad.is_empty(), "a value it cannot have was read: {bad:#?}");
}
