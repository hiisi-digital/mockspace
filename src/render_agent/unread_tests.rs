//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A hook that decides refuses a call it cannot read.
//!
//! The sweep takes a call that is refused, counts the programs the hook starts to refuse it, and
//! runs it again once for each of them with that one start failing. The call has to stay refused
//! every time, so a step added later is in it with no change here. Each sweep is run a second time
//! with the change off, `_unread` and the last answer gone, and has to let the call by at least once:
//! a sweep that never bites says nothing.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::super::command_hooks_tests::{programs, run_with};
use super::super::command_tree_tests::{DOC, TOPIC, clone_and_tree};
use super::super::write_guard_phase_tests::{
    bash_payload,
    cfg_at,
    git,
    guard_for,
    passed,
    refused,
    repo_with_rounds,
    write_payload,
};
use super::super::*;

const L: &str = "mock/crates/x/src/lib.rs";
const T: &str = "mock/crates/x/DESIGN.md.tmpl";

/// Every program a deciding hook starts from the path. One that is not here fails
/// `every_program_is_swept`.
const PROGRAMS: &[&str] = &[
    "awk", "cat", "cksum", "cut", "date", "find", "git", "grep", "jq", "mkdir", "mktemp", "mock",
    "rm", "sed", "stat", "tr", "wc",
];

/// How a start fails: the program is not there, it is killed, it says something and gives up.
const FAILURES: &[&str] = &["exit 127", "kill -9 $$", "echo 'fatal: out of memory' >&2; exit 128"];

/// `hook` with the change off: what cannot be read is passed over, and no last answer is given.
fn change_off(hook: &str) -> String {
    let off = hook.replace("trap _unanswered EXIT\n", "").replace(
        "_unread() {\n",
        "_unread() { return 0; }\n_unread_off() {\n",
    );
    assert_ne!(off, hook);
    off
}

/// Stand-ins for the programs that count each start and fail the one of number `at`, of any
/// program. A number is a file that is made only where it is not there, since two of a pipeline
/// start at once.
fn failing_at(at: usize, failure: &str, launcher: Option<&str>) -> (PathBuf, PathBuf) {
    let starts = mockspace_manifest::scratch::held();
    let mut list = Vec::new();
    for name in PROGRAMS {
        let real = match (*name, launcher) {
            ("mock", Some(body)) => body.to_string(),
            ("mock", None) => continue,
            _ => {
                let found = Command::new("sh")
                    .args(["-c", &format!("command -v {name}")])
                    .output()
                    .unwrap();
                let path = String::from_utf8(found.stdout).unwrap();
                assert!(!path.trim().is_empty(), "{name} is not on this machine");
                format!("exec {} \"$@\"", path.trim())
            },
        };
        list.push((
            *name,
            format!(
                "set -C; i=1; while ! echo {name} > {}/$i; do i=$((i + 1)); done 2>/dev/null; set +C\nif [ $i -eq {at} ]; then {failure}; fi\n{real}",
                starts.display()
            ),
        ));
    }
    let list: Vec<(&str, &str)> = list.iter().map(|(n, b)| (*n, b.as_str())).collect();
    (programs(&list), starts)
}

/// Which program the start of number `at` was.
fn started(starts: &Path, at: usize) -> String {
    std::fs::read_to_string(starts.join(at.to_string())).unwrap_or_default()
}

/// The answers of `hook` to `payload` that are no refusal, over every start and every failure.
fn let_by(repo: &Path, hook: &str, payload: &str, launcher: Option<&str>) -> Vec<String> {
    let (bin, starts) = failing_at(0, "exit 0", launcher);
    let whole = run_with(repo, &bin, hook, payload);
    assert!(
        refused(&whole),
        "the control, with nothing failing: {whole}"
    );
    let count = std::fs::read_dir(&starts).unwrap().count();
    assert!(count > 0, "no program was started");
    let runs: Vec<(usize, &str)> = (1 ..= count)
        .flat_map(|at| FAILURES.iter().map(move |f| (at, *f)))
        .collect();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0 .. threads {
            s.spawn(|| {
                while let Some((at, failure)) =
                    runs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let (bin, starts) = failing_at(*at, failure, launcher);
                    let out = run_with(repo, &bin, hook, payload);
                    if !refused(&out) || serde_json::from_str::<serde_json::Value>(&out).is_err() {
                        let name = started(&starts, *at);
                        bad.lock()
                            .unwrap()
                            .push(format!("start {at}, {}, {failure}: {out}", name.trim()));
                    }
                }
            });
        }
    });
    let mut bad = bad.into_inner().unwrap();
    bad.sort();
    bad
}

/// A refused call stays refused whichever start fails, and does not where the change is off.
fn stays_refused(repo: &Path, hook: &str, payload: &str, launcher: Option<&str>) {
    let bad = let_by(repo, hook, payload, launcher);
    assert!(
        bad.is_empty(),
        "let by, or answered in no JSON, for {payload}: {bad:#?}"
    );
    let before = let_by(repo, &change_off(hook), payload, launcher);
    assert!(
        !before.is_empty(),
        "nothing is let by with the change off, so the sweep shows nothing: {payload}"
    );
}

fn edit_payload(path: &Path, old: &str, new: &str) -> String {
    serde_json::json!({
        "tool_name": "Edit",
        "tool_input": { "file_path": path.display().to_string(), "old_string": old, "new_string": new }
    })
    .to_string()
}

// --- the write guard, step by step --------------------------------------------------------------

#[test]
fn a_write_the_phase_refuses_stays_refused_whatever_fails() {
    let repo = repo_with_rounds("r", TOPIC);
    let hook = guard_for(&repo);
    stays_refused(&repo, &hook, &write_payload(&repo.join(T)), None);
}

#[test]
fn a_command_that_writes_stays_refused_whatever_fails() {
    let repo = repo_with_rounds("r", TOPIC);
    let hook = guard_for(&repo);
    for command in [
        format!("tee {T}"),
        "cd mock/crates && cp /etc/hostname x".to_string(),
        format!("cat > /tmp/zz/s.sh <<'EOF'\nrm {L}\nEOF\nbash /tmp/zz/s.sh"),
    ] {
        stays_refused(&repo, &hook, &bash_payload(&command), None);
    }
}

#[test]
fn a_write_where_only_the_shell_knows_the_tree_stays_refused_whatever_fails() {
    let (repo, _) = clone_and_tree(DOC, TOPIC);
    let hook = guard_for(&repo);
    stays_refused(
        &repo,
        &hook,
        &bash_payload(&format!("tee \"$W/{T}\"")),
        None,
    );
}

#[test]
fn a_committed_topic_stays_frozen_whatever_fails() {
    let repo = repo_with_rounds("r", TOPIC);
    let hook = guard_for(&repo);
    let topic = repo.join("mock/design_rounds").join(TOPIC[0]);
    stays_refused(&repo, &hook, &edit_payload(&topic, "round", "square"), None);
}

#[test]
fn a_second_changelist_stays_refused_whatever_fails() {
    let repo = repo_with_rounds("r", TOPIC);
    let rounds = repo.join("mock/design_rounds");
    // in the working tree alone, where the phase does not see it
    std::fs::write(rounds.join("202609062237_changelist.doc.md"), "# one\n").unwrap();
    let hook = guard_for(&repo);
    let second = rounds.join("202609062238_changelist.doc.md");
    stays_refused(&repo, &hook, &write_payload(&second), None);
}

#[test]
fn a_file_head_holds_stays_kept_whatever_fails() {
    // Taken off the index it is listed as untracked, and only HEAD says that it is the branch's.
    let repo = repo_with_rounds("r", TOPIC);
    git(&repo, &["rm", "-q", "--cached", T]);
    let hook = guard_for(&repo);
    stays_refused(&repo, &hook, &bash_payload(&format!("rm {T}")), None);
}

#[test]
fn a_source_file_the_lint_refuses_stays_refused_whatever_fails() {
    // the launcher passes an empty text, as the lint does, and refuses one that holds an item
    let repo = repo_with_rounds("r", DOC);
    let hook = guard_for(&repo);
    let launcher = "text=$(/bin/cat); case \"$text\" in *struct*) echo no; exit 1 ;; esac";
    let payload = serde_json::json!({
        "tool_name": "Write",
        "tool_input": { "file_path": repo.join(L).display().to_string(), "content": "struct A;\n" }
    })
    .to_string();
    stays_refused(&repo, &hook, &payload, Some(launcher));
}

#[test]
fn an_edit_that_cannot_be_written_out_is_refused() {
    // a place that takes no file, as a full disk does
    let repo = repo_with_rounds("r", DOC);
    let nowhere = repo.join("nowhere");
    let bin = programs(&[("mktemp", &format!("echo {}", nowhere.display())), ("mock", "exit 0")]);
    let payload = write_payload(&repo.join(L));
    let hook = guard_for(&repo);
    let out = run_with(&repo, &bin, &hook, &payload);
    assert!(refused(&out) && out.contains("written to a file"), "{out}");
    std::fs::create_dir(&nowhere).unwrap();
    let out = run_with(&repo, &bin, &hook, &payload);
    assert!(passed(&out), "the control, a place that takes one: {out}");
}

// --- the other hooks that decide ----------------------------------------------------------------

fn rendered(repo: &Path, raw: &str) -> String {
    raw.replace("{{HOOK_HELPERS}}", CLAUDE_HOOK_HELPERS)
        .replace("{{REPO_ROOT}}", &repo.display().to_string())
}

#[test]
fn a_commit_past_a_broken_gate_stays_refused_whatever_fails() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let gate = rendered(&repo, &builtin_mockspace_gate());
    // cargo repairs nothing, and the worktree the commit is made in has no validator
    let command = format!("cd {} && git commit -m x", tree.display());
    stays_refused(&repo, &gate, &bash_payload(&command), None);
}

#[test]
fn a_message_the_policy_refuses_stays_refused_whatever_fails() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    std::fs::write(tree.join("m.txt"), "refused words\n").unwrap();
    let check = rendered(&repo, &builtin_check_message(&cfg_at(&repo)));
    let launcher = "text=$(/bin/cat); case \"$text\" in *'refused words'*) echo no; exit 1 ;; esac";
    let command = format!("cd {} && git commit -F m.txt", tree.display());
    stays_refused(&repo, &check, &bash_payload(&command), Some(launcher));
    let payload = serde_json::json!({
        "tool_name": "mcp__forge__CREATE_PR",
        "tool_input": { "body": "refused words", "cwd": repo.display().to_string() }
    })
    .to_string();
    stays_refused(&repo, &check, &payload, Some(launcher));
}

#[test]
fn an_import_the_lint_refuses_stays_refused_whatever_fails() {
    let (repo, tree) = clone_and_tree(DOC, DOC);
    let hook = super::super::forbidden_hooks_tests::hook_text(&repo);
    let launcher = "text=$(/bin/cat); case \"$text\" in *std*) echo no; exit 1 ;; esac";
    let payload = serde_json::json!({
        "tool_name": "Write",
        "tool_input": { "file_path": tree.join(L).display().to_string(), "content": "use std::fs;\n" }
    })
    .to_string();
    stays_refused(&repo, &hook, &payload, Some(launcher));
}

/// Every hook that decides, by name.
fn deciding(repo: &Path) -> Vec<(&'static str, String)> {
    vec![
        ("write guard", guard_for(repo)),
        ("commit gate", rendered(repo, &builtin_mockspace_gate())),
        (
            "message check",
            rendered(repo, &builtin_check_message(&cfg_at(repo))),
        ),
        (
            "import check",
            super::super::forbidden_hooks_tests::hook_text(repo),
        ),
    ]
}

#[test]
fn a_call_with_no_input_is_refused_and_so_is_one_that_is_no_json() {
    let repo = repo_with_rounds("r", DOC);
    for (name, hook) in deciding(&repo) {
        for input in ["", "\n", "{\"tool_name\": \"Bash\", \"x.rs\""] {
            let out = run_with(&repo, &programs(&[]), &hook, input);
            assert!(refused(&out), "{name}, {input:?}: {out}");
            assert!(out.contains(name), "the refusal names the hook: {out}");
        }
    }
}

#[test]
fn a_refusal_says_what_could_not_be_read() {
    let (repo, _) = clone_and_tree(DOC, TOPIC);
    let hook = guard_for(&repo);
    let command = bash_payload(&format!("tee \"$W/{T}\""));
    for (program, body, says) in [
        ("jq", "exit 127", "jq does not read the path in it"),
        ("awk", "exit 127", "awk does not read"),
        (
            "git",
            "case \"$*\" in *'worktree list'*) exit 128 ;; esac; exec /usr/bin/env -i PATH=/usr/local/bin:/usr/bin:/bin HOME=$HOME git \"$@\"",
            "git does not list the working trees",
        ),
        (
            "git",
            "case \"$*\" in *ls-files*) exit 128 ;; esac; exec /usr/bin/env -i PATH=/usr/local/bin:/usr/bin:/bin HOME=$HOME git \"$@\"",
            "git does not list the files of the rounds",
        ),
        ("grep", "exit 2", "grep does not run"),
    ] {
        let out = run_with(&repo, &programs(&[(program, body)]), &hook, &command);
        assert!(refused(&out) && out.contains(says), "{program}: {out}");
        assert!(!out.contains("unread "), "the mark is left in: {out}");
    }
}

#[test]
fn a_machine_that_starts_no_process_refuses_the_call() {
    // A limit of one process for a user that runs nothing else. A user that is root has none.
    let repo = repo_with_rounds("r", DOC);
    let root = Command::new("id").arg("-u").output().unwrap().stdout == b"0\n";
    let dir = mockspace_manifest::scratch::held();
    let says = |name: &str, text: &str| {
        let file = dir.join(format!("{name}.sh"));
        std::fs::write(&file, text).unwrap();
        // Handed over open, since the other user cannot reach the scratch directory.
        let text = std::fs::File::open(&file).unwrap();
        let run = "ulimit -u 1; exec bash";
        let mut command = if root {
            let mut c = Command::new("setpriv");
            c.args(["--reuid=65534", "--regid=65534", "--clear-groups", "bash", "-c", run]);
            c
        } else {
            let mut c = Command::new("bash");
            c.args(["-c", run]);
            c
        };
        let out = command
            .current_dir("/")
            .stdin(text)
            .stderr(Stdio::null())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    // bash tries for some seconds before it gives up, so they wait together
    std::thread::scope(|s| {
        for (name, hook) in deciding(&repo) {
            let says = &says;
            let off = change_off(&hook);
            s.spawn(move || {
                let out = says(name, &hook);
                assert!(refused(&out), "{name}: {out}");
                assert!(
                    serde_json::from_str::<serde_json::Value>(&out).is_ok(),
                    "{name}: {out}"
                );
            });
            s.spawn(move || {
                assert_eq!(
                    says(&format!("{name}, off"), &off),
                    "",
                    "{name}, with the change off"
                );
            });
        }
    });
}

// --- a text longer than a pipe ------------------------------------------------------------------

/// Lines enough that a pipe does not hold them, after `first`.
fn long(first: &str) -> String {
    let mut text = format!("{first}\n");
    for i in 0 .. 6000 {
        text.push_str(&format!("echo a line that says nothing, {i}\n"));
    }
    text
}

/// `hook` with the reader of a text put back to one that leaves at the first match.
fn leaves_early(hook: &str) -> String {
    let off = hook.replace(
        "_matches() {\n",
        "_matches() { local t=$1; shift; printf '%s\\n' \"$t\" | grep -q \"$@\"; }\n_matches_off() {\n",
    );
    assert_ne!(off, hook);
    off
}

#[test]
fn a_long_command_is_refused_as_its_first_lines_are() {
    let repo = repo_with_rounds("r", TOPIC);
    let hook = guard_for(&repo);
    let first = format!("rm -f /tmp/zz/x\necho {L}");
    let none = programs(&[]);
    for command in [first.clone(), long(&first)] {
        let out = run_with(&repo, &none, &hook, &bash_payload(&command));
        assert!(refused(&out), "{} bytes: {out}", command.len());
    }
    let out = run_with(
        &repo,
        &none,
        &leaves_early(&hook),
        &bash_payload(&long(&first)),
    );
    assert!(
        passed(&out),
        "the control, a reader that leaves early: {out}"
    );
}

#[test]
fn a_long_pull_request_is_checked_and_a_long_refusal_of_the_projects_guard_holds() {
    let repo = repo_with_rounds("r", DOC);
    let launcher = programs(&[("mock", "/bin/cat > /dev/null; echo no; exit 1")]);
    let check = rendered(&repo, &builtin_check_message(&cfg_at(&repo)));
    let command = long("gh pr create --body \"$(cat <<'EOF'") + "EOF\n)\"";
    let out = run_with(&repo, &launcher, &check, &bash_payload(&command));
    assert!(refused(&out), "{out}");
    let out = run_with(
        &repo,
        &launcher,
        &leaves_early(&check),
        &bash_payload(&command),
    );
    assert!(
        passed(&out),
        "the control, a reader that leaves early: {out}"
    );

    let mut cfg = cfg_at(&repo);
    cfg.agent.message_guard = Some("guard.sh".to_string());
    crate::test_exec::write_executable(
        &repo.join("guard.sh"),
        "#!/bin/sh\ncat > /dev/null\necho '{\"permissionDecision\": \"deny\", \"permissionDecisionReason\": \"the guard says no\"'\ni=0; while [ $i -lt 9000 ]; do echo '                '; i=$((i + 1)); done\necho '}'\n",
    );
    let check = rendered(&repo, &builtin_check_message(&cfg));
    let out = run_with(&repo, &launcher, &check, &bash_payload("ls"));
    assert!(refused(&out) && out.contains("the guard says no"), "{out}");
    let out = run_with(&repo, &launcher, &leaves_early(&check), &bash_payload("ls"));
    assert!(
        passed(&out),
        "the control, a reader that leaves early: {out}"
    );
}

// --- what a file would be needed for --------------------------------------------------------------

#[test]
fn no_loop_over_what_is_judged_reads_from_a_file() {
    // A here-string is a file to an older shell and to a long text. Where it cannot be written the
    // loop does not run, and what is after it lets the call by.
    let repo = repo_with_rounds("r", DOC);
    for (name, hook) in deciding(&repo) {
        let loops: Vec<&str> = hook
            .lines()
            .filter(|l| l.trim_start().starts_with("done <<<"))
            .collect();
        assert!(loops.is_empty(), "{name}: {loops:#?}");
    }
}

/// `hook` with a note of each program it starts that is not on the path, whatever it does with what
/// is said of it. A bash older than 4 takes no note.
fn noting(hook: &str, missing: &Path) -> String {
    let handler = format!(
        "command_not_found_handle() {{ printf '%s\\n' \"$1\" >> '{}'; return 127; }}\n",
        missing.display()
    );
    let (first, rest) = hook.split_once('\n').unwrap();
    format!("{first}\n{handler}{rest}")
}

#[test]
fn every_program_is_swept() {
    // The stand-ins are the only programs on the path, so one that is not among them is noted.
    let (repo, tree) = clone_and_tree(DOC, DOC);
    std::fs::write(repo.join("mock/crates/x/stray.rs"), "// stray\n").unwrap();
    let (bin, _) = failing_at(0, "exit 0", Some("exit 0"));
    let t = tree.display();
    let payloads = [
        write_payload(&repo.join(T)),
        write_payload(&repo.join(L)),
        write_payload(&repo.join("mock/design_rounds/202609062238_changelist.doc.md")),
        edit_payload(&repo.join("mock/design_rounds").join(DOC[0]), "a", "b"),
        bash_payload("rm mock/crates/x/stray.rs"),
        bash_payload(&format!("git rm --cached {T}")),
        bash_payload(&format!("cd {t} && tee \"$W/{T}\" && rm {T}")),
        bash_payload(&format!("cat > /tmp/zz/s.sh <<'EOF'\nrm {L}\nEOF")),
        bash_payload(&format!("cd {t} && git commit -F m.txt")),
        bash_payload("gh api repos/a/b/issues -f body=x"),
    ];
    let missing = mockspace_manifest::scratch::held().join("missing");
    let run = |hook: &str, payload: &str| {
        let file = mockspace_manifest::scratch::held().join("hook.sh");
        std::fs::write(&file, noting(hook, &missing)).unwrap();
        let bash = Command::new("sh")
            .args(["-c", "command -v bash"])
            .output()
            .unwrap();
        let mut child = Command::new(String::from_utf8(bash.stdout).unwrap().trim())
            .arg(&file)
            .current_dir(&repo)
            .env("PATH", &bin)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), payload.as_bytes()).unwrap();
        child.wait().unwrap();
        std::fs::read_to_string(&missing).unwrap_or_default()
    };
    for (name, hook) in deciding(&repo) {
        // the commit gate repairs with cargo, which decides nothing until the gate is read again
        let noted: Vec<String> = payloads.iter().map(|p| run(&hook, p)).collect();
        let last = noted.last().unwrap();
        let unswept: Vec<&str> = last.lines().filter(|p| *p != "cargo").collect();
        assert!(
            unswept.is_empty(),
            "{name} starts {unswept:?}, which no sweep fails"
        );
    }
    // the control: one more program, its words thrown away
    let more =
        guard_for(&repo).replace("REPO_ROOT=\"\"\n", "REPO_ROOT=\"\"\nno-such 2>/dev/null\n");
    let noted = run(&more, &payloads[0]);
    assert!(
        noted.contains("no-such") || old_bash(),
        "nothing is noted: {noted}"
    );
}

/// Whether the bash of this machine is one that takes no note of a program that is missing.
fn old_bash() -> bool {
    let out = Command::new("bash")
        .args(["-c", "echo ${BASH_VERSINFO[0]}"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .unwrap()
        < 4
}

#[test]
fn a_shell_that_awk_cannot_start_is_no_answer() {
    // awk starts /bin/sh, which no stand-in reaches, so what it is given to run ends as a shell does
    // that was not started. A copy into a directory, and a move into one, ask whether it is there. In
    // DOC a source file is refused there and the directory alone is not.
    let repo = repo_with_rounds("r", DOC);
    std::fs::create_dir_all(repo.join("mock/crates/x/src")).unwrap();
    let hook = guard_for(&repo);
    let none = programs(&[]);
    let gone = |hook: &str, end: &str| hook.replace("system(\"[ ", &format!("system(\"{end}; [ "));
    let unchecked = |hook: &str| hook.replace("(said != 0 && said != 1)", "(0)");
    let into = "cp /tmp/zz/lib.rs mock/crates/x/src";
    let through = "cd mock/crates/x/src/none && cat > ../lib.rs";
    for end in ["exit 127", "exit 126", "kill -9 $$"] {
        for command in [into, through] {
            let payload = bash_payload(command);
            let out = run_with(&repo, &none, &gone(&hook, end), &payload);
            assert!(
                refused(&out) && out.contains("awk does not read"),
                "{command}, {end}: {out}"
            );
        }
        let out = run_with(
            &repo,
            &none,
            &unchecked(&gone(&hook, end)),
            &bash_payload(into),
        );
        assert!(passed(&out), "the control, its end unread: {end}: {out}");
    }
    assert_ne!(gone(&hook, "exit 1"), hook);
    assert_ne!(unchecked(&hook), hook);
}

// --- what is no failure ---------------------------------------------------------------------------

#[test]
fn a_repository_with_no_commit_is_read() {
    let repo = mockspace_manifest::scratch::held();
    git(&repo, &["init", "-q", "-b", "main"]);
    let rounds = repo.join("mock/design_rounds");
    std::fs::create_dir_all(&rounds).unwrap();
    let topic = rounds.join(TOPIC[0]);
    std::fs::write(&topic, "# a round file\n").unwrap();
    git(&repo, &["add", "-A"]);
    let none = programs(&[]);
    let hook = guard_for(&repo);
    // in the index and in no commit, so it is written as any other
    let out = run_with(&repo, &none, &hook, &write_payload(&topic));
    assert!(passed(&out), "{out}");
    let source = write_payload(&repo.join(T));
    assert!(
        refused(&run_with(&repo, &none, &hook, &source)),
        "the control"
    );
}

#[test]
fn an_untracked_file_is_still_removed_in_any_phase() {
    let repo = repo_with_rounds("r", TOPIC);
    std::fs::create_dir_all(repo.join(L).parent().unwrap()).unwrap();
    std::fs::write(repo.join(L), "// stray\n").unwrap();
    let hook = guard_for(&repo);
    let none = programs(&[]);
    let out = run_with(&repo, &none, &hook, &bash_payload(&format!("rm {L}")));
    assert!(passed(&out), "{out}");
    let out = run_with(&repo, &none, &hook, &bash_payload(&format!("rm {T}")));
    assert!(refused(&out), "the control, a tracked one: {out}");
}

#[test]
fn a_message_file_that_is_not_there_yet_is_not_one_that_is_unread() {
    let repo = repo_with_rounds("r", DOC);
    let check = rendered(&repo, &builtin_check_message(&cfg_at(&repo)));
    let launcher = programs(&[("mock", "/bin/cat > /dev/null")]);
    let command = "echo x > /tmp/zz-not-there && git commit -F /tmp/zz-not-there";
    let out = run_with(&repo, &launcher, &check, &bash_payload(command));
    assert!(passed(&out), "{out}");
}

#[test]
fn a_directory_in_no_repository_is_an_answer() {
    // The call starts outside every repository and names a file of this one.
    let repo = repo_with_rounds("r", TOPIC);
    let outside = mockspace_manifest::scratch::held();
    let hook = guard_for(&repo);
    let none = programs(&[]);
    let file = |at: &str| repo.join(at).display().to_string();
    let round = file("mock/design_rounds/202609070101_topic.new.md");
    let out = run_with(
        &outside,
        &none,
        &hook,
        &bash_payload(&format!("tee {round}")),
    );
    assert!(passed(&out), "{out}");
    let out = run_with(
        &outside,
        &none,
        &hook,
        &bash_payload(&format!("tee {}", file(T))),
    );
    assert!(refused(&out), "the control: {out}");
}

#[test]
fn a_topic_whose_head_cannot_be_read_is_not_one_no_commit_holds() {
    let branch = |git: &Path| git.join("refs/heads/main");
    type Damage<'a> = &'a dyn Fn(&Path);
    let ways: [(&str, Damage, &str); 7] = [
        ("whole", &|_| {}, "FROZEN"),
        (
            "an empty branch",
            &|g| std::fs::write(branch(g), "").unwrap(),
            "HEAD is",
        ),
        (
            "a branch of no commit",
            &|g| std::fs::write(branch(g), "no commit\n").unwrap(),
            "HEAD is",
        ),
        (
            "a branch that is a link to nothing",
            &|g| {
                std::fs::remove_file(branch(g)).unwrap();
                std::os::unix::fs::symlink("nowhere", branch(g)).unwrap();
            },
            "HEAD is",
        ),
        (
            "a packed branch, the pack cut short",
            &|g| {
                git(g.parent().unwrap(), &["pack-refs", "--all"]);
                std::fs::write(g.join("packed-refs"), "").unwrap();
            },
            "HEAD is",
        ),
        (
            "an empty HEAD",
            &|g| std::fs::write(g.join("HEAD"), "").unwrap(),
            "which repository",
        ),
        (
            "a HEAD of nothing",
            &|g| std::fs::write(g.join("HEAD"), "nothing\n").unwrap(),
            "which repository",
        ),
    ];
    for (what, damage, says) in ways {
        let repo = repo_with_rounds("r", TOPIC);
        damage(&repo.join(".git"));
        let topic = repo.join("mock/design_rounds").join(TOPIC[0]);
        let out = run_with(
            &repo,
            &programs(&[]),
            &guard_for(&repo),
            &write_payload(&topic),
        );
        assert!(refused(&out) && out.contains(says), "{what}: {out}");
    }
    // one inside another repository, which git answers with where the inner one is damaged
    let outer = mockspace_manifest::scratch::held();
    git(&outer, &["init", "-q", "-b", "main"]);
    let inner = outer.join("inner");
    std::fs::rename(repo_with_rounds("r", TOPIC), &inner).unwrap();
    let topic = write_payload(&inner.join("mock/design_rounds").join(TOPIC[0]));
    let says = || run_with(&inner, &programs(&[]), &guard_for(&inner), &topic);
    assert!(says().contains("FROZEN"), "{}", says());
    std::fs::write(inner.join(".git/HEAD"), "nothing\n").unwrap();
    let out = says();
    assert!(refused(&out) && out.contains("passes over"), "{out}");
}

#[test]
fn a_place_is_in_the_repository_git_says_and_in_none_where_nothing_is_passed_over() {
    let topic = |root: &Path| write_payload(&root.join("mock/design_rounds").join(TOPIC[0]));
    let says = |root: &Path| run_with(root, &programs(&[]), &guard_for(root), &topic(root));
    // one whose git directory stands elsewhere, as a submodule's does, inside another repository
    let outer = mockspace_manifest::scratch::held();
    git(&outer, &["init", "-q", "-b", "main"]);
    let inner = outer.join("inner");
    std::fs::rename(repo_with_rounds("r", TOPIC), &inner).unwrap();
    let apart = outer.join(".git/modules-inner");
    std::fs::rename(inner.join(".git"), &apart).unwrap();
    std::fs::write(inner.join(".git"), format!("gitdir: {}\n", apart.display())).unwrap();
    let out = says(&inner);
    assert!(refused(&out) && out.contains("FROZEN"), "{out}");
    // a linked worktree is one of its own, and none that can be read once its clone is gone
    let (repo, tree) = clone_and_tree(TOPIC, TOPIC);
    let out = says(&tree);
    assert!(refused(&out) && out.contains("FROZEN"), "{out}");
    std::fs::rename(&repo, repo.with_extension("gone")).unwrap();
    let out = says(&tree);
    assert!(refused(&out) && out.contains("which repository"), "{out}");
    std::fs::rename(repo.with_extension("gone"), &repo).unwrap();
    // an empty `.git` on the way is no repository, and the one around it is read
    std::fs::create_dir_all(repo.join("mock/crates/x/src/.git")).unwrap();
    let hook = guard_for(&repo);
    let out = run_with(&repo, &programs(&[]), &hook, &write_payload(&repo.join(L)));
    assert!(refused(&out) && out.contains("not in IMPL phase"), "{out}");
    // nor does one in a directory that is in no repository make it one
    let outside = mockspace_manifest::scratch::held();
    std::fs::create_dir(outside.join(".git")).unwrap();
    let round = repo.join("mock/design_rounds/202609070101_topic.new.md");
    let command = bash_payload(&format!("tee {}", round.display()));
    let out = run_with(&outside, &programs(&[]), &hook, &command);
    assert!(passed(&out), "{out}");
}

/// What the write guard says to a file tool about `file`, handed over as it is spelled.
fn file_says(repo: &Path, file: &str) -> String {
    let payload = write_payload(Path::new("x")).replace("\"x\"", &format!("\"{file}\""));
    run_with(repo, &programs(&[]), &guard_for(repo), &payload)
}

#[test]
fn a_path_is_judged_as_the_path_it_is_however_it_is_spelled() {
    let repo = repo_with_rounds("r", TOPIC);
    let root = repo.display().to_string();
    let (above, name) = root.rsplit_once('/').unwrap();
    let doubled = format!("{above}//{name}");
    let up = format!("{root}/../{name}");
    let topic = format!("design_rounds/{}", TOPIC[0]);
    for (file, says) in [
        // the refusal is the one of a committed topic, so git was asked about the path itself
        (format!("{root}/mock/design_rounds//{}", TOPIC[0]), "FROZEN"),
        (format!("{root}/mock/./{topic}"), "FROZEN"),
        (format!("{root}/mock//{topic}"), "FROZEN"),
        (format!("{root}/mock/.//{topic}"), "FROZEN"),
        (format!("{root}/mock/././/./{topic}"), "FROZEN"),
        (
            format!("{root}/mock/design_rounds/.//./{}", TOPIC[0]),
            "FROZEN",
        ),
        (format!("{root}//mock/{topic}"), "FROZEN"),
        (format!("{doubled}/mock/{topic}"), "FROZEN"),
        (format!("{root}/mock/agent/../{topic}"), "FROZEN"),
        (format!("{up}/mock/{topic}"), "FROZEN"),
        (format!("/..{root}/mock/{topic}"), "FROZEN"),
        (format!("/../..{root}/mock/{topic}"), "FROZEN"),
        // a source file and a template, which the phase refuses
        (format!("{root}/mock//crates/x/src/lib.rs"), "IMPL"),
        (format!("{root}/mock/agent/../crates/x/src/lib.rs"), "IMPL"),
        (format!("{root}/mock/x/y/../../crates/x/src/lib.rs"), "IMPL"),
        (format!("{root}/mock//crates/x/DESIGN.md.tmpl"), "DOC"),
        // a file of a closed round
        (
            format!("{root}/mock/design_rounds//202609010101/a.md"),
            "round-archive",
        ),
        // and refused by the spelling alone, where the steps lead out of the crate
        (format!("{root}/mock/crates/x/../../notes.md"), "DOC"),
    ] {
        let out = file_says(&repo, &file);
        assert!(refused(&out) && out.contains(says), "{file}: {out}");
    }
    // the controls: a template of the agent's, however it is spelled, and what is out of the repository
    for file in [
        format!("{root}/mock//agent/a.md"),
        format!("{root}/mock/x/../agent/a.md"),
        format!("{above}/elsewhere/mock//crates/x/src/lib.rs"),
    ] {
        let out = file_says(&repo, &file);
        assert!(passed(&out), "{file}: {out}");
    }
}

#[test]
fn a_copilot_call_with_no_arguments_is_read_and_one_that_is_no_json_is_not() {
    let repo = repo_with_rounds("r", TOPIC);
    let hook = builtin_write_guard(&cfg_at(&repo))
        .replace("{{HOOK_HELPERS}}", COPILOT_HOOK_HELPERS)
        .replace("{{REPO_ROOT}}", &repo.display().to_string());
    let none = programs(&[]);
    let says = |args: serde_json::Value| {
        let payload = serde_json::json!({ "toolName": "bash", "toolArgs": args }).to_string();
        run_with(&repo, &none, &hook, &payload)
    };
    let writes = serde_json::json!({ "command": format!("tee {T}") });
    assert!(refused(&says(writes.clone())), "an object");
    assert!(refused(&says(writes.to_string().into())), "a string of one");
    // where this host's call is let by the hook prints nothing
    assert_eq!(says(serde_json::json!({ "command": "ls" })), "");
    assert_eq!(says("".into()), "", "no arguments");
    assert!(refused(&says("{\"command\": \"tee".into())), "cut short");
}
