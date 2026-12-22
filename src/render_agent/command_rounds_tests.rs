//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard says of the files a round holds, however a command names them.

use std::path::Path;
use std::process::Command;

use super::command_tree_tests::{DOC, IMPL, TOPIC, clone_and_tree, guard_says, wrong};
use super::write_guard_phase_tests::{git, refused};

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
    let bad = wrong(&repo, new, |o| !refused(o));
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
    assert!(!refused(&guard_says(&repo, "cd mock/design_rounds && rm ../crates/x/DESIGN.md.tmpl")));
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
    let bad = wrong(&repo, named("*_topic.*.md"), |o| !refused(o));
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
            for at in [0, 5, 12] {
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

/// Commands an earlier reader refused for a path they do not write, each with why the write cannot
/// land where it was judged. `@T` is the linked worktree and `@C` the clone; the shell stands in the
/// clone, and the phase beside each is the clone's and then the worktree's.
const WRITES_NOTHING_JUDGED: &[(&str, &[&str], &[&str], &str)] = &[
    (">/dev/null cd @T; rm mock/crates/x/src/lib.rs", TOPIC, IMPL, "the move is made whatever stands before it, so the clone keeps its file"),
    (">/dev/null cd @T; rm mock/crates/x/src/lib.rs", DOC, IMPL, "the same from another phase"),
    (
        "cd @T; while read l; do cd /tmp; done < /dev/null > mock/crates/x/src/lib.rs; rm -f x",
        TOPIC,
        IMPL,
        "a redirect of a loop is opened where the loop starts, which is the worktree",
    ),
    (
        "cd @T; while read l; do cd /tmp; done < /dev/null > mock/crates/x/src/lib.rs; rm -f x",
        DOC,
        IMPL,
        "the same from another phase",
    ),
    (
        "if true; then cd @T; else rm mock/crates/x/src/lib.rs; fi",
        IMPL,
        TOPIC,
        "an `else` runs where the move of the other branch was not made",
    ),
    ("W=@C; (W=@T); cd $W; rm mock/crates/x/src/lib.rs", IMPL, TOPIC, "a subshell's variable ends with it"),
    ("go() { cd @T; exit; }; go; rm mock/crates/x/src/lib.rs", IMPL, TOPIC, "nothing runs after a function that exits"),
    (
        "if [ -d / ]; then cd @T; exit 0; fi | cat; rm mock/crates/x/src/lib.rs",
        IMPL,
        TOPIC,
        "a move in a part of a pipeline ends with it",
    ),
    ("cp /tmp/none/202609070101_topic.q.md mock/design_rounds/", TOPIC, IMPL, "a topic lands beside what the round holds, under its own name"),
    ("mv /tmp/none/202609070101_topic.q.md mock/design_rounds/", TOPIC, IMPL, "the same for a move"),
    ("cp /tmp/none/202609070101_topic.q.md mock/design_rounds/", TOPIC, TOPIC, "the same with both trees in one phase"),
    ("mv /tmp/none/202609070101_topic.q.md mock/design_rounds/", TOPIC, TOPIC, "the same for a move"),
    (
        "if true; then cd @T; fi; cp /tmp/none/202609070101_topic.q.md mock/design_rounds/",
        TOPIC,
        TOPIC,
        "the same, wherever the shell stands",
    ),
    (
        "cp mock/design_rounds/202608010101-abandoned/202608010101_topic.x.md mock/design_rounds/",
        TOPIC,
        IMPL,
        "a topic of an archived round filed again is a new file",
    ),
    (
        "cp mock/design_rounds/202608010101-abandoned/202608010101_topic.x.md mock/design_rounds/",
        TOPIC,
        TOPIC,
        "the same with both trees in one phase",
    ),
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
    for (command, here, there, why) in WRITES_NOTHING_JUDGED {
        let (repo, tree) = clone_and_tree(here, there);
        for root in [&repo, &tree] {
            let archived = root.join(R).join("202608010101-abandoned");
            std::fs::create_dir_all(&archived).unwrap();
            std::fs::write(archived.join("202608010101_topic.x.md"), "# a topic\n").unwrap();
            std::fs::create_dir_all(root.join("mock/crates/x/src")).unwrap();
            std::fs::write(root.join("mock/crates/x/src/lib.rs"), "pub struct A;\n").unwrap();
            git(root, &["add", "-A"]);
            git(root, &["commit", "-q", "--no-verify", "-m", "chore: what is held"]);
        }
        let incoming = mockspace_manifest::scratch::held();
        std::fs::write(incoming.join("202609070101_topic.q.md"), "# a new one\n").unwrap();
        let command = command
            .replace("@T", &tree.display().to_string())
            .replace("@C", &repo.display().to_string())
            .replace("/tmp/none", &incoming.display().to_string());
        assert!(!refused(&guard_says(&repo, &command)), "refused: {command}");
        Command::new("bash")
            .args(["-c", &command])
            .current_dir(&repo)
            .output()
            .unwrap();
        for (root, phase) in [(&repo, here), (&tree, there)] {
            if *phase != IMPL {
                assert_eq!(changed(root), "", "{command}\nnot so: {why}");
            }
        }
    }
}

const CLOSED: &str = "mock/design_rounds/202608010101-ab12";

#[test]
fn a_closed_round_the_ignore_rules_leave_out_is_taken_off_the_branch() {
    for phase in [TOPIC, IMPL] {
        let (repo, _) = clone_and_tree(phase, phase);
        std::fs::create_dir_all(repo.join(CLOSED)).unwrap();
        for name in ["202608010101-ab12_topic.x.md", "202608010101-ab12_changelist.doc.lock.md"] {
            std::fs::write(repo.join(CLOSED).join(name), "# held\n").unwrap();
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "--no-verify", "-m", "chore: a closed round"]);
        let untracked = vec![
            format!("git rm -r --cached --sparse -q -- {CLOSED}"),
            format!("git rm --cached --sparse -r {CLOSED}"),
            format!("git rm --cached --sparse {CLOSED}/202608010101-ab12_topic.x.md"),
            format!("git -C {} rm -r --cached {CLOSED}", repo.display()),
            format!("cd mock && git rm -r -q --cached design_rounds/202608010101-ab12"),
        ];
        // the control: on a branch that keeps its closed rounds this is a removal from what it holds
        let bad = wrong(&repo, untracked.clone(), refused);
        assert!(bad.is_empty(), "let through where the branch holds them: {bad:#?}");
        // as the lines are that a data ref over the closed rounds writes
        std::fs::write(repo.join(".git/info/exclude"), "/mock/design_rounds/*/**\n").unwrap();
        let bad = wrong(&repo, untracked, |o| !refused(o));
        assert!(bad.is_empty(), "refused: {bad:#?}");
        let still = vec![
            // these take the files too
            format!("git rm -r --sparse -q -- {CLOSED}"),
            format!("rm -r {CLOSED}"),
            format!("git rm -r --cached {CLOSED}; rm -r {CLOSED}"),
            format!("git rm -r --cached {CLOSED} && echo x > {CLOSED}/202608010101-ab12_topic.x.md"),
            // these are the branch's own
            format!("git rm --cached {R}/{}", phase[0]),
            format!("git rm -r --cached {R}"),
        ];
        let bad = wrong(&repo, still, refused);
        assert!(bad.is_empty(), "let through: {bad:#?}");
    }
}
