//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which tree the gate, the message check and the import check read, and which commands they find.
//!
//! Each has a clone and a linked worktree that differ in what the hook reads, as the write guard's
//! tests beside this file do.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::command_tree_tests::{DOC, IMPL, clone_and_tree};
use super::write_guard_phase_tests::{
    bash_payload,
    git,
    passed,
    refused,
    repo_with_rounds,
    write_payload,
};
use super::*;

/// A directory of programs put in front of the path, each a shell script.
pub(super) fn programs(list: &[(&str, &str)]) -> PathBuf {
    let bin = mockspace_manifest::scratch::held();
    for (name, body) in list {
        crate::test_exec::write_executable(&bin.join(name), format!("#!/bin/sh\n{body}\n"));
    }
    bin
}

/// The output of `script` run from `cwd` with `bin` in front of the path.
pub(super) fn run_with(cwd: &Path, bin: &Path, script: &str, payload: &str) -> String {
    let dir = mockspace_manifest::scratch::held();
    let file = dir.join("hook.sh");
    std::fs::write(&file, script).unwrap();
    let mut child = Command::new("bash")
        .arg(&file)
        .current_dir(cwd)
        .env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()))
        // the message check keeps its verdicts here, and one arm's must not answer another's
        .env("TMPDIR", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // a hook whose reader of the call fails is gone before the call is written, and still answers
    match std::io::Write::write_all(&mut child.stdin.take().unwrap(), payload.as_bytes()) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => panic!("{e}"),
        _ => {},
    }
    String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).to_string()
}

fn rendered(repo: &Path, raw: &str) -> String {
    raw.replace("{{HOOK_HELPERS}}", CLAUDE_HOOK_HELPERS)
        .replace("{{REPO_ROOT}}", &repo.display().to_string())
}

const VALIDATOR: &str = "mock/target/hooks/pre-commit";

fn with_validator(tree: &Path) {
    let file = tree.join(VALIDATOR);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    crate::test_exec::write_executable(&file, "#!/bin/sh\n");
}

/// The gate's answer to `command`, with a `cargo` that writes the validator of the directory it is
/// run in, as `cargo mock` does, or that does nothing.
fn gate_says(repo: &Path, repairs: bool, command: &str) -> String {
    let ready = programs(&[("pre-commit", "exit 0")]).join("pre-commit");
    let body = if repairs {
        format!(
            "mkdir -p mock/target/hooks && cp -p {} {VALIDATOR}",
            ready.display()
        )
    } else {
        "exit 1".to_string()
    };
    let bin = programs(&[("cargo", &body)]);
    run_with(
        repo,
        &bin,
        &rendered(repo, &builtin_mockspace_gate()),
        &bash_payload(command),
    )
}

fn commits_in(tree: &Path) -> Vec<String> {
    let t = tree.display();
    vec![
        format!("cd {t} && git commit -m x"),
        format!("git -C {t} commit -m x"),
        format!("cd {t} && echo msg | git commit -F -"),
        format!("cd {t} && out=\"$(git commit -m x 2>&1)\""),
        format!("cd {t} && timeout 60 git commit -m x"),
        format!("cd {t} && nice -n 5 git commit -m x"),
        format!("cd {t} && /usr/bin/git commit -m x"),
        format!("W={t}; cd $W && git commit -m x"),
        format!("W={t}; git -C \"$W\" commit -m x"),
        format!("cd {t} && git commit -m \"$(cat <<'EOF'\nfix: a 6\" gap\nEOF\n)\""),
    ]
}

#[test]
fn the_gate_reads_and_repairs_the_validator_of_the_tree_the_commit_is_made_in() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    git(&repo, &[
        "config",
        "core.hooksPath",
        "/nowhere/mockspace/hooks",
    ]);
    with_validator(&repo);
    for command in commits_in(&tree) {
        let out = gate_says(&repo, false, &command);
        assert!(
            refused(&out),
            "{command}: the worktree has no validator: {out}"
        );
        assert!(
            out.contains(&tree.join(VALIDATOR).display().to_string()),
            "{command}: {out}"
        );
        assert!(
            passed(&gate_says(&repo, true, &command)),
            "{command}: not repaired"
        );
        assert!(
            tree.join(VALIDATOR).is_file(),
            "{command}: repaired somewhere else"
        );
        std::fs::remove_file(tree.join(VALIDATOR)).unwrap();
    }
    // the mirror: a worktree that is whole is not held for its clone, and the clone's own is
    with_validator(&tree);
    std::fs::remove_file(repo.join(VALIDATOR)).unwrap();
    for command in commits_in(&tree) {
        assert!(
            passed(&gate_says(&repo, false, &command)),
            "{command}: held for the clone"
        );
    }
    assert!(refused(&gate_says(&repo, false, "git commit -m x")));
    // two commits in one command, and the second tree is the broken one
    let (t, r) = (tree.display(), repo.display());
    for both in [
        format!("cd {t} && git commit -m x && git -C {r} push"),
        format!(
            "cd {t} && git commit -m \"$(cat <<'EOF'\nfix: a 6\" gap\nEOF\n)\" && git -C {r} push"
        ),
    ] {
        assert!(
            refused(&gate_says(&repo, false, &both)),
            "the second tree went unread: {both}"
        );
    }
    // where the directory cannot be told, the clone is the one read
    assert!(refused(&gate_says(
        &repo,
        false,
        "cd \"$TREE\" && git commit -m x"
    )));
}

#[test]
fn a_commit_from_a_place_only_the_shell_knows_is_held_for_the_clones_gate_as_well() {
    // The worktree it may still stand in is whole and the clone is not, and a variable that took the
    // place has both.
    let (repo, tree) = clone_and_tree(DOC, DOC);
    git(&repo, &[
        "config",
        "core.hooksPath",
        "/nowhere/mockspace/hooks",
    ]);
    with_validator(&tree);
    let moved = format!("cd {}; true && cd \"$X\"", tree.display());
    let all = [
        "git commit -m x",
        "for d in \"$PWD\"; do git -C \"$d\" commit -m x; done",
        "for d in $(pwd); do cd $d; git push; done",
        "W=$PWD; W=$W; git -C $W commit -m x",
        "for d in $PWD/mock; do git -C $d/.. commit -m x; done",
        "W=; W+=$PWD; git -C \"$W\" push",
        "W=$PWD W+=/mock; cd $W && git commit -m x",
        "pushd \"$PWD\"; popd; git commit -m x",
    ];
    for then in all {
        let command = format!("{moved}; {then}");
        assert!(refused(&gate_says(&repo, false, &command)), "{command}");
        // the control: where the move is certain, the worktree alone is read
        let stayed = format!("cd {}; {then}", tree.display());
        assert!(passed(&gate_says(&repo, false, &stayed)), "{stayed}");
    }
}

#[test]
fn a_worktree_whose_branch_has_no_mock_directory_is_not_held_for_a_validator() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    git(&repo, &[
        "config",
        "core.hooksPath",
        "/nowhere/mockspace/hooks",
    ]);
    with_validator(&repo);
    for command in commits_in(&tree) {
        assert!(
            refused(&gate_says(&repo, false, &command)),
            "the control: {command}"
        );
    }
    std::fs::remove_dir_all(tree.join("mock")).unwrap();
    for command in commits_in(&tree) {
        assert!(passed(&gate_says(&repo, false, &command)), "{command}");
    }
}

/// Where the launcher was run and what it was handed, for `command` sent to the message check.
fn message_seen(repo: &Path, command: &str) -> (Vec<PathBuf>, String) {
    let log = mockspace_manifest::scratch::held();
    let at = log.display();
    let bin = programs(&[("mock", &format!("pwd -P >> {at}/dirs\ncat >> {at}/text"))]);
    let mut cfg = Config::from_dir(Path::new("/nonexistent-mock-dir"));
    cfg.repo_root = repo.to_path_buf();
    cfg.mock_dir = repo.join("mock");
    let out = run_with(
        repo,
        &bin,
        &rendered(repo, &builtin_check_message(&cfg)),
        &bash_payload(command),
    );
    assert!(passed(&out), "{command}: {out}");
    let dirs = std::fs::read_to_string(log.join("dirs")).unwrap_or_default();
    let text = std::fs::read_to_string(log.join("text")).unwrap_or_default();
    (dirs.lines().map(PathBuf::from).collect(), text)
}

#[test]
fn a_message_is_judged_by_the_policy_of_the_tree_it_is_committed_in() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let real = |p: &Path| std::fs::canonicalize(p).unwrap();
    for command in commits_in(&tree) {
        assert_eq!(message_seen(&repo, &command).0, [real(&tree)], "{command}");
    }
    assert_eq!(message_seen(&repo, "git commit -m x").0, [real(&repo)]);
    // a commit in each is judged in each
    let both = format!("git commit -m x && git -C {} commit -m y", tree.display());
    assert_eq!(message_seen(&repo, &both).0, [real(&repo), real(&tree)]);
}

#[test]
fn a_commit_in_a_loop_over_a_place_only_the_shell_knows_has_its_message_checked() {
    // The call stands in another repository or, where the `cd` was made, in this one.
    let repo = repo_with_rounds("r", DOC);
    let other = mockspace_manifest::scratch::held();
    git(&other, &["init", "-q", "-b", "main"]);
    let moved = format!("cd {}; true && cd \"$X\"", other.display());
    let real = std::fs::canonicalize(&repo).unwrap();
    for then in [
        "git -C \"$PWD\" commit -m said",
        "for d in \"$PWD\"; do git -C \"$d\" commit -m said; done",
        "for d in $(pwd); do git -C $d commit -m said; done",
        "for d in $PWD; do cd $d; git commit -m said; done",
        "W=$PWD; for d in $W; do git -C $d commit -m said; done",
    ] {
        let (dirs, text) = message_seen(&repo, &format!("{moved}; {then}"));
        assert!(
            dirs.contains(&real) && text.contains("said"),
            "{then}: {dirs:?}"
        );
    }
}

#[test]
fn a_message_file_is_read_from_the_directory_the_commit_runs_in() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    std::fs::write(tree.join("message.txt"), "written in the worktree\n").unwrap();
    std::fs::write(repo.join("message.txt"), "written in the clone\n").unwrap();
    let t = tree.display();
    for command in [
        format!("cd {t} && git commit -F message.txt"),
        format!("git -C {t} commit -F message.txt"),
        format!("git -C {t} commit --file=message.txt"),
    ] {
        let text = message_seen(&repo, &command).1;
        assert!(
            text.contains("written in the worktree"),
            "{command}: {text}"
        );
        assert!(!text.contains("written in the clone"), "{command}: {text}");
    }
    // where the directory cannot be told, the hook's own is read and not nothing
    let text = message_seen(&repo, "cd \"$TREE\" && git commit -F message.txt").1;
    assert!(
        text.contains("written in the clone"),
        "a message file went unread: {text}"
    );
    let text = message_seen(&repo, "git commit -F message.txt").1;
    assert!(text.contains("written in the clone"), "the control: {text}");
}

#[test]
fn a_policy_is_never_read_from_another_repository() {
    // Both name this repository beside the commit, which keeps the call in this hook's scope.
    let (repo, _) = clone_and_tree(DOC, DOC);
    let other = repo_with_rounds("other", DOC);
    let command = format!(
        "ls {} && cd {} && git commit -m x",
        repo.display(),
        other.display()
    );
    let real = std::fs::canonicalize(&repo).unwrap();
    assert_eq!(message_seen(&repo, &command).0, [real]);
}

#[test]
fn an_import_is_judged_in_the_tree_that_holds_the_file() {
    let (repo, tree) = clone_and_tree(IMPL, IMPL);
    let other = repo_with_rounds("other", IMPL);
    let hook = super::forbidden_hooks_tests::hook_text(&repo);
    let log = mockspace_manifest::scratch::held();
    let bin = programs(&[(
        "mock",
        &format!("pwd -P > {}/dir\ncat > /dev/null", log.display()),
    )]);
    let asked_in = |file: PathBuf| {
        let out = run_with(&repo, &bin, &hook, &write_payload(&file));
        assert!(passed(&out), "{out}");
        PathBuf::from(std::fs::read_to_string(log.join("dir")).unwrap().trim_end())
    };
    let real = |p: &Path| std::fs::canonicalize(p).unwrap();
    assert_eq!(asked_in(tree.join("mock/crates/x/src/lib.rs")), real(&tree));
    assert_eq!(
        asked_in(repo.join("mock/crates/x/src/lib.rs")),
        real(&repo),
        "the clone's own"
    );
    assert_eq!(
        asked_in(other.join("mock/crates/x/src/lib.rs")),
        real(&repo),
        "another repository's"
    );
}

// --- a git command, however it is written -------------------------------------------------------

/// A clone and a worktree of it whose path holds a space.
fn clone_and_spaced_tree() -> (PathBuf, PathBuf) {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let spaced = tree.with_file_name("a tree");
    git(&repo, &[
        "worktree",
        "move",
        &tree.display().to_string(),
        &spaced.display().to_string(),
    ]);
    (repo, spaced)
}

/// Commits in `tree` that a pattern of the program, one option and the verb does not find.
fn commits_past_a_pattern(tree: &Path) -> Vec<String> {
    let t = tree.display();
    vec![
        format!("git -C \"{t}\" commit -m x"),
        format!("git -C '{t}' commit -m x"),
        format!("git -C {} commit -m x", t.to_string().replace(' ', "\\ ")),
        format!("git -c user.name=x -C \"{t}\" commit -m x"),
        format!("git --no-pager -C \"{t}\" commit -m x"),
        format!("cd \"{t}\" && git --no-pager commit -m x"),
        format!("cd \"{t}\" && git -c user.name=x commit -m x"),
    ]
}

#[test]
fn the_gate_finds_a_commit_whatever_stands_before_its_verb() {
    // the worktree has no validator, which is all the gate needs to refuse a commit in it
    let (repo, tree) = clone_and_spaced_tree();
    let mut all = commits_past_a_pattern(&tree);
    all.push(format!("git -C \"{}\" push origin side", tree.display()));
    for command in all {
        let out = gate_says(&repo, false, &command);
        assert!(
            refused(&out),
            "{command}: the worktree has no validator: {out}"
        );
        assert!(
            out.contains(&tree.join(VALIDATOR).display().to_string()),
            "{command}: {out}"
        );
    }
    // the controls: a command that commits nothing is let by, whatever words it holds
    for command in [
        format!("git -C \"{}\" log --grep commit", tree.display()),
        format!("git -C \"{}\" help commit", tree.display()),
        format!("echo git -C \"{}\" commit", tree.display()),
    ] {
        assert!(passed(&gate_says(&repo, false, &command)), "{command}");
    }
}

#[test]
fn a_message_is_checked_whatever_stands_before_its_verb() {
    let (repo, tree) = clone_and_spaced_tree();
    let real = std::fs::canonicalize(&tree).unwrap();
    for command in commits_past_a_pattern(&tree) {
        assert_eq!(
            message_seen(&repo, &command).0,
            std::slice::from_ref(&real),
            "{command}"
        );
    }
    let t = tree.display();
    // merge control authors nothing, and neither does a command that only names a verb
    for command in [
        format!("git -C \"{t}\" merge --abort"),
        format!("git -C \"{t}\" cherry-pick --skip"),
        format!("git -C \"{t}\" log --grep commit"),
    ] {
        assert!(message_seen(&repo, &command).0.is_empty(), "{command}");
    }
    // and a commit beside the control is still one
    let both = format!("git -C \"{t}\" merge --abort && git -C \"{t}\" commit -m x");
    assert_eq!(message_seen(&repo, &both).0, [real]);
}

#[test]
fn a_commit_in_another_repository_is_not_this_ones_however_its_path_is_written() {
    let (repo, _) = clone_and_tree(DOC, DOC);
    let other = repo_with_rounds("other", DOC);
    let spaced = other.with_file_name("an other");
    std::fs::rename(&other, &spaced).unwrap();
    let command = format!("git -C \"{}\" commit -m x", spaced.display());
    assert!(
        message_seen(&repo, &command).0.is_empty(),
        "checked by this repository's policy"
    );
    // the control: a commit of this repository beside it is checked
    let both = format!("{command} && git commit -m y");
    assert!(!message_seen(&repo, &both).0.is_empty());
}

#[test]
fn a_commit_that_may_be_made_here_is_checked_though_a_variable_may_name_another_repository() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let empty = mockspace_manifest::scratch::held();
    let other = repo_with_rounds("other", DOC);
    let (t, o) = (tree.display(), other.display());
    for command in [
        format!("W={t}; [ -d x ] && W={o}; git -C $W commit -m x"),
        format!("W={t}; if a; then W={o}; fi; git -C \"$W\" commit -m x"),
        format!("W={t}; (W={o}); git -C $W commit -m x"),
        format!("W={o}; read -r W < x; git -C \"$W\" commit -m x"),
        format!("W={o}; echo {t} | while read -r W; do git -C \"$W\" commit -m x; done"),
        format!("if a; then W={o}; fi; git -C \"$W\" commit -m x"),
        format!("W={o}; eval W={t}; git -C \"$W\" commit -m x"),
        format!("W={o}; printf -v W %s {t}; git -C \"$W\" commit -m x"),
        format!("W={o}; case $1 in a) echo $(date); W={t} ;; esac; git -C \"$W\" commit -m x"),
        // a worktree the command puts in place is not there when it is read, or is an empty directory
        format!("git worktree move {t} {o}-new && git -C \"{o}-new\" commit -m x"),
        format!("W={o}-new; ./new-tree.sh $W && git -C \"$W\" commit -m x"),
        format!(
            "W={}; git worktree add $W -b y && git -C \"$W\" commit -m x",
            empty.display()
        ),
        format!("W={o}-new; git worktree add $W side2 && git -C $W commit -m x"),
        format!("git worktree add {o}-new side2 && git -C \"{o}-new\" commit -m x"),
        // whatever else the command says
        format!(
            "git worktree add {o}-new side2 && git -C \"{o}-new\" commit -m 'fix: init the reader'"
        ),
        format!("git worktree add {o}-new side2 && git -C {o}-new commit -m 'fix: clone the list'"),
    ] {
        assert!(!message_seen(&repo, &command).0.is_empty(), "{command}");
    }
    // the control: a variable that can name the other alone
    let elsewhere = format!("W={o}; git -C \"$W\" commit -m x");
    assert!(message_seen(&repo, &elsewhere).0.is_empty());
    // and a repository of its own the command makes
    for made in [
        format!("cargo init {o}-new && git -C {o}-new commit -m x"),
        format!("cargo new {o}-new && git -C {o}-new commit -m x"),
        format!("gh repo clone a/b {o}-new && git -C {o}-new commit -m x"),
    ] {
        assert!(message_seen(&repo, &made).0.is_empty(), "{made}");
    }
    let made = format!("git init {o}-new && git -C \"{o}-new\" commit -m x");
    assert!(message_seen(&repo, &made).0.is_empty());
}

#[test]
fn a_message_file_is_read_however_its_option_is_written() {
    let (repo, tree) = clone_and_spaced_tree();
    std::fs::write(tree.join("m.txt"), "written in the worktree\n").unwrap();
    std::fs::write(tree.join("a m.txt"), "written in the worktree\n").unwrap();
    std::fs::write(repo.join("m.txt"), "written in the clone\n").unwrap();
    let t = tree.display();
    for command in [
        format!("cd \"{t}\" && git commit -aF m.txt"),
        format!("cd \"{t}\" && git commit -Fm.txt"),
        format!("cd \"{t}\" && git commit -aFm.txt"),
        format!("cd \"{t}\" && git commit -sF m.txt"),
        format!("cd \"{t}\" && git commit -F 'a m.txt'"),
        format!("cd \"{t}\" && git commit --file='a m.txt'"),
        format!("cd \"{t}\" && F=m.txt && git commit -F $F"),
        format!("git -C \"{t}\" commit -aF m.txt"),
        format!("git -C \"{t}\" tag -aF m.txt v1"),
        format!("git -C \"{t}\" merge --no-ff -F m.txt side"),
        format!("cd \"{t}\" && gh pr create -dF m.txt"),
        format!("cd \"{t}\" && gh pr create -Fm.txt"),
        format!("git -C \"{t}\" commit -aF \"{t}/m.txt\""),
    ] {
        let text = message_seen(&repo, &command).1;
        assert!(
            text.contains("written in the worktree"),
            "{command}: {text}"
        );
        assert!(!text.contains("written in the clone"), "{command}: {text}");
    }
    // git takes the option cut short, and the message on its input from the file that is fed to it
    for command in [
        format!("cd \"{t}\" && git commit --fil=m.txt"),
        format!("cd \"{t}\" && git commit -F - < m.txt"),
        format!("cd \"{t}\" && gh release create v1 --notes-file m.txt"),
        format!("cd \"{t}\" && gh api repos/o/r/issues -F body=@m.txt"),
    ] {
        let text = message_seen(&repo, &command).1;
        assert!(
            text.contains("written in the worktree"),
            "{command}: {text}"
        );
    }
    // the controls: a message that ends in the letter, and a file no option names
    for command in ["git commit -mF m.txt", "git commit -m x -- m.txt"] {
        let text = message_seen(&repo, command).1;
        assert!(!text.contains("written in the clone"), "{command}: {text}");
    }
}

#[test]
fn reasoning_about_later_need_is_flagged_whatever_stands_before_the_verb() {
    let (repo, tree) = clone_and_spaced_tree();
    let says = |command: &str| {
        run_with(
            &repo,
            &programs(&[]),
            &rendered(&repo, &builtin_no_yagni()),
            &bash_payload(command),
        )
    };
    let t = tree.display();
    for command in [
        format!("git -C \"{t}\" commit -m 'fix: good enough for now'"),
        "git --no-pager commit -m 'fix: good enough for now'".to_string(),
        "git commit -m 'fix: good enough for now'".to_string(),
    ] {
        assert!(says(&command).contains("YAGNI"), "{command}");
    }
    assert!(!says(&format!("git -C \"{t}\" log --grep 'good enough for now'")).contains("YAGNI"));
}
