//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which tree a generated hook reads when a command works in another than the shell stands in.
//!
//! Every arm has a clone, for which the hook is generated and from which it is run, and a linked
//! worktree of it. The two differ in what the hook reads: the phase of the round, the validator, the
//! policy file. An arm whose answer the clone's own state gives as well has its mirror beside it,
//! with the two trees the other way round, so no pair passes on a hook that prefers one of them.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::write_guard_phase_tests::{
    bash_payload,
    git,
    guard_for,
    refused,
    repo_with_rounds,
    run_from,
    write_payload,
};
use super::*;

pub(super) const TOPIC: &[&str] = &["202609062237_topic.a-thing.md"];
pub(super) const DOC: &[&str] = &["202609062237_changelist.doc.md"];
pub(super) const IMPL: &[&str] = &["202609062237_changelist.doc.lock.md", "202609062237_changelist.src.md"];

const NEW_TOPIC: &str = "mock/design_rounds/202609070101_topic.new.md";
const TEMPLATE: &str = "mock/crates/x/DESIGN.md.tmpl";

/// A clone whose round holds `clone`, and a linked worktree of it whose round holds `tree`.
pub(super) fn clone_and_tree(clone: &[&str], tree: &[&str]) -> (PathBuf, PathBuf) {
    let repo = repo_with_rounds("clone", clone);
    let wt = mockspace_manifest::scratch::held().join("tree");
    let at = wt.display().to_string();
    git(&repo, &["worktree", "add", "-q", "-b", "side", &at]);
    let rounds = wt.join("mock/design_rounds");
    for name in clone {
        std::fs::remove_file(rounds.join(name)).unwrap();
    }
    std::fs::create_dir_all(&rounds).unwrap();
    for name in tree {
        std::fs::write(rounds.join(name), "# a round file\n").unwrap();
    }
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-q", "--no-verify", "--allow-empty", "-m", "chore: another round"]);
    (repo, wt)
}

/// What the clone's write guard says of `command`, run from the clone.
pub(super) fn guard_says(repo: &Path, command: &str) -> String {
    run_from(repo, &guard_for(repo), &bash_payload(command))
}

/// The commands that write `path`, relative to the tree, into `tree` while the shell stands elsewhere.
fn writes_into(tree: &Path, path: &str) -> Vec<String> {
    let t = tree.display();
    vec![
        format!("cd {t} && tee {path}"),
        format!("cd \"{t}\" && tee '{path}'"),
        format!("cd {t}; tee {path}"),
        format!("cd {t}\ntee {path}"),
        format!("cd {t} || exit 1\ntee {path}"),
        format!("(cd {t} && tee {path})"),
        format!("pushd {t} && tee {path}"),
        format!("cd {t}/mock && cd .. && tee {path}"),
        format!("git -C {t} mv a.md {path}"),
        format!("tee \"{t}/{path}\""),
        format!("cat <<'EOF' > /dev/null\nit isn't a move\ncd /\nEOF\ncd {t} && tee {path}"),
    ]
}

#[test]
fn a_topic_written_into_a_tree_in_topic_passes_though_the_shells_clone_is_in_impl() {
    let (repo, tree) = clone_and_tree(IMPL, TOPIC);
    let wrong: Vec<String> = writes_into(&tree, NEW_TOPIC)
        .into_iter()
        .filter(|c| refused(&guard_says(&repo, c)))
        .collect();
    assert!(wrong.is_empty(), "refused by the clone's phase: {wrong:#?}");
    // the control: the same write into the clone is still refused
    assert!(refused(&guard_says(&repo, &format!("tee {NEW_TOPIC}"))));
}

#[test]
fn a_topic_written_into_a_tree_in_impl_is_refused_though_the_shells_clone_is_in_topic() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let wrong: Vec<String> = writes_into(&tree, NEW_TOPIC)
        .into_iter()
        .filter(|c| {
            let out = guard_says(&repo, c);
            !(refused(&out) && out.contains("Phase: IMPL"))
        })
        .collect();
    assert!(wrong.is_empty(), "passed by the clone's phase: {wrong:#?}");
    assert!(!refused(&guard_says(&repo, &format!("tee {NEW_TOPIC}"))), "the control");
}

#[test]
fn a_relative_path_is_read_from_the_directory_the_payload_names() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let mut payload: serde_json::Value =
        serde_json::from_str(&bash_payload(&format!("tee {NEW_TOPIC}"))).unwrap();
    payload["cwd"] = tree.display().to_string().into();
    let out = run_from(&repo, &guard_for(&repo), &payload.to_string());
    assert!(refused(&out) && out.contains("Phase: IMPL"), "{out}");
}

#[test]
fn a_path_named_from_inside_the_mock_directory_is_still_a_path_under_it() {
    // The word itself does not hold the mock directory's name; the path it stands for does.
    let (repo, tree) = clone_and_tree(DOC, IMPL);
    let t = tree.display();
    for command in [
        format!("cd {t}/mock && rm crates/x/DESIGN.md.tmpl"),
        format!("cd {t}/mock/crates/x && rm DESIGN.md.tmpl"),
        format!("cd {t}/mock/crates/x && cp /etc/hostname NEW.md.tmpl"),
    ] {
        let out = guard_says(&repo, &command);
        assert!(refused(&out) && out.contains("Phase: IMPL"), "{command}: {out}");
    }
    // the controls: the clone's template is writable in DOC, and a file elsewhere is nobody's
    assert!(!refused(&guard_says(&repo, "cd mock && rm crates/x/DESIGN.md.tmpl")));
    assert!(!refused(&guard_says(&repo, &format!("cd {t} && rm README.md"))));
}

#[test]
fn a_path_in_a_directory_that_is_not_there_yet_is_judged_by_the_tree_it_would_be_in() {
    // The hook is generated for a clone that also holds the worktree, since an editor tool's path
    // outside the clone is not this guard's.
    let (repo, _) = clone_and_tree(DOC, DOC);
    let inner = repo.join("trees/inner");
    let at = inner.display().to_string();
    git(&repo, &["worktree", "add", "-q", "-b", "inner", &at]);
    let rounds = inner.join("mock/design_rounds");
    std::fs::rename(rounds.join(DOC[0]), rounds.join(TOPIC[0])).unwrap();
    git(&inner, &["add", "-A"]);
    git(&inner, &["commit", "-q", "--no-verify", "-m", "chore: back to topic"]);
    let new = "mock/crates/new/docs/DESIGN.md.tmpl";
    let guard = guard_for(&repo);
    let out = run_from(&repo, &guard, &write_payload(&inner.join(new)));
    assert!(refused(&out) && out.contains("Phase: TOPIC"), "by an editor tool: {out}");
    let out = guard_says(&repo, &format!("tee {}", inner.join(new).display()));
    assert!(refused(&out) && out.contains("Phase: TOPIC"), "by a command: {out}");
    // the control: the clone is in DOC, where the same new template is allowed
    assert!(!refused(&run_from(&repo, &guard, &write_payload(&repo.join(new)))));
}

#[test]
fn a_copy_is_judged_by_where_it_lands_and_a_move_by_both_ends() {
    let (repo, tree) = clone_and_tree(DOC, IMPL);
    let (here, there) = (repo.join(TEMPLATE), tree.join(TEMPLATE));
    let (here, there) = (here.display(), there.display());
    assert!(!refused(&guard_says(&repo, &format!("cp {there} {here}"))), "into the tree in DOC");
    let out = guard_says(&repo, &format!("cp {here} {there}"));
    assert!(refused(&out) && out.contains("Phase: IMPL"), "into the tree in IMPL: {out}");
    // a move takes its source away, so both ends are written
    for command in [format!("mv {there} {here}"), format!("mv {here} {there}")] {
        let out = guard_says(&repo, &command);
        assert!(refused(&out) && out.contains("Phase: IMPL"), "{command}: {out}");
    }
}

#[test]
fn every_path_a_command_writes_is_judged_by_its_own_tree() {
    let (repo, tree) = clone_and_tree(DOC, IMPL);
    let command = format!("rm {TEMPLATE} && cd {} && rm {TEMPLATE}", tree.display());
    let out = guard_says(&repo, &command);
    assert!(refused(&out) && out.contains("Phase: IMPL"), "the second write went unread: {out}");
    assert!(!refused(&guard_says(&repo, &format!("rm {TEMPLATE}"))), "the control");
}

#[test]
fn a_move_inside_a_group_ends_with_the_group() {
    let (repo, tree) = clone_and_tree(DOC, IMPL);
    let command = format!("(cd {} && ls) && rm {TEMPLATE}", tree.display());
    let out = guard_says(&repo, &command);
    assert!(!refused(&out), "the group's directory outlived it: {out}");
}

/// Commands that write [`NEW_TOPIC`] from a directory only the shell can tell.
fn writes_from_nowhere_known() -> Vec<String> {
    let mut all: Vec<String> =
        ["cd \"$TREE\"", "cd `cat where`", "cd $(dirname \"$TREE\")", "cd \"$(mktemp -d)\""]
            .iter()
            .map(|moved| format!("{moved} && tee {NEW_TOPIC}"))
            .collect();
    for front in ["$TREE", "\"$TREE\"", "`cat where`", "$(dirname \"$TREE\")"] {
        all.push(format!("tee {front}/{NEW_TOPIC}"));
    }
    all.push(format!("R=$(mktemp -d); tee \"$R/{NEW_TOPIC}\""));
    all.push("cd \"$TREE/mock\" && tee design_rounds/202609070101_topic.new.md".to_string());
    all.push("cd \"$TREE\" && cd mock/design_rounds && tee 202609070101_topic.new.md".to_string());
    all
}

#[test]
fn a_directory_the_reader_has_is_never_asked_for() {
    // The trees differ, so a directory taken for unknown would be refused.
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let (t, l) = (tree.display(), "mock/crates/x/src/lib.rs");
    let here = vec![
        format!("cd \"$(git rev-parse --show-toplevel)\" && tee {NEW_TOPIC}"),
        format!("R=$(git rev-parse --show-toplevel 2>/dev/null); tee \"$R/{NEW_TOPIC}\""),
        format!("cd `pwd` && tee {NEW_TOPIC}"),
        format!("tee \"$PWD/{NEW_TOPIC}\""),
        format!("tee $(pwd)/{NEW_TOPIC}"),
    ];
    let bad = wrong(&repo, here, |o| !refused(o));
    assert!(bad.is_empty(), "the clone is in TOPIC: {bad:#?}");
    let there = vec![
        format!("cd {t} && tee \"$PWD/{l}\""),
        format!("cd {t} && D=$(pwd) && cd / && tee $D/{l}"),
        format!("for w in {t}; do tee $w/{l}; done"),
    ];
    let bad = wrong(&repo, there, |o| !refused(o));
    assert!(bad.is_empty(), "the worktree is in IMPL: {bad:#?}");
}

/// The commands of `all` whose answer from the clone is not what `right` says it should be.
pub(super) fn wrong(repo: &Path, all: Vec<String>, right: impl Fn(&str) -> bool) -> Vec<String> {
    all.into_iter().filter(|c| !right(&guard_says(repo, c))).collect()
}

#[test]
fn a_directory_only_the_shell_can_tell_is_asked_for_only_where_the_trees_differ() {
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let bad = wrong(&repo, writes_from_nowhere_known(), |o| refused(o) && o.contains("absolute path"));
    assert!(bad.is_empty(), "the trees differ and the way through is not said: {bad:#?}");
    let whole = format!("cd \"$TREE\" && tee {}", repo.join(NEW_TOPIC).display());
    assert!(!refused(&guard_says(&repo, &whole)), "an absolute path needs no directory");
    // every tree would let it by, and then every tree would refuse it, in the words of the phase
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let bad = wrong(&repo, writes_from_nowhere_known(), |o| !refused(o));
    assert!(bad.is_empty(), "refused though every tree is in TOPIC: {bad:#?}");
    let (repo, _) = clone_and_tree(IMPL, IMPL);
    let bad = wrong(&repo, writes_from_nowhere_known(), |o| refused(o) && o.contains("Phase: IMPL"));
    assert!(bad.is_empty(), "passed though every tree is in IMPL: {bad:#?}");
    // a clone with no worktree beside it has one answer, and it is never asked
    drop(tree);
    let alone = repo_with_rounds("alone", TOPIC);
    let bad = wrong(&alone, writes_from_nowhere_known(), |o| !refused(o));
    assert!(bad.is_empty(), "refused in a repository of one tree: {bad:#?}");
}

#[test]
fn no_shape_the_reader_misses_turns_a_refusal_into_a_pass() {
    // Both trees are in TOPIC, where nothing under the crates may be written, so every one of these
    // is refused wherever its path is placed. Each writes the source file, beside things that hide it.
    let (repo, tree) = clone_and_tree(TOPIC, TOPIC);
    let (l, t) = ("mock/crates/x/src/lib.rs", tree.display());
    let all = vec![
        // a path held in a variable
        format!("F={l}; rm $F"),
        format!("F={t}/{l} && sed -i 's/a/b/' $F"),
        "DIR=mock/crates/x && rm $DIR/src/lib.rs".to_string(),
        format!("FILES=\"{l} {TEMPLATE}\"; rm $FILES"),
        format!("export F={l} && rm \"${{F}}\""),
        // quoting that goes on past a commit message
        format!("git commit -m \"$(cat <<'EOF'\nfix: a 6\" gap\nEOF\n)\" && rm {l}"),
        format!("git commit -m \"$(cat <<'EOF'\nfix: say \"can't\" once\nEOF\n)\" && rm {l}"),
        format!("echo $'it\\'s' && rm {l}"),
        // a write of an allowed path beside it, before and after
        format!("echo x > {l} && rm mock/agent/old.md"),
        format!("rm mock/agent/old.md && echo x > {l}"),
        format!("touch {l}; rm mock/agent/x"),
        format!("sed -E -i s/a/b/ {l}; rm mock/agent/x"),
        format!("rm mock/agent/x; sed --in-place s/a/b/ {l}"),
        format!("cp /tmp/a {l} -f; cp /tmp/a mock/agent/b"),
        // a new file named from inside the mock directory
        "cd mock/crates/x && echo a | tee src/new.rs > /dev/null".to_string(),
        "cd mock/crates/x && tee src/new.rs >/dev/null <<'EOF'\nx\nEOF".to_string(),
        "cd mock/crates/x && mkdir -p src/n && cp /tmp/a src/n/new.rs".to_string(),
        // constructs that look like others
        format!("(( y = 1 << 3 ))\nrm {l}"),
        format!("echo $((1 << 3))\nrm {l}"),
        format!("bash <<'EOF'\nrm {l}\nEOF"),
        format!("bash -c \"cd {t} && rm {l}\""),
        format!("find mock/crates/x -name '*.rs' | xargs rm"),
        format!("for f in mock/crates/x/src/*.rs; do rm $f; done"),
        format!("timeout 5 rm mock/agent/x {l}"),
        format!("git rm mock/agent/x {l}"),
        // seen by the reader and not placed by it
        format!("python3 -c \"open('{l}','w').write('x')\" && rm -f /tmp/x"),
        format!("python3 -c \"\np = '{l}'\nopen(p,'w')\n\" && rm -f /tmp/x"),
        format!("X=${{X:-{l}}}; sed -i s/a/b/ $X"),
        "cd mock/crates/x && find . -name '*.rs' -exec sed -i s/a/b/ {} +".to_string(),
        "cd mock/crates/x && python3 gen.py && rm /tmp/x".to_string(),
        format!("FILES=({l}); sed -i s/a/b/ \"${{FILES[@]}}\""),
        "cp -tmock/crates/x/src /tmp/a.rs".to_string(),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_move_that_ends_does_not_place_what_comes_after_it() {
    // The clone is in TOPIC, where the source file is refused, and the worktree in IMPL, where it is not.
    let (repo, tree) = clone_and_tree(TOPIC, IMPL);
    let (l, t) = ("mock/crates/x/src/lib.rs", tree.display());
    std::os::unix::fs::symlink(tree.join("mock/crates"), repo.join("link")).unwrap();
    let all = vec![
        format!("cd {t} | cat; rm {l}"),
        format!("cd {t} && cd - && rm {l}"),
        format!("pushd {t}; popd; rm {l}"),
        format!("x=\"$(cd {t} && pwd)\"; rm {l}"),
        format!("x=`cd {t}`; rm {l}"),
        format!("cd {t} && make & rm {l}"),
        format!("cd link && cd .. && rm {l}"),
    ];
    let bad = wrong(&repo, all, |o| refused(o) && o.contains("Phase: TOPIC"));
    assert!(bad.is_empty(), "placed in the worktree: {bad:#?}");
    // the mirror: a `)` of a case pattern ends no group
    let still = format!("(cd {t}; case a in a) ls ;; esac; rm {l})");
    assert!(!refused(&guard_says(&repo, &still)), "the group ended early");
}

#[test]
fn a_command_that_writes_nothing_gated_is_let_by() {
    let (repo, tree) = clone_and_tree(TOPIC, TOPIC);
    let l = "mock/crates/x/src/lib.rs";
    let all = vec![
        format!("cp {l} /tmp/out.rs"),
        format!("cp {}/{l} /tmp/out.rs", tree.display()),
        "T=/tmp/a-scratch; cp -r mock \"$T/copy\" && rm -rf \"$T/copy\"".to_string(),
        format!("cat {l}"),
        "rm mock/agent/x.md; cp mock/agent/a.md mock/agent/b.md".to_string(),
        "cd mock/crates && cargo test 2>&1 | tee /tmp/log".to_string(),
        "cd mock/crates && cargo test >&2 | tee /tmp/log 2>&1".to_string(),
        format!("git commit -m \"fix: rm {l} at last\" && rm /tmp/x"),
    ];
    let bad = wrong(&repo, all, |o| !refused(o));
    assert!(bad.is_empty(), "refused: {bad:#?}");
}

#[test]
fn an_array_is_read_past_its_first_element() {
    // In DOC the template may be written and the source file may not, and the source file is first.
    let (repo, _) = clone_and_tree(DOC, DOC);
    let command = format!(
        "FILES=(mock/crates/x/src/lib.rs {TEMPLATE})\nfor f in \"${{FILES[@]}}\"; do sed -i s/a/b/ \"$f\"; done"
    );
    assert!(refused(&guard_says(&repo, &command)), "the first element lost its directory");
}

#[test]
fn many_paths_of_one_tree_read_its_phase_once() {
    // Counted, not timed: the guard lists the tracked rounds of a tree through `git ls-files`.
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let log = mockspace_manifest::scratch::held().join("calls");
    let real = Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap();
    let bin = programs(&[(
        "git",
        &format!("case \"$*\" in *'ls-files mock/design_rounds/') echo x >> {} ;; esac\nexec {} \"$@\"", log.display(), real.trim()),
    )]);
    let listed = |command: &str| {
        let _ = std::fs::remove_file(&log);
        let out = run_with(&repo, &bin, &guard_for(&repo), &bash_payload(command));
        assert!(!refused(&out), "{command}: {out}");
        std::fs::read_to_string(&log).unwrap().lines().count()
    };
    let one = listed(&format!("rm {TEMPLATE}"));
    assert!(one > 0, "the count sees nothing");
    let many = (0 .. 20).map(|n| format!("mock/crates/x/D{n}.md.tmpl")).collect::<Vec<_>>().join(" ");
    assert_eq!(listed(&format!("rm {many}")), one, "read again for each path");
    let both = format!("rm {many} && cd {} && rm {many}", tree.display());
    assert_eq!(listed(&both), 2 * one, "once for each of the two trees");
    let unknown = format!("cd \"$TREE\" && rm {many}");
    assert_eq!(listed(&unknown), 2 * one, "once for each tree a path may be in");
}

#[test]
fn an_expression_beside_a_path_is_no_path_and_a_name_that_only_holds_the_mock_directorys_is_none() {
    let (repo, tree) = clone_and_tree(TOPIC, TOPIC);
    let t = tree.display();
    // in TOPIC nothing under the crates may be written, so a word taken for a path there is refused
    for command in [
        format!("cd {t}/mock && sed -i s/a/b/ {t}/README.md"),
        format!("cd {t} && rm mockup/crates/x/src/lib.rs"),
        "cd \"$ANYWHERE\" && rm mockup.txt".to_string(),
    ] {
        assert!(!refused(&guard_says(&repo, &command)), "{command}");
    }
    let named = format!("cd {t} && dd if=/dev/null of={TEMPLATE}");
    assert!(refused(&guard_says(&repo, &named)), "the control: a path behind a keyword is one");
}

// --- the gate, the message check and the import check -------------------------------------------

/// A directory of programs put in front of the path, each a shell script.
fn programs(list: &[(&str, &str)]) -> PathBuf {
    let bin = mockspace_manifest::scratch::held();
    for (name, body) in list {
        crate::test_exec::write_executable(&bin.join(name), format!("#!/bin/sh\n{body}\n"));
    }
    bin
}

/// The output of `script` run from `cwd` with `bin` in front of the path.
fn run_with(cwd: &Path, bin: &Path, script: &str, payload: &str) -> String {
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
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), payload.as_bytes()).unwrap();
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
        format!("mkdir -p mock/target/hooks && cp -p {} {VALIDATOR}", ready.display())
    } else {
        "exit 1".to_string()
    };
    let bin = programs(&[("cargo", &body)]);
    run_with(repo, &bin, &rendered(repo, &builtin_mockspace_gate()), &bash_payload(command))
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
    git(&repo, &["config", "core.hooksPath", "/nowhere/mockspace/hooks"]);
    with_validator(&repo);
    for command in commits_in(&tree) {
        let out = gate_says(&repo, false, &command);
        assert!(refused(&out), "{command}: the worktree has no validator: {out}");
        assert!(out.contains(&tree.join(VALIDATOR).display().to_string()), "{command}: {out}");
        assert!(!refused(&gate_says(&repo, true, &command)), "{command}: not repaired");
        assert!(tree.join(VALIDATOR).is_file(), "{command}: repaired somewhere else");
        std::fs::remove_file(tree.join(VALIDATOR)).unwrap();
    }
    // the mirror: a worktree that is whole is not held for its clone, and the clone's own is
    with_validator(&tree);
    std::fs::remove_file(repo.join(VALIDATOR)).unwrap();
    for command in commits_in(&tree) {
        assert!(!refused(&gate_says(&repo, false, &command)), "{command}: held for the clone");
    }
    assert!(refused(&gate_says(&repo, false, "git commit -m x")));
    // two commits in one command, and the second tree is the broken one
    let (t, r) = (tree.display(), repo.display());
    for both in [
        format!("cd {t} && git commit -m x && git -C {r} push"),
        format!("cd {t} && git commit -m \"$(cat <<'EOF'\nfix: a 6\" gap\nEOF\n)\" && git -C {r} push"),
    ] {
        assert!(refused(&gate_says(&repo, false, &both)), "the second tree went unread: {both}");
    }
    // where the directory cannot be told, the clone is the one read
    assert!(refused(&gate_says(&repo, false, "cd \"$TREE\" && git commit -m x")));
}

#[test]
fn a_worktree_whose_branch_has_no_mock_directory_is_not_held_for_a_validator() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    git(&repo, &["config", "core.hooksPath", "/nowhere/mockspace/hooks"]);
    with_validator(&repo);
    for command in commits_in(&tree) {
        assert!(refused(&gate_says(&repo, false, &command)), "the control: {command}");
    }
    std::fs::remove_dir_all(tree.join("mock")).unwrap();
    for command in commits_in(&tree) {
        assert!(!refused(&gate_says(&repo, false, &command)), "{command}");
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
    let out = run_with(repo, &bin, &rendered(repo, &builtin_check_message(&cfg)), &bash_payload(command));
    assert!(!refused(&out), "{command}: {out}");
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
        assert!(text.contains("written in the worktree"), "{command}: {text}");
        assert!(!text.contains("written in the clone"), "{command}: {text}");
    }
    // where the directory cannot be told, the hook's own is read and not nothing
    let text = message_seen(&repo, "cd \"$TREE\" && git commit -F message.txt").1;
    assert!(text.contains("written in the clone"), "a message file went unread: {text}");
    let text = message_seen(&repo, "git commit -F message.txt").1;
    assert!(text.contains("written in the clone"), "the control: {text}");
}

#[test]
fn a_policy_is_never_read_from_another_repository() {
    // Both name this repository beside the commit, which keeps the call in this hook's scope.
    let (repo, _) = clone_and_tree(DOC, DOC);
    let other = repo_with_rounds("other", DOC);
    let command = format!("ls {} && cd {} && git commit -m x", repo.display(), other.display());
    let real = std::fs::canonicalize(&repo).unwrap();
    assert_eq!(message_seen(&repo, &command).0, [real]);
}

#[test]
fn an_import_is_judged_in_the_tree_that_holds_the_file() {
    let (repo, tree) = clone_and_tree(IMPL, IMPL);
    let other = repo_with_rounds("other", IMPL);
    let hook = super::forbidden_hooks_tests::hook_text(&repo);
    let log = mockspace_manifest::scratch::held();
    let bin = programs(&[("mock", &format!("pwd -P > {}/dir\ncat > /dev/null", log.display()))]);
    let asked_in = |file: PathBuf| {
        let out = run_with(&repo, &bin, &hook, &write_payload(&file));
        assert!(!refused(&out), "{out}");
        PathBuf::from(std::fs::read_to_string(log.join("dir")).unwrap().trim_end())
    };
    let real = |p: &Path| std::fs::canonicalize(p).unwrap();
    assert_eq!(asked_in(tree.join("mock/crates/x/src/lib.rs")), real(&tree));
    assert_eq!(asked_in(repo.join("mock/crates/x/src/lib.rs")), real(&repo), "the clone's own");
    assert_eq!(asked_in(other.join("mock/crates/x/src/lib.rs")), real(&repo), "another repository's");
}
