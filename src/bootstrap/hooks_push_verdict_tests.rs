//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the pre-push hook answers a push with, as its exit status, with the record of generated
//! files kept from one side of a merge standing and without it.
//!
//! The table holds the answer the hook gave before it read the refs ahead of that record, beside
//! the one it gives now, so a push it used to refuse and lets by is named here or fails the test.

use mockspace_manifest::kept_ours::KEPT_OURS_FILE;

use super::hooks_src_dirs_branch_tests::Pushed;
use super::hooks_src_dirs_tests::{CONSOLE_SRC, KASKI, run_status};
use super::*;

/// The exit status of the hook, and the lint call it made or nothing.
type Answer = (i32, &'static str);

const NO_LINT: Answer = (0, "");
const REFUSED: Answer = (1, "");
const CRATE: Answer = (0, "mock --lint-only --strict --scope console-core");
const FULL: Answer = (0, "mock --lint-only --strict");

struct Push {
    what:        &'static str,
    lines:       Vec<String>,
    /// With no record standing, before and now.
    plain:       Answer,
    /// With the record standing, before the refs were read ahead of it.
    kept_before: Answer,
    /// With the record standing, now.
    kept:        Answer,
}

fn pushes() -> Vec<Push> {
    let zeros = |width: usize| "0".repeat(width);
    let gone = |width: usize| format!("(delete) {} refs/heads/gone {{base}}", zeros(width));
    let unfetched = "1".repeat(40);
    let work = "refs/heads/m {head} refs/heads/m {base}".to_string();
    let deletes = |what, lines| {
        Push {
            what,
            lines,
            plain: NO_LINT,
            kept_before: REFUSED,
            kept: NO_LINT,
        }
    };
    let refused = |what, lines, plain| {
        Push {
            what,
            lines,
            plain,
            kept_before: REFUSED,
            kept: REFUSED,
        }
    };
    vec![
        deletes("one deleted ref", vec![gone(40)]),
        deletes("one deleted ref where ids are SHA-256", vec![gone(64)]),
        deletes("two deleted refs", vec![gone(40), gone(40)]),
        deletes("a deleted ref at a tip never fetched", vec![format!(
            "(delete) {} refs/tags/old {unfetched}",
            zeros(40)
        )]),
        deletes("a deleted ref beside a blank line", vec![
            String::new(),
            gone(40),
        ]),
        refused("a branch", vec![work.clone()], CRATE),
        refused(
            "a deleted ref before a branch",
            vec![gone(40), work.clone()],
            CRATE,
        ),
        refused("a deleted ref after a branch", vec![work, gone(40)], CRATE),
        refused(
            "a new branch",
            vec![format!("refs/heads/m {{head}} refs/heads/m {}", zeros(40))],
            FULL,
        ),
        refused(
            "a new branch before a deleted ref",
            vec![format!("refs/heads/m {{head}} refs/heads/m {}", zeros(40)), gone(40)],
            FULL,
        ),
        refused(
            "a branch at a tip never fetched",
            vec![format!("refs/heads/m {{head}} refs/heads/m {unfetched}")],
            FULL,
        ),
        refused("no ref line", vec![], FULL),
        refused("a blank line", vec![String::new()], FULL),
        refused(
            "a line that names no id",
            vec!["refs/heads/m".to_string()],
            FULL,
        ),
    ]
}

/// The answer to `push`, and what the hook printed.
fn answer(push: &Push, record_stands: bool) -> ((i32, String), String) {
    let repo = Pushed::of(&[(CONSOLE_SRC, "fn x() {}\n")]);
    let root = repo.tmp.path();
    let record = root.join(".git").join(KEPT_OURS_FILE);
    if record_stands {
        std::fs::write(&record, format!("{}\nmock/generated/a.md\n", repo.base)).unwrap();
    }
    let lines: Vec<&str> = push.lines.iter().map(String::as_str).collect();
    let (code, out, calls) = run_status(
        &gen_pre_push("mock", &HookLayout::of(KASKI), &root.join("no-user-hook")),
        root,
        &repo.stdin(&lines),
    );
    assert_eq!(
        record.exists(),
        record_stands,
        "{}: a push leaves the record as it was:\n{out}",
        push.what
    );
    let lints: Vec<String> = calls
        .into_iter()
        .filter(|c| c.contains("--lint-only"))
        .collect();
    ((code.expect("the hook exits"), lints.join("\n")), out)
}

fn owned((code, call): Answer) -> (i32, String) {
    (code, call.to_string())
}

#[test]
fn a_push_is_answered_as_before_but_for_one_of_nothing_but_deletions() {
    let mut wrong = Vec::new();
    for push in pushes() {
        for (record_stands, want) in [(false, push.plain), (true, push.kept)] {
            let (got, out) = answer(&push, record_stands);
            if got != owned(want) {
                wrong.push(format!(
                    "{}, record {record_stands}: {got:?} and not {want:?}; before: {:?}\n{out}",
                    push.what,
                    if record_stands { push.kept_before } else { push.plain },
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let changed: Vec<&str> = pushes()
        .iter()
        .filter(|p| p.kept_before != p.kept)
        .map(|p| p.what)
        .collect();
    assert_eq!(changed, [
        "one deleted ref",
        "one deleted ref where ids are SHA-256",
        "two deleted refs",
        "a deleted ref at a tip never fetched",
        "a deleted ref beside a blank line",
    ]);
}

/// A push of deletions alone still ends in the repository's own hook, after the gate, with the
/// same lines, and that hook's refusal is the push's: a hook guarding a branch is exactly the one
/// a deletion has to reach.
#[test]
fn the_own_hook_refuses_a_push_that_only_deletes_refs() {
    let repo = Pushed::of(&[("docs/x.md", "x\n")]);
    let root = repo.tmp.path();
    let own = root.join(".git/hooks/pre-push");
    crate::test_exec::write_executable(
        &own,
        "#!/usr/bin/env bash\necho \"own hook: $(cat)\"\nexit 42\n",
    );
    let line = format!("(delete) {} refs/heads/gone {{base}}", "0".repeat(40));
    let (code, out, calls) = run_status(
        &gen_pre_push("mock", &HookLayout::of(KASKI), &own),
        root,
        &repo.stdin(&[&line]),
    );
    assert_eq!(
        code,
        Some(42),
        "the own hook's status is the push's:\n{out}"
    );
    assert!(
        calls.is_empty(),
        "the launcher was called: {calls:?}\n{out}"
    );
    let passed = out
        .find("pre-push: validation passed.")
        .unwrap_or_else(|| panic!("the gate did not pass:\n{out}"));
    let ran = out
        .find("own hook:")
        .unwrap_or_else(|| panic!("the own hook did not run:\n{out}"));
    assert!(passed < ran, "the gate runs before the own hook:\n{out}");
    assert!(
        out[ran ..].contains("refs/heads/gone"),
        "the delete line was replayed to the own hook:\n{out}"
    );
}
