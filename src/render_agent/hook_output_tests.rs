//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A hook writes exactly one JSON object to stdout, or the host rejects the lot.
//!
//! Two objects concatenated still open with `{`, so the host reports the output
//! as malformed and the hook's decision is discarded. A helper that prints
//! without exiting, followed by any second emit, produces exactly that.

use std::process::Command;

use super::*;

fn scratch() -> tempfile::TempDir {
    mockspace_manifest::scratch::tempdir().unwrap()
}

fn cfg_at(repo_root: &std::path::Path) -> Config {
    let mut c = Config::from_dir(std::path::Path::new("/nonexistent-mock-dir"));
    c.project_name = "fodder".to_string();
    c.repo_root = repo_root.to_path_buf();
    c.mock_dir = repo_root.join("mock");
    c
}

/// Every builtin hook, rendered against one platform's helpers as the writer
/// renders them.
fn every_hook_for(repo_root: &std::path::Path, helpers: &str) -> Vec<(&'static str, String)> {
    let cfg = cfg_at(repo_root);
    let subst = |raw: String| {
        raw.replace("{{HOOK_HELPERS}}", helpers)
            .replace("{{REPO_ROOT}}", &repo_root.display().to_string())
    };
    vec![
        ("check-message", subst(builtin_check_message(&cfg))),
        ("write-guard", subst(builtin_write_guard(&cfg))),
        ("reminder", subst(builtin_reminder(&cfg))),
        ("mockspace-gate", subst(builtin_mockspace_gate())),
        ("no-yagni", subst(builtin_no_yagni())),
        ("guide", subst(builtin_guide(&cfg))),
    ]
}

/// Both platforms, since the same six hooks are written twice and only one of
/// them was ever swept.
fn every_hook_everywhere(repo_root: &std::path::Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (platform, helpers) in [
        ("claude", crate::render_agent::CLAUDE_HOOK_HELPERS),
        ("copilot", crate::render_agent::COPILOT_HOOK_HELPERS),
    ] {
        for (name, script) in every_hook_for(repo_root, helpers) {
            out.push((format!("{platform}/{name}"), script));
        }
    }
    out
}

/// The payloads a sweep has to send to reach the branches that speak. One that
/// wakes nothing, one that wakes the mockspace scope checks, one that wakes the
/// yagni branch, and a write.
///
/// The yagni one is here because without it the sweep passes on the defect it
/// was written for: `builtin_no_yagni` carries the same print-then-print shape
/// as the reminder and neither of the first two payloads enters it.
fn the_payloads(repo_root: &std::path::Path) -> Vec<(&'static str, String)> {
    // Every command names the repo root absolutely, which is the branch the
    // scope check decides without consulting `pwd`. A relative command has to
    // go through `pwd`, and on macOS the temporary root is under `/var` while
    // `pwd` reports `/private/var`, so the hook declines a repo it is standing
    // in and the payload tests the silent path. That is how the first version
    // of this sweep passed on the defect it was written for.
    let at = |cmd: &str| bash_payload(&format!("cd {} && {cmd}", repo_root.display()));
    vec![
        ("unrelated", at("echo hello")),
        ("mockspace", at("cargo mock panel status")),
        ("yagni", at("git commit -m 'chore: drop it, yagni for now'")),
        (
            "write",
            serde_json::json!({
                "session_id": "t",
                "transcript_path": "/tmp/t",
                "hook_event_name": "PreToolUse",
                "tool_name": "Write",
                "tool_input": {
                    "file_path": repo_root.join("mock/crates/x/src/lib.rs").display().to_string(),
                    "content": "fn main() {}"
                }
            })
            .to_string(),
        ),
    ]
}

/// stdout of the hook, run from `repo_root` so the scope check sees this repo.
fn run(repo_root: &std::path::Path, script: &str, payload: &str) -> String {
    let f = repo_root.join(format!("hook_{}.sh", std::process::id()));
    std::fs::write(&f, script).unwrap();
    let out = Command::new("bash")
        .arg(&f)
        .current_dir(repo_root)
        .env("TMPDIR", repo_root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .and_then(|mut ch| {
            use std::io::Write;
            ch.stdin.as_mut().unwrap().write_all(payload.as_bytes())?;
            ch.wait_with_output()
        })
        .unwrap();
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// How many top-level JSON values the output holds. Zero is a legitimate
/// answer: a hook may stay silent.
fn value_count(out: &str) -> usize {
    serde_json::Deserializer::from_str(out)
        .into_iter::<serde_json::Value>()
        .count()
}

fn bash_payload(command: &str) -> String {
    serde_json::json!({
        "session_id": "t",
        "transcript_path": "/tmp/t",
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": command, "description": "d" }
    })
    .to_string()
}

#[test]
fn two_objects_are_counted_as_two() {
    // The control for every arm below. Without it they pass on a counter that
    // cannot return anything but one, and `jq -e .` is exactly such a counter:
    // it reads a stream, so it accepts concatenated objects without complaint.
    let one = r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse"}}"#;
    assert_eq!(value_count(one), 1);
    assert_eq!(value_count(&format!("{one}\n{one}\n")), 2);
    assert_eq!(value_count(""), 0);
}

#[test]
fn the_reminder_emits_one_object_when_it_has_something_to_say() {
    // The reminder speaks when the command names the mock directory, and that
    // path is the one that carried the defect: it printed its context and then
    // fell through to a second emit.
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let script = every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS)
        .into_iter()
        .find(|(n, _)| *n == "reminder")
        .unwrap()
        .1;
    // The command names the mock directory absolutely, which is the branch the
    // scope check can decide without consulting `pwd`. On macOS the temporary
    // root is under `/var` and `pwd` reports it under `/private/var`, so the
    // cwd branch misses a repo it is standing in.
    let cmd = format!("ls {}/mock/registry", root.display());
    let out = run(&root, &script, &bash_payload(&cmd));
    let n = value_count(&out);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        out.contains("additionalContext"),
        "the reminder said nothing, so this arm tested the silent path:\n{out}"
    );
    assert_eq!(n, 1, "the reminder wrote {n} JSON values:\n{out}");
}

#[test]
fn the_yagni_guard_emits_one_object_when_it_has_something_to_say() {
    // The second site of the same shape, and the one the first version of this
    // sweep never reached: it takes a `git commit` whose message carries one of
    // the flagged words, and nothing else wakes it.
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let script = every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS)
        .into_iter()
        .find(|(n, _)| *n == "no-yagni")
        .unwrap()
        .1;
    let cmd = format!(
        "cd {} && git commit -m 'chore: drop it, yagni for now'",
        root.display()
    );
    let out = run(&root, &script, &bash_payload(&cmd));
    let n = value_count(&out);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        out.contains("YAGNI"),
        "the guard said nothing, so this arm tested the silent path:\n{out}"
    );
    assert_eq!(n, 1, "the yagni guard wrote {n} JSON values:\n{out}");
}

#[test]
fn no_hook_on_either_platform_ever_writes_two_values() {
    // The sweep. Every builtin, rendered for both platforms, against every
    // payload that wakes a branch.
    //
    // `at most one` rather than `exactly one` because the two platforms differ
    // on purpose: Claude's `allow` prints an object, Copilot's prints nothing
    // and its `context` prints plain text rather than JSON. Zero values is a
    // correct Copilot answer and a wrong Claude one, which the next arm pins.
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let mut failures = Vec::new();
    for (name, script) in every_hook_everywhere(&root) {
        for (what, payload) in the_payloads(&root) {
            let out = run(&root, &script, &payload);
            let n = value_count(&out);
            if n > 1 {
                failures.push(format!("{name} on {what} wrote {n} values:\n{out}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(failures.is_empty(), "{}", failures.join("\n---\n"));
}

#[test]
fn every_claude_hook_writes_exactly_one_value_on_every_payload() {
    // Stronger than the sweep above and true only on this platform: every path
    // out of a Claude hook prints an object, so zero is a hook that stopped
    // deciding, which `at most one` would wave through.
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let mut failures = Vec::new();
    for (name, script) in every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS) {
        for (what, payload) in the_payloads(&root) {
            let out = run(&root, &script, &payload);
            let n = value_count(&out);
            if n != 1 {
                failures.push(format!("{name} on {what} wrote {n} values:\n{out}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(failures.is_empty(), "{}", failures.join("\n---\n"));
}

/// Whether a helper function's body finishes the hook rather than returning.
///
/// Textual, so it is only worth what its control is worth: the arm below feeds
/// it a body that plainly does return, and it has to say so.
fn finishes_the_hook(helpers: &str, name: &str) -> bool {
    helpers
        .split(name)
        .nth(1)
        .unwrap_or_else(|| panic!("{name} is not in these helpers"))
        .split("\n}")
        .next()
        .unwrap()
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .any(|l| l.contains("exit 0"))
}

#[test]
fn a_claude_helper_that_prints_an_object_finishes_the_hook() {
    // All three print a JSON object on this platform, so a line after any of
    // them appends a second one.
    for name in ["allow()", "deny()", "context()"] {
        assert!(
            finishes_the_hook(crate::render_agent::CLAUDE_HOOK_HELPERS, name),
            "{name} returns to its caller, so whatever follows it emits a second object"
        );
    }
}

#[test]
fn the_copilot_helpers_that_print_an_object_finish_the_hook() {
    // Only two of them, and that is the platform difference rather than an
    // oversight: Copilot's `context` prints plain text, its `allow` prints
    // nothing at all, and neither can make stdout hold two JSON values.
    for name in ["allow()", "deny()"] {
        assert!(
            finishes_the_hook(crate::render_agent::COPILOT_HOOK_HELPERS, name),
            "{name} returns to its caller on the copilot side"
        );
    }
}

/// The lines of one helper's body, comments dropped.
fn body_of(helpers: &str, name: &str) -> String {
    helpers
        .split(name)
        .nth(1)
        .unwrap_or_else(|| panic!("{name} is not in these helpers"))
        .split("\n}")
        .next()
        .unwrap()
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_copilot_exception_rests_on_its_context_emitting_no_object() {
    // The arm above leaves `context()` out, and the reason lives in a comment,
    // which is a declaration nothing constrains: the day Copilot's context grows
    // a JSON form, the exception stops being true and every test still passes.
    // So pin the premise rather than the conclusion.
    let context = body_of(crate::render_agent::COPILOT_HOOK_HELPERS, "context()");
    assert!(
        !context.contains("{\""),
        "copilot's context now emits a JSON object, so leaving it out of the \
         arm above is no longer an exception but a hole:\n{context}"
    );

    // And the other half of the same reasoning: `allow` writing nothing is what
    // makes a returning `context` harmless even beside it.
    let allow = body_of(crate::render_agent::COPILOT_HOOK_HELPERS, "allow()");
    assert!(
        !allow.contains("printf") && !allow.contains("echo"),
        "copilot's allow now writes to stdout:\n{allow}"
    );

    // The control. Claude's context does emit an object, so the predicate is
    // capable of answering the other way.
    let claude = body_of(crate::render_agent::CLAUDE_HOOK_HELPERS, "context()");
    assert!(
        claude.contains("{\""),
        "the check cannot tell an object from plain text:\n{claude}"
    );
}

#[test]
fn a_returning_helper_is_caught() {
    // The control for the two arms above. Without it they pass on a predicate
    // that has never answered false, which is how the first version of this
    // file shipped a check nothing could fail.
    let returns = "context() {\n    printf '%s\\n' \"$1\"\n}\n";
    assert!(!finishes_the_hook(returns, "context()"));

    // And a body whose only `exit 0` sits in a comment must not count.
    let commented = "context() {\n    # exit 0 would be wrong here\n    printf '%s' \"$1\"\n}\n";
    assert!(!finishes_the_hook(commented, "context()"));
}

#[test]
fn the_reminder_is_said_once_per_session_and_again_for_another() {
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let script = every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS)
        .into_iter()
        .find(|(n, _)| *n == "reminder")
        .unwrap()
        .1;
    let said = |session: &str| {
        let payload = bash_payload(&format!("cd {} && cargo mock status", root.display())).replace(
            "\"session_id\":\"t\"",
            &format!("\"session_id\":\"{session}\""),
        );
        run(&root, &script, &payload).contains("MOCKSPACE: design round")
    };
    assert!(said("one"), "the first call of a session says it");
    assert!(
        !said("one"),
        "the second call of the same session is silent"
    );
    assert!(!said("one"), "and the third");
    // the control: without it the silence could be a hook that never speaks
    assert!(said("two"), "another session hears it once too");
}

#[test]
fn the_reminder_returns_after_an_hour_and_without_a_usable_session_id() {
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let script = every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS)
        .into_iter()
        .find(|(n, _)| *n == "reminder")
        .unwrap()
        .1;
    let said = |session: &str| {
        let payload = bash_payload(&format!("cd {} && cargo mock status", root.display())).replace(
            "\"session_id\":\"t\"",
            &format!("\"session_id\":\"{session}\""),
        );
        run(&root, &script, &payload).contains("MOCKSPACE: design round")
    };
    assert!(said("old"));
    assert!(!said("old"), "the control: inside the hour it is silent");
    let marker = root.join("mockspace-reminder/old");
    let two_hours_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 3600);
    std::fs::File::options()
        .write(true)
        .open(&marker)
        .unwrap()
        .set_modified(two_hours_ago)
        .unwrap();
    assert!(said("old"), "past the hour a session hears it again");
    // an id the pattern rejects gets it on every call
    assert!(
        said("a b") && said("a b"),
        "a rejected id is never remembered"
    );
    assert!(said("") && said(""), "no id is never remembered");
}

#[test]
fn a_deny_reason_written_with_backslash_n_carries_real_line_breaks() {
    // The write guard writes its reasons with `\n` between the lines. The JSON must
    // carry a line break there, not a backslash and an n the reader sees as text.
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    for helpers in [
        crate::render_agent::CLAUDE_HOOK_HELPERS,
        crate::render_agent::COPILOT_HOOK_HELPERS,
    ] {
        let script = format!(
            "{}\ndeny \"BLOCKED: x.\\\\n\\\\nPhase: TOPIC.\"\n",
            helpers.replace("{{REPO_ROOT}}", &root.display().to_string())
        );
        let out = run(&root, &script, "{}");
        let v: serde_json::Value = serde_json::from_str(out.trim()).expect(&out);
        let reason = v
            .pointer("/hookSpecificOutput/permissionDecisionReason")
            .or_else(|| v.get("permissionDecisionReason"))
            .and_then(|r| r.as_str())
            .expect(&out);
        assert_eq!(reason, "BLOCKED: x.\n\nPhase: TOPIC.");
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn write_payload(path: &std::path::Path, content: &str) -> String {
    serde_json::json!({
        "session_id": "t",
        "transcript_path": "/tmp/t",
        "hook_event_name": "PreToolUse",
        "tool_name": "Write",
        "tool_input": { "file_path": path.display().to_string(), "content": content }
    })
    .to_string()
}

/// A Claude-shaped hook payload as Copilot sends it: the tool's arguments under
/// `toolArgs`, which is where Copilot's `_extract` reads them from.
fn copilot_shape(payload: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(payload).unwrap();
    serde_json::json!({
        "session_id": v["session_id"],
        "toolName": v["tool_name"],
        "toolArgs": v["tool_input"],
    })
    .to_string()
}

/// The payload as `platform` sends it.
fn shaped(platform: &str, payload: &str) -> String {
    if platform == "copilot" { copilot_shape(payload) } else { payload.to_string() }
}

fn with_session(payload: &str, session: &str) -> String {
    payload.replace(
        "\"session_id\":\"t\"",
        &format!("\"session_id\":\"{session}\""),
    )
}

/// Each subject wakes on what it should, says its own line in one object on
/// both platforms, and an unrelated call stays silent.
#[test]
fn the_guide_speaks_once_per_subject_in_one_object() {
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let cases = [
        (
            write_payload(
                &root.join("mock/benches/hash/arms/fnv/src/lib.rs"),
                "pub fn f() {}",
            ),
            "MOCKSPACE BENCHES",
        ),
        (
            write_payload(
                &root.join("mock/research/probe/timing.rs"),
                "let t = std::time::Instant::now();",
            ),
            "MOCKSPACE BENCHES",
        ),
        (
            bash_payload(&format!(
                "cd {} && cargo mock bench run hash",
                root.display()
            )),
            "MOCKSPACE BENCHES",
        ),
        (
            write_payload(
                &root.join("mock/research/sketches/202601010000_x/FINDINGS.md"),
                "x",
            ),
            "MOCKSPACE SKETCHES",
        ),
        (
            bash_payload(&format!("cd {} && rustc probe.rs", root.display())),
            "MOCKSPACE SKETCHES",
        ),
        (
            write_payload(
                &root.join("mock/crates/x/tests/one.rs"),
                "#[test] fn t() {}",
            ),
            "MOCKSPACE TESTS",
        ),
        (
            bash_payload(&format!("cd {} && cargo test -p x", root.display())),
            "MOCKSPACE TESTS",
        ),
    ];
    for (platform, helpers) in [
        ("claude", crate::render_agent::CLAUDE_HOOK_HELPERS),
        ("copilot", crate::render_agent::COPILOT_HOOK_HELPERS),
    ] {
        let script = every_hook_for(&root, helpers)
            .into_iter()
            .find(|(n, _)| *n == "guide")
            .unwrap()
            .1;
        for (i, (payload, want)) in cases.iter().enumerate() {
            // A fresh session per case, so the once-per-session memory does not
            // silence a later case of the same subject.
            let session = format!("{platform}{i}");
            let out = run(
                &root,
                &script,
                &with_session(&shaped(platform, payload), &session),
            );
            // Copilot's `context` prints the text bare and Claude's wraps it in
            // one object; both say the subject.
            assert!(
                out.contains(want),
                "{platform} case {i} did not say {want}:\n{out}"
            );
            if platform == "claude" {
                assert_eq!(value_count(&out), 1, "{platform} case {i} wrote:\n{out}");
            }
        }
        // The control: nothing about benches, sketches or tests, no word.
        let quiet = run(
            &root,
            &script,
            &with_session(
                &shaped(
                    platform,
                    &bash_payload(&format!("cd {} && ls", root.display())),
                ),
                "quiet",
            ),
        );
        assert!(
            !quiet.contains("MOCKSPACE"),
            "{platform} spoke on ls:\n{quiet}"
        );
        // `cargo mock test` is the right command, said once; a bare word in a path is not.
        let other = run(
            &root,
            &script,
            &with_session(
                &shaped(
                    platform,
                    &write_payload(&root.join("mock/crates/x/src/testing.rs"), "x"),
                ),
                "o",
            ),
        );
        assert!(
            !other.contains("MOCKSPACE"),
            "{platform} spoke on a plain source:\n{other}"
        );
        // A timer in plain runtime code is not a bench: only a test, sketch or
        // research path makes `Instant::now` one.
        let runtime = run(
            &root,
            &script,
            &with_session(
                &shaped(
                    platform,
                    &write_payload(
                        &root.join("mock/crates/x/src/lib.rs"),
                        "let t = std::time::Instant::now();",
                    ),
                ),
                "rt",
            ),
        );
        assert!(
            !runtime.contains("MOCKSPACE"),
            "{platform} called runtime code a bench:\n{runtime}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_guide_says_each_subject_once_per_session() {
    let root_guard = scratch();
    let root = root_guard.path().to_path_buf();
    let script = every_hook_for(&root, crate::render_agent::CLAUDE_HOOK_HELPERS)
        .into_iter()
        .find(|(n, _)| *n == "guide")
        .unwrap()
        .1;
    let bench = write_payload(&root.join("mock/benches/b/bench.toml"), "x");
    let test = bash_payload(&format!("cd {} && cargo test", root.display()));
    let says =
        |p: &str, s: &str, want: &str| run(&root, &script, &with_session(p, s)).contains(want);
    assert!(says(&bench, "s", "MOCKSPACE BENCHES"));
    assert!(
        !says(&bench, "s", "MOCKSPACE BENCHES"),
        "the second time in a session is silent"
    );
    // The control: another subject in the same session is still said.
    assert!(
        says(&test, "s", "MOCKSPACE TESTS"),
        "a second subject is its own memory"
    );
    assert!(
        says(&bench, "other", "MOCKSPACE BENCHES"),
        "another session hears it"
    );
    let _ = std::fs::remove_dir_all(&root);
}
