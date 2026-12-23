//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard says of the files a round holds, however a command names them.

use std::path::Path;
use std::process::Command;

use super::command_tree_tests::{DOC, IMPL, TOPIC, clone_and_tree, guard_says, wrong};
use super::write_guard_phase_tests::{
    bash_payload,
    cfg_at,
    git,
    guard_of,
    passed,
    refused,
    run_from,
};

const R: &str = "mock/design_rounds";

#[test]
fn a_topic_whose_name_only_the_shell_can_tell_is_not_filed_over_what_a_round_holds() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let held = TOPIC[0];
    let all = vec![
        // each name the pattern matches lands in the rounds, a committed one among them
        format!("cp /tmp/r/*_topic.*.md {R}/"),
        format!("cp /tmp/r/*_topic.*.md {R}"),
        format!("mv /tmp/r/*_topic.*.md {R}/"),
        format!("install /tmp/r/*_topic.*.md {R}/"),
        format!("cp -t {R}/ /tmp/r/*_topic.*.md"),
        format!("cp --target-directory={R}/ /tmp/r/*_topic.*.md"),
        format!("cp /tmp/r/202609062237_topic.?-thing.md {R}/"),
        // what is in a directory lands there, and not the directory
        format!("cp -rT /tmp/new_topic.d {R}/"),
        format!("cp -r --no-target-directory /tmp/new_topic.d {R}"),
        format!("cp -R /tmp/new_topic.d/ {R}/"),
        // a name of several, or one a variable holds
        format!("for id in A B; do cp /tmp/r/${{id}}_topic.x.md {R}/; done"),
        format!("cp /tmp/r/{{A,B}}_topic.x.md {R}/"),
        format!("cp /tmp/r/$(cat id)_topic.x.md {R}/"),
        format!("cp /tmp/r/`cat id`_topic.x.md {R}/"),
        // the place spelled another way
        format!("D={R}/; rm $D/*_topic.*.md"),
        format!("rm mock//design_rounds//*_topic.*.md"),
        format!("rm mock/./design_rounds/*_topic.*.md"),
        format!("rm mock//design_rounds/{held}"),
        format!("rm mock/crates/../design_rounds/{held}"),
        format!("cd mock/crates && rm ../design_rounds/{held}"),
        format!("cd mock/crates/x && rm ../../design_rounds/{held}"),
        format!("rm mock/design_rounds/././{held}"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
    let new = vec![
        format!("cp /tmp/r/202609070101_topic.q.md {R}/"),
        format!("cp /tmp/r/202609070101_topic.q.md mock//design_rounds//"),
        format!("cd mock/crates && cp /tmp/r/202609070101_topic.q.md ../design_rounds/"),
        // a path that leaves the mock directory again is none under it
        "rm mock/../README.md".to_string(),
        "rm mock/crates/../../README.md".to_string(),
    ];
    let bad = wrong(&repo, new, passed);
    assert!(bad.is_empty(), "refused: {bad:#?}");
}

#[test]
fn a_directory_left_by_the_one_after_it_is_judged_in_its_own_phase() {
    let (repo, _) = clone_and_tree(DOC, DOC);
    let all = vec![
        format!("cd mock/crates && rm ../design_rounds/{}", TOPIC[0]),
        "cd mock/design_rounds && rm ../crates/x/src/lib.rs".to_string(),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
    assert!(passed(&guard_says(
        &repo,
        "cd mock/design_rounds && rm ../crates/x/DESIGN.md.tmpl"
    )));
}

#[test]
fn a_pattern_that_is_only_named_is_read_and_one_committed_file_is_judged() {
    // what the reader cannot follow from the name to the write; the guide says so
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let named = |what: &str| {
        vec![
            format!("ls {R}/{what} | while read -r f; do rm \"$f\"; done"),
            format!("F=$(ls {R}/{what} | tail -1); sed -i s/a/b/ \"$F\""),
            format!("bash -c 'set -e; rm {R}/{what}'"),
        ]
    };
    let bad = wrong(&repo, named("*_topic.*.md"), passed);
    assert!(bad.is_empty(), "refused: {bad:#?}");
    let bad = wrong(&repo, named(TOPIC[0]), refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_case_whose_arms_set_some_variables_alike_is_read_with_what_each_arm_sets() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let held = TOPIC[0];
    for names in [["R", "S", "N"], ["a", "b", "c"], ["N", "R", "S"], ["zz", "y", "x"]] {
        let [r, s, n] = names;
        let writes = format!("{r}=mock; {s}=design_rounds; {n}={held};; ");
        for same in ["/tmp".to_string(), "/tmp/out".to_string()] {
            let arms: Vec<String> = (0 .. 12)
                .map(|i| format!("{i}) {r}={same}; {s}=o{i}; {n}={i}.md;; "))
                .collect();
            for at in [0, 5, arms.len()] {
                let mut arms = arms.clone();
                arms.insert(at, format!("z) {writes}"));
                let command = format!(
                    "case $k in {}esac; cp /tmp/c \"${r}/${s}/${n}\"",
                    arms.concat()
                );
                assert!(refused(&guard_says(&repo, &command)), "{command}");
            }
        }
    }
}

#[test]
fn what_the_last_arm_sets_is_read_though_every_value_of_it_but_one_was_set_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    for [r, s, n] in [["R", "S", "N"], ["x", "y", "z"], ["c", "a", "b"]] {
        let arms: String = (0 .. 9)
            .map(|i| {
                let root = if i == 5 { "mock".to_string() } else { format!("/t{i}") };
                let name = if i < 3 { 0 } else { i };
                format!("{i}) {r}={root}; {s}=s{i}; {n}=n{name};; ")
            })
            .collect();
        let command = format!(
            "case $k in {arms}z) {r}=mock; {s}=design_rounds; {n}={};; esac; cp /tmp/c \"${r}/${s}/${n}\"",
            TOPIC[0]
        );
        assert!(refused(&guard_says(&repo, &command)), "{command}");
        // what is set where it does not last is no value a later command has
        let gone = format!("{r}=/none; {s}=none; {n}=none");
        for lost in [
            command.replace("esac;", &format!("*) {gone}; exit 1;; esac;")),
            command.replace("esac;", &format!("esac; ({gone});")),
            command.replace("esac;", &format!("esac; when=$({gone}; date);")),
        ] {
            assert!(refused(&guard_says(&repo, &lost)), "{lost}");
        }
    }
}

#[test]
fn a_case_of_more_arms_than_are_tried_one_by_one_is_read_though_one_value_repeats() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let mut arms: Vec<String> = (0 .. 15)
        .map(|i| format!("{i}) A=/tmp/{i}; B=o{i};; "))
        .collect();
    arms.push("15) A=mock; B=design_rounds;; ".to_string());
    arms.push("16) A=/tmp/1; B=o16;; ".to_string());
    for (a, b) in [("R", "S"), ("s", "r"), ("one", "two")] {
        let arms = arms
            .concat()
            .replace("A=", &format!("{a}="))
            .replace("B=", &format!("{b}="));
        let command = format!(
            "case $k in {arms}esac; cp /tmp/c \"${a}/${b}/{}\"",
            TOPIC[0]
        );
        assert!(refused(&guard_says(&repo, &command)), "{command}");
    }
}

/// What a command does when it is run, which tells it from one that never ran.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Does {
    /// It files a topic beside the ones held.
    Lands,
    /// It writes the source file of the tree in IMPL, where that may be written.
    Writes,
    Nothing,
}

struct LetBy {
    command: &'static str,
    /// The round of the clone and of the worktree.
    here:    &'static [&'static str],
    there:   &'static [&'static str],
    does:    Does,
    why:     &'static str,
}

/// Commands an earlier reader refused for a path they do not write, each with why the write cannot
/// land where it was judged. `@T` is the linked worktree and `@C` the clone, where the shell stands.
const WRITES_NOTHING_JUDGED: &[LetBy] = &[
    LetBy {
        command: ">/dev/null cd @T; rm mock/crates/x/src/lib.rs",
        here:    TOPIC,
        there:   IMPL,
        does:    Does::Writes,
        why:     "the move is made whatever stands before it, so the clone keeps its file",
    },
    LetBy {
        command: ">/dev/null cd @T; rm mock/crates/x/src/lib.rs",
        here:    DOC,
        there:   IMPL,
        does:    Does::Writes,
        why:     "the same from another phase",
    },
    LetBy {
        command: "cd @T; while read l; do cd /tmp; done < /dev/null > mock/crates/x/src/lib.rs; rm -f x",
        here:    TOPIC,
        there:   IMPL,
        does:    Does::Writes,
        why:     "a redirect of a loop is opened where the loop starts, which is the worktree",
    },
    LetBy {
        command: "cd @T; while read l; do cd /tmp; done < /dev/null > mock/crates/x/src/lib.rs; rm -f x",
        here:    DOC,
        there:   IMPL,
        does:    Does::Writes,
        why:     "the same from another phase",
    },
    LetBy {
        command: "if true; then cd @T; else rm mock/crates/x/src/lib.rs; fi",
        here:    IMPL,
        there:   TOPIC,
        does:    Does::Nothing,
        why:     "an `else` runs where the move of the other branch was not made",
    },
    LetBy {
        command: "W=@C; (W=@T); cd $W; rm mock/crates/x/src/lib.rs",
        here:    IMPL,
        there:   TOPIC,
        does:    Does::Writes,
        why:     "a subshell's variable ends with it",
    },
    LetBy {
        command: "go() { cd @T; exit; }; go; rm mock/crates/x/src/lib.rs",
        here:    IMPL,
        there:   TOPIC,
        does:    Does::Nothing,
        why:     "nothing runs after a function that exits",
    },
    LetBy {
        command: "if [ -d / ]; then cd @T; exit 0; fi | cat; rm mock/crates/x/src/lib.rs",
        here:    IMPL,
        there:   TOPIC,
        does:    Does::Writes,
        why:     "a move in a part of a pipeline ends with it",
    },
    LetBy {
        command: "cp /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        here:    TOPIC,
        there:   IMPL,
        does:    Does::Lands,
        why:     "a topic lands beside what the round holds, under its own name",
    },
    LetBy {
        command: "mv /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        here:    TOPIC,
        there:   IMPL,
        does:    Does::Lands,
        why:     "the same for a move",
    },
    LetBy {
        command: "cp /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        here:    TOPIC,
        there:   TOPIC,
        does:    Does::Lands,
        why:     "the same with both trees in one phase",
    },
    LetBy {
        command: "mv /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        here:    TOPIC,
        there:   TOPIC,
        does:    Does::Lands,
        why:     "the same for a move",
    },
    LetBy {
        command: "if true; then cd @T; fi; cp /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        here:    TOPIC,
        there:   TOPIC,
        does:    Does::Lands,
        why:     "the same, wherever the shell stands",
    },
    LetBy {
        command: "cp mock/design_rounds/202608010101-abandoned/202608010101_topic.x.md mock/design_rounds/",
        here:    TOPIC,
        there:   IMPL,
        does:    Does::Lands,
        why:     "a topic of an archived round filed again is a new file",
    },
    LetBy {
        command: "cp mock/design_rounds/202608010101-abandoned/202608010101_topic.x.md mock/design_rounds/",
        here:    TOPIC,
        there:   TOPIC,
        does:    Does::Lands,
        why:     "the same with both trees in one phase",
    },
];

/// The committed files of `tree` that are not as the commit has them.
fn changed(tree: &Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["status", "--porcelain", "--untracked-files=no"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn what_an_earlier_reader_refused_and_this_one_lets_by_changes_nothing_that_was_held() {
    for LetBy {
        command,
        here,
        there,
        does,
        why,
    } in WRITES_NOTHING_JUDGED
    {
        let (repo, tree) = clone_and_tree(here, there);
        for root in [&repo, &tree] {
            let archived = root.join(R).join("202608010101-abandoned");
            std::fs::create_dir_all(&archived).unwrap();
            std::fs::write(archived.join("202608010101_topic.x.md"), "# a topic\n").unwrap();
            std::fs::create_dir_all(root.join("mock/crates/x/src")).unwrap();
            std::fs::write(root.join("mock/crates/x/src/lib.rs"), "pub struct A;\n").unwrap();
            git(root, &["add", "-A"]);
            git(root, &[
                "commit",
                "-q",
                "--no-verify",
                "-m",
                "chore: what is held",
            ]);
        }
        let incoming = mockspace_manifest::scratch::held();
        std::fs::write(incoming.join("202609070101_topic.q.md"), "# a new one\n").unwrap();
        let command = command
            .replace("@T", &tree.display().to_string())
            .replace("@C", &repo.display().to_string())
            .replace("/tmp/none", &incoming.display().to_string());
        assert!(passed(&guard_says(&repo, &command)), "refused: {command}");
        // a mark of its own at the end, so a command that does nothing is one that ran
        let ran = incoming.join("ran");
        let run = Command::new("bash")
            .args(["-c", &format!("trap 'touch {}' EXIT; {command}", ran.display())])
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(
            run.status.success() && ran.exists(),
            "did not run through: {command}: {run:?}"
        );
        for (root, phase) in [(&repo, here), (&tree, there)] {
            // a source file may be written in IMPL, and what a round holds nowhere
            let held: String = changed(root)
                .lines()
                .filter(|l| *phase != IMPL || !l.ends_with("lib.rs"))
                .collect();
            assert_eq!(held, "", "{command}\nnot so: {why}");
        }
        let seen =
            [(&repo, here), (&tree, there)]
                .iter()
                .fold(Does::Nothing, |seen, (root, phase)| {
                    let filed = std::fs::read_dir(root.join(R)).unwrap().count();
                    if filed > phase.len() + 1 {
                        Does::Lands
                    } else if **phase == IMPL && changed(root).contains("lib.rs") {
                        Does::Writes
                    } else {
                        seen
                    }
                });
        assert_eq!(seen, *does, "{command}");
    }
}

const CLOSED: &str = "mock/design_rounds/202608010101-ab12";

/// The guard of a repository whose closed rounds live on a data ref.
fn guard_over_closed_rounds(repo: &Path) -> String {
    let mut cfg = cfg_at(repo);
    cfg.data_refs = vec![crate::data_refs::DataRefDecl {
        namespace: Some("rounds".to_string()),
        path: Some("design_rounds".to_string()),
        include: Some(vec!["*/**".to_string()]),
        ..Default::default()
    }];
    guard_of(&cfg)
}

#[test]
fn a_closed_round_a_data_ref_holds_is_taken_off_the_branch() {
    for phase in [TOPIC, IMPL] {
        let (repo, _) = clone_and_tree(phase, phase);
        std::fs::create_dir_all(repo.join(CLOSED)).unwrap();
        for name in ["202608010101-ab12_topic.x.md", "202608010101-ab12_changelist.doc.lock.md"] {
            std::fs::write(repo.join(CLOSED).join(name), "# held\n").unwrap();
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &[
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "chore: a closed round",
        ]);
        let untracked = vec![
            format!("git rm -r --cached --sparse -q -- {CLOSED}"),
            format!("git rm --cached --sparse -r {CLOSED}"),
            format!("git rm --cached --sparse {CLOSED}/202608010101-ab12_topic.x.md"),
            format!("git -C {} rm -r --cached {CLOSED}", repo.display()),
            format!("cd mock && git rm -r -q --cached design_rounds/202608010101-ab12"),
            format!("git rm -r -q --no-cached --cached {CLOSED}"),
            format!("git rm -r -q --no-cached --cach {CLOSED}"),
            format!("ls mock/crates; git rm -r -q --cached {CLOSED}"),
            format!("git rm -r -q --cached {CLOSED} && git commit -q -m 'chore: free {CLOSED}'"),
        ];
        // the control: on a branch that keeps its closed rounds this is a removal from what it holds
        let bad = wrong(&repo, untracked.clone(), refused);
        assert!(
            bad.is_empty(),
            "let through where the branch holds them: {bad:#?}"
        );
        // an ignore rule of anybody's says nothing of whose the file is
        std::fs::write(
            repo.join(".git/info/exclude"),
            "*_topic.*\n/mock/design_rounds/*/**\n",
        )
        .unwrap();
        let bad = wrong(&repo, untracked.clone(), refused);
        assert!(bad.is_empty(), "let through by an ignore rule: {bad:#?}");
        let guard = guard_over_closed_rounds(&repo);
        let says = |command: &str| run_from(&repo, &guard, &bash_payload(command));
        let bad: Vec<_> = untracked.iter().filter(|c| refused(&says(c))).collect();
        assert!(bad.is_empty(), "refused: {bad:#?}");
        let still = [
            // these take the files too
            format!("git rm -r --sparse -q -- {CLOSED}"),
            format!("rm -r {CLOSED}"),
            format!("git rm -r --cached {CLOSED}; rm -r {CLOSED}"),
            format!("git rm -r -q --cached {CLOSED}; cat {CLOSED}/202608010101-ab12_topic.x.md"),
            format!(
                "git rm -r --cached {CLOSED} && echo x > {CLOSED}/202608010101-ab12_topic.x.md"
            ),
            // a write after it, seen or only named
            format!("git rm -r -q --cached {CLOSED}; bash -c 'set -e; rm -r {CLOSED}'"),
            format!(
                "git rm -r -q --cached {CLOSED}; ls -d {CLOSED} | while read -r d; do rm -r \"$d\"; done"
            ),
            format!(
                "git rm -r -q --cached {CLOSED}; ls mock/crates; bash -c 'set -e; rm -r {CLOSED}'"
            ),
            format!("ls mock/crates; git rm -r -q --cached {CLOSED}; bash -c 'rm -r {CLOSED}'"),
            format!(
                "git rm -r -q --cached {CLOSED}; ls mock/crates; cd {R}; bash -c 'rm -r 202608010101-ab12'"
            ),
            format!("git rm -r --cached --no-cached {CLOSED}"),
            format!("git rm -r --cached --no-cach {CLOSED}"),
            // these are the branch's own
            format!("git rm --cached {R}/{}", phase[0]),
            format!("git rm -r --cached {R}"),
        ];
        let bad: Vec<_> = still.iter().filter(|c| !refused(&says(c))).collect();
        assert!(bad.is_empty(), "let through: {bad:#?}");
    }
}
