//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a command stands after a `cd` that may not have moved it.
//!
//! The clone and the worktree are in different phases, so a path placed in one alone answers
//! differently from one placed in both, and each list is run both ways round.

use super::command_tree_tests::{DOC, IMPL, TOPIC, clone_and_tree, guard_says, wrong};
use super::write_guard_phase_tests::{passed, refused};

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
    assert!(
        bad.is_empty(),
        "judged by the directory that is not there: {bad:#?}"
    );
    // the command may make it first, so the tree it names is judged as well
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let made = format!("mkdir -p {0}/new; cd {0}/new; rm ../{L}", tree.display());
    let bad = wrong(&repo, vec![made], |o| {
        refused(o) && o.contains("Phase: TOPIC")
    });
    assert!(
        bad.is_empty(),
        "the directory it makes went unread: {bad:#?}"
    );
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
    let bad = wrong(&repo, moved(&tree.display().to_string()), passed);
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
    let bad = wrong(&repo, stayed(&tree.display().to_string()), passed);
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
    let bad = wrong(
        &repo,
        moved_and_came_back(&tree.display().to_string()),
        |o| refused(o) && o.contains("Phase: TOPIC"),
    );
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
    // a text put to its end is put to each
    let longer = vec![
        format!("W={r}; [ -d x ] && W={t}; W+=/mock; rm $W/crates/x/src/lib.rs"),
        format!("cd {t}; W=; W+=mock; rm $W/crates/x/src/lib.rs"),
        format!("W={t}; [ -d x ] && W={r}; W+=/mock; rm $W/crates/x/src/lib.rs"),
        format!(
            "W={r}; [ -d x ] && W={t}; E=/no; [ -d x ] && E=/mock; W+=$E; rm $W/crates/x/src/lib.rs"
        ),
    ];
    let bad = wrong(&repo, longer, |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "put to one alone: {bad:#?}");
    // one only the shell has is asked for
    let asked = vec![
        format!("W={r}; read -r W < x; rm $W/{L}"),
        format!("W={r}; a | while read -r W; do rm \"$W/{L}\"; done"),
    ];
    let bad = wrong(&repo, asked, |o| refused(o) && o.contains("absolute path"));
    assert!(
        bad.is_empty(),
        "the value before the read was kept: {bad:#?}"
    );
    // the controls: a value that ends with its subshell, or is set again for certain
    let certain = vec![
        format!("W={r}; (W={t}); cd $W; rm {L}"),
        format!("if a; then W={t}; fi; W={r}; cd $W; rm {L}"),
        format!("if a; then W={r}; cd $W; rm {L}; fi"),
        format!("W={t}; W={r} || exit 1; cd $W; rm {L}"),
    ];
    let bad = wrong(&repo, certain, passed);
    assert!(bad.is_empty(), "a value it cannot have was read: {bad:#?}");
}

#[test]
fn a_case_after_a_substitution_and_a_block_with_a_redirect_keep_what_they_may_have_moved() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let t = tree.display();
    let all = vec![
        format!("case $x in a) d=$(date); cd {t};; esac; rm {L}"),
        format!("W=/tmp; case $x in a) d=$(date); W={t};; esac; rm $W/{L}"),
        format!("case a in (a) cd {t};; esac; rm {L}"),
        format!("if a; then W=/tmp; else W={t}; fi; {{ echo x; rm /tmp/y; }} > $W/{L}"),
        format!("if a; then W=/tmp; else W={t}; fi; for i in $W/{L}; do rm $i; done"),
        // each value of one with each of the other
        format!(
            "if a; then W=/tmp; else W={t}; fi; F=agent/a.md; if b; then F=crates/x/src/lib.rs; fi; rm $W/mock/$F"
        ),
        format!("if a; then W={t}; else W=/tmp; fi; echo $W/{L} | xargs rm"),
        // more values than are read one by one
        format!(
            "case $x in {} z) D={t};; esac; E=1; [ a ] && E=2; [ b ] && E=3; [ c ] && E=4; rm $E $D/{L}",
            (0 .. 12)
                .map(|n| format!("{n}) D=/{n};;"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        // bash goes past both where they stand
        format!("return; cd {t}; rm {L}"),
        format!("[ a ] && break; cd {t}; rm {L}"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(
        bad.is_empty(),
        "a place it may have moved to was dropped: {bad:#?}"
    );
}

#[test]
fn a_copy_is_placed_from_every_directory_it_may_run_in() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let t = tree.display();
    let all = vec![
        format!("if a; then cd /tmp; else cd {t}/mock; fi; cp /tmp/a crates/x/src/lib.rs"),
        format!("if a; then cd /tmp; else cd {t}/mock; fi; mv /tmp/a crates/x/src/lib.rs"),
        format!("if a; then cd /tmp; else cd {t}/mock; fi; install /tmp/a.rs crates/x/src/"),
        format!(
            "if a; then cd /tmp; else cd {t}/mock; fi; for f in crates/x/src/*.rs; do rm $f; done"
        ),
    ];
    let bad = wrong(&repo, all, |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "placed from the first alone: {bad:#?}");
}

#[test]
fn variables_that_one_case_sets_are_read_together_however_many_ways_they_cross() {
    // seven arms of three variables cross in 512 ways, past what is tried one by one, and the arm
    // that writes the source file is the last
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    for (n, names) in [
        (3, ["SRC", "DIR", "FILE"]),
        (3, ["s", "d", "n"]),
        (6, ["SRC", "DIR", "FILE"]),
        (6, ["a", "b", "c"]),
    ] {
        let [s, d, f] = names;
        let arms: String = (0 .. n)
            .map(|i| format!("{i}) {s}=/tmp/{i}; {d}=/tmp/out{i}; {f}={i}.md;; "))
            .collect();
        let command = format!(
            "case $k in {arms}z) {s}=/tmp/c; {d}=mock/crates/x/src; {f}=lib.rs;; esac; cp \"${s}\" \"${d}/${f}\""
        );
        assert!(
            refused(&super::command_tree_tests::guard_says(&repo, &command)),
            "{command}"
        );
    }
}

#[test]
fn a_place_only_the_shell_knows_is_not_dropped_from_where_it_says_it_stands() {
    // Each was refused before `$PWD` was read as several places. The clone and its worktree differ, so
    // a path in a tree only the shell can tell is refused, and one judged in the clone alone passes.
    let (repo, _) = clone_and_tree(DOC, TOPIC);
    let mut bad = Vec::new();
    for moved in [
        "true && cd \"$X\"",
        "if a; then cd \"$X\"; fi",
        "cd nothere",
        "cd one || cd two",
        "cd \"$X\" || true",
    ] {
        for asks in ["$PWD", "$(pwd)", "${PWD}"] {
            for then in [
                format!("tee \"{asks}/mock/crates/x/DESIGN.md.tmpl\""),
                format!("W={asks}; tee $W/mock/crates/x/DESIGN.md.tmpl"),
                format!("W=\"{asks}\"; cat a > \"$W/mock/crates/x/DESIGN.md.tmpl\""),
                format!("cd \"{asks}/mock/crates/x\" && tee DESIGN.md.tmpl"),
            ] {
                if !told_apart(&repo, &format!("{moved}; {then}")) {
                    bad.push(format!("{moved}; {then}"));
                }
            }
        }
    }
    let inside = "cd mock/crates; true && cd \"$X\"; rm \"$PWD/../x/src/lib.rs\"";
    if !refused(&guard_says(&repo, inside)) {
        bad.push(inside.to_string());
    }
    assert!(bad.is_empty(), "let by: {bad:#?}");
    // the control: one place, which the reader can name, is the clone's
    let one = "cd mock && tee \"$PWD/crates/x/DESIGN.md.tmpl\"";
    assert!(passed(&guard_says(&repo, one)));
}

/// Whether a write that one tree of the repository takes and another does not is refused for that.
fn told_apart(repo: &std::path::Path, command: &str) -> bool {
    let out = guard_says(repo, command);
    refused(&out) && out.contains("only the shell can tell")
}

#[test]
fn a_variable_that_took_its_value_from_such_a_place_has_each_place_it_may_be() {
    let (repo, _) = clone_and_tree(DOC, TOPIC);
    let mut bad = Vec::new();
    for asks in ["$PWD", "$(pwd)"] {
        for then in [
            // the variable of a loop over the place has each of them
            format!("for d in \"{asks}\"; do tee \"$d/mock/crates/x/DESIGN.md.tmpl\"; done"),
            format!("for f in {asks}/mock/crates/x/DESIGN.md.tmpl; do cat a > $f; done"),
            format!("W={asks}; for d in $W; do tee $d/mock/crates/x/DESIGN.md.tmpl; done"),
            format!("for d in {asks}; do cd $d; tee mock/crates/x/DESIGN.md.tmpl; done"),
            format!(
                "for d in {asks}; do for e in $d; do rm $e/mock/crates/x/DESIGN.md.tmpl; done; done"
            ),
            format!("for d in \"{asks}/mock\"; do cd \"$d\"; rm crates/x/DESIGN.md.tmpl; done"),
            // a command that sets the variable it reads reads each value it had
            format!("W={asks}; W=$W; rm $W/mock/crates/x/DESIGN.md.tmpl"),
            format!("W={asks}; W=$W/mock; rm $W/crates/x/DESIGN.md.tmpl"),
            format!("W={asks}; W+=/mock; rm $W/crates/x/DESIGN.md.tmpl"),
            format!("for d in {asks}; do d=$d/mock; rm $d/crates/x/DESIGN.md.tmpl; done"),
            format!("for d in {asks}; do d+=/mock; rm $d/crates/x/DESIGN.md.tmpl; done"),
            format!("V=; V+={asks}; V+=/mock; rm $V/crates/x/DESIGN.md.tmpl"),
            // and one that adds to what it has just set adds to each time's own
            format!("V={asks} V+=/mock; rm $V/crates/x/DESIGN.md.tmpl"),
            format!("W={asks}; V=$W V+=/mock; rm $V/crates/x/DESIGN.md.tmpl"),
            format!("W={asks}; W=$W/mock/ W+=crates/x/DESIGN.md.tmpl; rm $W"),
            format!("PWD={asks}/mock; rm $PWD/crates/x/DESIGN.md.tmpl"),
            format!(
                "for d in {asks}; do for d in $d/mock; do rm $d/crates/x/DESIGN.md.tmpl; done; done"
            ),
        ] {
            let command = format!("true && cd \"$X\"; {then}");
            if !told_apart(&repo, &command) {
                bad.push(command);
            }
        }
    }
    assert!(bad.is_empty(), "let by: {bad:#?}");
}

#[test]
fn a_place_is_pushed_once_however_many_values_the_word_has() {
    // After as many `popd` as `pushd` the shell is back in the crate it started from, and writes the
    // template there. Pushed once for each value, the last `popd` landed where the one before had.
    let (repo, _) = clone_and_tree(IMPL, TOPIC);
    let start = "cd mock/crates/x; pushd ../../..; true && cd \"$X\"";
    let mut all = Vec::new();
    for asks in ["\"$PWD\"", "$PWD", "$(pwd)"] {
        for then in ["tee DESIGN.md.tmpl", "pwd; cp /tmp/a DESIGN.md.tmpl"] {
            all.push(format!("{start}; pushd {asks}; popd; popd; {then}"));
            all.push(format!(
                "{start}; pushd {asks}; pushd {asks}; popd; popd; popd; {then}"
            ));
        }
    }
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let by: {bad:#?}");
    // the control: nothing of the mock is written where the stack leads
    let one = format!("{start}; pushd \"$PWD\"; popd; popd; tee notes.txt");
    assert!(passed(&guard_says(&repo, &one)));
}

#[test]
fn the_directory_of_the_rounds_is_refused_by_the_name_it_has_from_inside() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let mut bad = Vec::new();
    for place in ["cd mock/design_rounds", "cd mock; cd design_rounds"] {
        for then in [
            "find . -delete",
            "git checkout main~0 .",
            "git rm .",
            "git rm -r ./",
            "mv . /tmp/zz/q",
            "rm -rf .",
            "tee .",
            "touch .",
            "truncate -s0 .",
            "sed -i s/a/b/ .",
            "for f in .; do rm $f; done",
        ] {
            let command = format!("{place}; {then}");
            if !refused(&guard_says(&repo, &command)) {
                bad.push(command);
            }
        }
    }
    assert!(bad.is_empty(), "let by: {bad:#?}");
}
