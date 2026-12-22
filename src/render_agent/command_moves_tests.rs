//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a command stands after a `cd` that may not have moved it.
//!
//! The clone and the worktree are in different phases, so a path placed in one alone answers
//! differently from one placed in both, and each list is run both ways round.

use super::command_tree_tests::{IMPL, TOPIC, clone_and_tree, wrong};
use super::write_guard_phase_tests::refused;

const L: &str = "mock/crates/x/src/lib.rs";

/// Commands whose write lands in the clone or in the worktree `t`, and only the shell can tell which.
fn either(t: &str) -> Vec<String> {
    vec![
        format!("if [ -d /nope ]; then cd {t}; fi; rm {L}"),
        format!("if a; then cd {t}; elif b; then ls; fi\nrm {L}"),
        format!("if a; then ls; else cd {t}; fi; rm {L}"),
        format!("[ -d /nope ] && cd {t}; rm {L}"),
        format!("a || cd {t}; rm {L}"),
        format!("a && {{ cd {t}; }}; rm {L}"),
        format!("while read d; do cd {t}; done < list; rm {L}"),
        format!("for d in a b; do cd {t}; done; rm {L}"),
        format!("case $1 in a) cd {t} ;; esac; rm {L}"),
        format!("f() {{ cd {t}; }}; rm {L}"),
        format!("function f {{\n cd {t}\n}}\nrm {L}"),
        format!("cd {t} || rm {L}"),
        // the way back is the one that may not be taken
        format!("cd {t}; if a; then cd -; fi; rm {L}"),
    ]
}

#[test]
fn a_write_after_a_move_that_may_not_have_been_made_is_judged_in_both_places() {
    // the source file may be written in IMPL and not in TOPIC, so one tree of the two refuses it
    for (clone, tree) in [(TOPIC, IMPL), (IMPL, TOPIC)] {
        let (repo, t) = clone_and_tree(clone, tree);
        let bad = wrong(&repo, either(&t.display().to_string()), |o| {
            refused(o) && o.contains("Phase: TOPIC")
        });
        assert!(bad.is_empty(), "passed by one tree alone: {bad:#?}");
    }
}

#[test]
fn a_write_after_a_move_into_a_directory_that_is_not_there_is_judged_where_the_shell_stands_too() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let t = tree.display();
    let all = vec![
        format!("cd {t}/nope; rm ../{L} {L}"),
        format!("cd {t}/nope; rm {L}"),
        format!("cd {t}/nope && ls; rm {L}"),
        format!("pushd {t}/nope; rm {L}"),
        format!("cd {t}/nope || echo no; rm {L}"),
    ];
    let bad = wrong(&repo, all, |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "judged by the directory that is not there: {bad:#?}");
    // the command may make it first, so the tree it names is judged as well
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let made = format!("mkdir -p {0}/new; cd {0}/new; rm ../{L}", tree.display());
    let bad = wrong(&repo, vec![made], |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "the directory it makes went unread: {bad:#?}");
}

/// Commands whose write lands in the worktree `t` or is not made at all.
fn moved(t: &str) -> Vec<String> {
    vec![
        format!("if a; then cd {t}; rm {L}; fi"),
        format!("if cd {t}; then rm {L}; fi"),
        format!("if ! cd {t}; then exit 1; fi; rm {L}"),
        format!("if a; then exit 1; else cd {t}; fi; rm {L}"),
        format!("a && cd {t} && rm {L}"),
        format!("a &&\n  cd {t} &&\n  rm {L}"),
        format!("a && cd {t} || exit 1\nrm {L}"),
        format!("cd {t} || {{ echo no; exit 1; }}; rm {L}"),
        format!("cd {t} || true; rm {L}"),
        format!("{{ cd {t}; }}; rm {L}"),
        format!("a | {{ cd {t}; rm {L}; }}"),
        format!("for d in a b; do cd {t}; rm {L}; done"),
        format!("for d in a b; do cd {t} || continue; rm {L}; done"),
        format!("case $1 in a) cd {t}; rm {L} ;; esac"),
        format!("f() {{ cd {t}; rm {L}; }}; f"),
        format!("cd {t}/nope && rm ../{L}"),
        format!("cd {t}/nope || exit 1; rm ../{L}"),
        format!("set -e; cd {t}/nope; rm ../{L}"),
        format!("set -euo pipefail\ncd {t}/nope\nrm ../{L}"),
    ]
}

#[test]
fn a_write_that_is_made_only_where_the_move_was_is_judged_there_alone() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let bad = wrong(&repo, moved(&tree.display().to_string()), |o| !refused(o));
    assert!(bad.is_empty(), "refused by the clone: {bad:#?}");
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let bad = wrong(&repo, moved(&tree.display().to_string()), |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(bad.is_empty(), "passed by the clone: {bad:#?}");
}

/// Commands whose move is over, or was never this shell's, before the write into the clone.
fn stayed(t: &str) -> Vec<String> {
    vec![
        format!("if a; then cd {t}; else rm {L}; fi"),
        format!("if a; then cd {t}; exit; fi; rm {L}"),
        format!("f() {{ cd {t}; exit 1; }}; rm {L}"),
        format!("case $1 in a) cd {t} ;; b) rm {L} ;; esac"),
        format!("{{ cd {t}; }} | cat; rm {L}"),
        format!("a | while read d; do cd {t}; done; rm {L}"),
        format!("if a; then cd {t}; fi | cat; rm {L}"),
        format!("a && cd {t} & rm {L}"),
        format!("{{ cd {t}; ls; }} > {L}"),
    ]
}

#[test]
fn a_write_the_move_cannot_reach_is_judged_where_the_shell_stands_alone() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let bad = wrong(&repo, stayed(&tree.display().to_string()), |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(bad.is_empty(), "passed by the worktree: {bad:#?}");
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let bad = wrong(&repo, stayed(&tree.display().to_string()), |o| !refused(o));
    assert!(bad.is_empty(), "refused by the worktree: {bad:#?}");
}

/// Commands that call a function which moves to `t` and returns there, or leave their list or their
/// branch by a way that is not theirs to leave by.
fn moved_and_came_back(t: &str) -> Vec<String> {
    vec![
        format!("go() {{ cd {t}; return; }}; go; rm {L}"),
        format!("go() {{ cd {t}; return 0; }}; go && rm {L}"),
        format!("go() {{ [ -d {t} ] || return 1; cd {t}; return 0; }}; go && rm {L}"),
        format!("go() {{ if cd {t}; then return 0; fi; exit 1; }}; go; rm {L}"),
        format!("go() {{ cd {t} && return 0; echo no; exit 1; }}; go; rm {L}"),
        format!("for d in a b; do cd {t}; break; done; rm {L}"),
        // the `exit` is the other side's, a pipeline's own, or an uncalled function's
        format!("[ -d {t} ] || exit 1 && cd {t}; rm {L}"),
        format!("if a; then cd {t}; echo a | exit 0; fi; rm {L}"),
        format!("if a; then die() {{ echo no; exit 1; }}; cd {t}; fi; rm {L}"),
    ]
}

#[test]
fn a_move_outlives_what_only_looks_like_leaving_the_shell() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let bad = wrong(&repo, moved_and_came_back(&tree.display().to_string()), |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(bad.is_empty(), "the move was dropped: {bad:#?}");
}

#[test]
fn a_variable_set_on_one_way_only_is_read_with_each_value_it_may_have() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let (r, t) = (repo.display(), tree.display());
    let either = vec![
        format!("W={t}; if a; then W={r}; fi; cd $W; rm {L}"),
        format!("W={t}; [ -d x ] && W={r}; rm $W/{L}"),
        format!("W={t}; case $1 in a) W={r} ;; esac; git -C \"$W\" rm {L}"),
        format!("if a; then W={t}; else W={r}; fi; rm \"$W/{L}\""),
        format!("W={r}; go() {{ W={t}; return; }}; go; cd $W && rm {L}"),
        format!("W={r}; W+=/nope; W={t}; rm $W/{L}"),
        format!("W={r}; [ -d x ] && W={t}; D=$W/mock; rm $D/crates/x/src/lib.rs"),
    ];
    let bad = wrong(&repo, either, |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "one value alone was read: {bad:#?}");
    // one only the shell has is asked for
    let asked = vec![
        format!("W={r}; read -r W < x; rm $W/{L}"),
        format!("W={r}; a | while read -r W; do rm \"$W/{L}\"; done"),
    ];
    let bad = wrong(&repo, asked, |o| refused(o) && o.contains("absolute path"));
    assert!(bad.is_empty(), "the value before the read was kept: {bad:#?}");
    // the controls: a value that ends with its subshell, or is set again for certain
    let certain = vec![
        format!("W={r}; (W={t}); cd $W; rm {L}"),
        format!("if a; then W={t}; fi; W={r}; cd $W; rm {L}"),
        format!("if a; then W={r}; cd $W; rm {L}; fi"),
        format!("W={t}; W={r} || exit 1; cd $W; rm {L}"),
    ];
    let bad = wrong(&repo, certain, |o| !refused(o));
    assert!(bad.is_empty(), "a value it cannot have was read: {bad:#?}");
}
