//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the durable gate does where a program it asks fails, and which push the record of kept
//! files holds back.
//!
//! Each row is run against the hook as it was before as well, its text put back by [`before`], so a
//! row whose answer did not change says so and one that did names both.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::*;
use crate::kept_ours::KEPT_OURS_FILE;

/// The shared shell of the record as it was: it dropped the record wherever git gave no yes.
const KEPT_BEFORE: &str = r##"ms_kept="$(git rev-parse --git-path mockspace-kept-ours 2>/dev/null)"
ms_kept_live() {
    [ -f "$ms_kept" ] || return 1
    for s in MERGE_HEAD SQUASH_MSG rebase-merge rebase-apply; do
        [ -e "$(git rev-parse --git-path "$s")" ] && return 0
    done
    rec=$(head -n 1 "$ms_kept")
    if [ "$rec" != "$(git rev-parse HEAD 2>/dev/null)" ] \
        && git merge-base --is-ancestor "$rec" HEAD 2>/dev/null; then
        return 0
    fi
    rm -f "$ms_kept"
    return 1
}
ms_kept_say() { echo "kept" >&2; }
"##;

fn before(hook: &str) -> String {
    let old = hook
        .replace(KEPT_OURS_SHELL, KEPT_BEFORE)
        .replace("if ! ms_only_deletes && ms_kept_live", "if ms_kept_live")
        .replace(
            "ms_unread() {\n",
            "ms_unread() { return 0; }\nms_unread_off() {\n",
        );
    assert_ne!(old, hook);
    old
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repository of two commits with a config, no generated hook, and a record written at `kept`.
struct Clone {
    _tmp: tempfile::TempDir,
    work: PathBuf,
}

impl Clone {
    fn new(config: &str) -> Self {
        let tmp = crate::scratch::tempdir().unwrap();
        let work = tmp.path().join("work");
        std::fs::create_dir_all(work.join("mock")).unwrap();
        git_in(&work, &["init", "-q", "-b", "main"]);
        git_in(&work, &["config", "user.name", "t"]);
        git_in(&work, &["config", "user.email", "t@example.com"]);
        git_in(&work, &["config", "commit.gpgsign", "false"]);
        git_in(&work, &["config", "core.hooksPath", "/nowhere"]);
        std::fs::write(work.join("mockspace.toml"), config).unwrap();
        for text in ["one\n", "two\n"] {
            std::fs::write(work.join("mock/design.md"), text).unwrap();
            git_in(&work, &["add", "mockspace.toml", "mock/design.md"]);
            git_in(&work, &["commit", "-q", "-m", "x"]);
        }
        Clone {
            _tmp: tmp,
            work,
        }
    }

    fn record(&self) -> PathBuf {
        self.work.join(".git").join(KEPT_OURS_FILE)
    }

    /// Writes the record as the driver does, over the commit named.
    fn kept_at(&self, commit: &str) {
        std::fs::write(self.record(), format!("{commit}\ndocs/A.md\n")).unwrap();
    }

    /// The hook `text` run over `refs`, with each of `failing` in front of the path. `cargo` has no
    /// `mock`, so no generated hook can be built.
    fn run(&self, text: &str, refs: &str, failing: &[(&str, &str)]) -> (bool, String) {
        let bin = self.work.parent().unwrap().join("bin");
        let _ = std::fs::remove_dir_all(&bin);
        std::fs::create_dir_all(&bin).unwrap();
        for (name, body) in [("cargo", "exit 0")].iter().chain(failing) {
            crate::exec::write_executable(&bin.join(name), format!("#!/bin/sh\n{body}\n")).unwrap();
        }
        let script = self.work.parent().unwrap().join("hook");
        std::fs::write(&script, text).unwrap();
        let mut child = Command::new("bash")
            .arg(&script)
            .current_dir(&self.work)
            .env(
                "PATH",
                format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
            )
            .env("GIT_CEILING_DIRECTORIES", self.work.parent().unwrap())
            .env_remove("MOCK_ROOT")
            .env_remove("MOCKSPACE_PROBE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = std::io::Write::write_all(&mut child.stdin.take().unwrap(), refs.as_bytes());
        let out = child.wait_with_output().unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    }
}

fn push() -> String {
    durable_hook("pre-push", HOOK_VERSION)
}

/// The real git but for a call whose words hold `call`, which ends with 128.
fn git_failing_at(call: &str) -> String {
    let real = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    format!("case \"$*\" in *'{call}'*) exit 128 ;; esac\nexec {real} \"$@\"")
}

const ONE: &str = "1111111111111111111111111111111111111111";

fn deletion(width: usize) -> String {
    format!("(delete) {} refs/heads/gone {ONE}\n", "0".repeat(width))
}

fn branch(clone: &Clone) -> String {
    let head = git_in(&clone.work, &["rev-parse", "HEAD"]);
    format!("refs/heads/main {head} refs/heads/main {ONE}\n")
}

#[test]
fn the_record_holds_back_a_push_that_publishes_and_none_that_only_deletes() {
    let c = Clone::new("");
    c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD~1"]));
    let work = branch(&c);
    for (what, refs, passes, passed_before) in [
        ("a branch", work.clone(), false, false),
        ("one deletion", deletion(40), true, false),
        (
            "one deletion where ids are SHA-256",
            deletion(64),
            true,
            false,
        ),
        ("two deletions", deletion(40) + &deletion(40), true, false),
        (
            "a deletion and a branch",
            deletion(40) + &work,
            false,
            false,
        ),
        (
            "a branch and a deletion",
            work.clone() + &deletion(40),
            false,
            false,
        ),
        ("no ref line", String::new(), false, false),
    ] {
        let (now, said) = c.run(&push(), &refs, &[]);
        assert_eq!(now, passes, "{what}: {said}");
        assert!(now || said.contains("blocked: pre-push"), "{what}: {said}");
        assert_eq!(
            c.run(&before(&push()), &refs, &[]).0,
            passed_before,
            "{what}, before"
        );
        assert!(c.record().is_file(), "{what}: the record stands");
    }
    // a commit carries what a push publishes, and nothing of it is a deletion
    let commit = durable_hook("pre-commit", HOOK_VERSION);
    assert!(!c.run(&commit, "", &[]).0, "a commit is held back");
}

#[test]
fn a_clone_that_is_not_initialised_still_refuses_a_push_of_deletions() {
    // The refusal over the record is one of two. This is the other, with no record at all.
    let all = Clone::new("uninitialised_blocks = \"all\"\n");
    let staged = Clone::new("");
    std::fs::write(staged.work.join("mock/design.md"), "three\n").unwrap();
    git_in(&staged.work, &["add", "mock/design.md"]);
    for c in [&all, &staged] {
        for text in [push(), before(&push())] {
            let (passes, said) = c.run(&text, &deletion(40), &[]);
            assert!(
                !passes && said.contains("mockspace is not initialised"),
                "{said}"
            );
        }
    }
}

#[test]
fn the_record_is_never_dropped_for_want_of_an_answer() {
    for (call, said_then, passed_before, dropped_before) in [
        ("merge-base", "whether HEAD holds the merge", true, true),
        (
            "cat-file",
            "whether the commit before the merge is there",
            false,
            false,
        ),
        ("rev-parse -q --verify HEAD", "what HEAD is", false, false),
        (
            "rev-parse --git-path mockspace-kept-ours",
            "where their record is",
            true,
            false,
        ),
        (
            "rev-parse --git-path MERGE_HEAD",
            "whether a merge is still going",
            false,
            false,
        ),
    ] {
        let c = Clone::new("");
        c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD~1"]));
        let refs = branch(&c);
        let git = git_failing_at(call);
        let (passes, said) = c.run(&push(), &refs, &[("git", &git)]);
        assert!(!passes && said.contains(said_then), "{call}: {said}");
        assert!(said.contains("blocked: pre-push"), "{call}: {said}");
        assert!(c.record().is_file(), "{call}: the record was dropped");

        let (passes, said) = c.run(&before(&push()), &refs, &[("git", &git)]);
        assert_eq!(passes, passed_before, "{call}, before: {said}");
        assert_eq!(!c.record().is_file(), dropped_before, "{call}, before");
    }
}

#[test]
fn a_record_whose_merge_is_gone_is_dropped_as_before() {
    for text in [push(), before(&push())] {
        // the merge undone to where it began
        let c = Clone::new("");
        c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD"]));
        assert!(c.run(&text, &branch(&c), &[]).0);
        assert!(!c.record().exists(), "at HEAD");
        // a commit on no way to HEAD
        git_in(&c.work, &["switch", "-q", "--orphan", "other"]);
        git_in(&c.work, &["commit", "-q", "--allow-empty", "-m", "y"]);
        let other = git_in(&c.work, &["rev-parse", "HEAD"]);
        git_in(&c.work, &["switch", "-q", "main"]);
        c.kept_at(&other);
        assert!(c.run(&text, &branch(&c), &[]).0);
        assert!(!c.record().exists(), "beside HEAD");
        // a commit that is not in the repository any more
        c.kept_at(ONE);
        assert!(c.run(&text, &branch(&c), &[]).0);
        assert!(!c.record().exists(), "gone");
    }
}

#[test]
fn what_is_not_read_of_the_config_or_the_index_refuses() {
    let all = Clone::new("uninitialised_blocks = \"all\"\n");
    let staged = Clone::new("");
    std::fs::write(staged.work.join("mock/design.md"), "three\n").unwrap();
    git_in(&staged.work, &["add", "mock/design.md"]);
    let diff = git_failing_at("diff --cached");
    for name in ["pre-commit", "pre-push", "commit-msg"] {
        let hook = durable_hook(name, HOOK_VERSION);
        for (c, failing, words) in [
            (&all, ("awk", "exit 127"), "awk does not read"),
            (
                &staged,
                ("git", diff.as_str()),
                "git does not say what is staged",
            ),
        ] {
            let refs = branch(c);
            let (passes, said) = c.run(&hook, &refs, &[failing]);
            assert!(!passes && said.contains(words), "{name}: {said}");
            assert!(said.contains(&format!("blocked: {name}")), "{name}: {said}");
            assert!(
                c.run(&before(&hook), &refs, &[failing]).0,
                "{name}, before: let by"
            );
            // the control: refused before too where nothing fails
            assert!(!c.run(&before(&hook), &refs, &[]).0, "{name}, the control");
        }
    }
}

#[test]
fn a_record_left_on_a_branch_with_no_commit_is_dropped_and_one_cut_short_stands() {
    let c = Clone::new("");
    c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD~1"]));
    git_in(&c.work, &["switch", "-q", "--orphan", "bare"]);
    // the switch takes the tracked config with it, and the gate governs nothing without one
    std::fs::write(c.work.join("mockspace.toml"), "").unwrap();
    let refs = format!("refs/tags/x {ONE} refs/tags/x {ONE}\n");
    for text in [push(), before(&push())] {
        c.kept_at(ONE);
        let (passes, said) = c.run(&text, &refs, &[]);
        assert!(passes, "{said}");
        assert!(!c.record().exists(), "no commit is before anything");
    }
    // where a call that says so fails, nothing has said it
    for asked in [
        "rev-parse -q --verify HEAD",
        "symbolic-ref",
        "show-ref",
        "--git-path refs/heads",
    ] {
        c.kept_at(ONE);
        let (passes, said) = c.run(&push(), &refs, &[("git", &git_failing_at(asked))]);
        assert!(!passes && said.contains("what HEAD is"), "{asked}: {said}");
        assert!(c.record().is_file(), "{asked}: the record was dropped");
    }
    // a branch whose commit cannot be read is not one with none
    let c = Clone::new("");
    c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD~1"]));
    let refs = branch(&c);
    for text in ["", "no commit\n"] {
        std::fs::write(c.work.join(".git/refs/heads/main"), text).unwrap();
        let (passes, said) = c.run(&push(), &refs, &[]);
        assert!(!passes && said.contains("what HEAD is"), "{text:?}: {said}");
        assert!(c.record().is_file(), "{text:?}: the record was dropped");
    }
    // nor is a packed one, which has no file, whichever of the calls that ask where it is fails
    let c = Clone::new("");
    c.kept_at(&git_in(&c.work, &["rev-parse", "HEAD~1"]));
    let refs = branch(&c);
    git_in(&c.work, &["pack-refs", "--all"]);
    assert!(
        !c.work.join(".git/refs/heads/main").exists(),
        "it is packed"
    );
    let (passes, said) = c.run(&push(), &refs, &[]);
    assert!(
        !passes && said.contains("have not been regenerated"),
        "{said}"
    );
    let asked = "rev-parse -q --verify HEAD";
    for ends in ["exit 128", "exit 1", "kill -9 $$"] {
        let git = git_failing_at(asked).replace("exit 128", ends);
        let (passes, said) = c.run(&push(), &refs, &[("git", &git)]);
        assert!(!passes && said.contains("what HEAD is"), "{ends}: {said}");
        assert!(c.record().is_file(), "{ends}: the record was dropped");
    }
    // cut short, it says nothing of its merge: held, with the words that end it
    for text in ["", "\n", "half a rec"] {
        let c = Clone::new("");
        std::fs::write(c.record(), text).unwrap();
        let refs = branch(&c);
        let (passes, said) = c.run(&push(), &refs, &[]);
        assert!(
            !passes && said.contains("Run `cargo mock`"),
            "{text:?}: {said}"
        );
        assert!(c.record().is_file(), "{text:?}");
        assert!(c.run(&push(), &deletion(40), &[]).0, "{text:?}: a deletion");
        assert!(
            c.run(&before(&push()), &refs, &[]).0,
            "{text:?}, before: let by"
        );
    }
}
