//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::process::Command;

use super::byline_hook_tests::{launcher_free_path, repo_with_commit, run_script, scratch};
use super::*;

#[test]
fn the_generated_pre_push_hook_pipes_messages_to_the_launcher() {
    // Asserted on the generated text rather than by running it: the body
    // needs a real repo with pushable refs, which the durable tests cover.
    let h = gen_pre_push(
        "mock",
        &HookLayout::of(&["crates"]),
        std::path::Path::new("/dev/null"),
    );
    assert!(h.contains("check-message"));
    assert!(h.contains("--domain commit-message"));
    assert!(h.contains("--gate push"));
    // fails closed rather than guessing a policy
    assert!(h.contains("no mockspace launcher on PATH"));
    assert!(
        !h.contains("co-authored-by"),
        "policy must not be baked into the hook"
    );
}

#[test]
fn a_push_of_nothing_but_the_stores_data_ref_is_not_gated() {
    // With no launcher on PATH the gate fails closed, so an exit of 0 here is the hook
    // standing down and nothing else.
    let (_g, repo, sha) = repo_with_commit("data: mock\n");
    let zero = "0".repeat(40);
    let data = "refs/heads/mock/research";
    let hook = gen_pre_push(
        "mock",
        &HookLayout::of(&["crates"]),
        std::path::Path::new("/dev/null"),
    );
    let run = |marker: Option<&str>, stdin: &str| {
        let script = match marker {
            Some(m) => {
                hook.replacen(
                    '\n',
                    &format!("\nexport {}={m}\n", mockspace_store::DATA_REF_ENV),
                    1,
                )
            },
            None => hook.clone(),
        };
        run_script(
            &script,
            &[],
            stdin,
            Some(&repo),
            Some(&launcher_free_path()),
        )
    };
    let only_data = format!("{sha} {sha} {data} {zero}\n");
    assert_eq!(
        run(Some(data), &only_data),
        0,
        "the store's own push was gated"
    );
    // the controls: the same push unmarked, a branch beside the data ref, another ref named
    assert_ne!(
        run(None, &only_data),
        0,
        "an unmarked push of that ref passed ungated"
    );
    let with_branch = format!("{only_data}refs/heads/main {sha} refs/heads/main {zero}\n");
    assert_ne!(
        run(Some(data), &with_branch),
        0,
        "a branch pushed beside the data ref passed ungated"
    );
    assert_ne!(run(Some("refs/heads/mock/other"), &only_data), 0);
    assert_ne!(run(Some(data), ""), 0, "a push of no ref passed ungated");
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn the_pre_push_scan_emits_one_record_per_commit_including_an_empty_message() {
    // Behavioural, not textual. The previous version of this test asserted
    // substrings of the generated script, so it passed on a script whose
    // pipeline never ran, failed on a strictly better implementation, and
    // would not have caught the blob shape returning under another variable
    // name. This runs the real body against a real repo and reads what the
    // launcher actually receives.
    //
    // The empty-message commit is the point: `empty-subject` is the only
    // finding a permissive commit-style config can produce, so a gate that
    // drops empty records checks nothing at all.
    let dir_guard = scratch("prepush_records");
    let dir = dir_guard.path().to_path_buf();
    let out = dir.join("stdin.bin");
    let bin_guard = scratch("prepush_bin");
    let bin = bin_guard.path().to_path_buf();
    let stub = bin.join("mock");
    crate::test_exec::write_executable(
        &stub,
        format!("#!/usr/bin/env bash\ncat > {}\nexit 0\n", out.display()),
    );

    let (_g, repo, _sha) = repo_with_commit("feat: first subject\n");
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(&repo)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap()
    };
    git(&["commit", "-q", "--no-verify", "--allow-empty", "-m", "fix: second subject"]);
    git(&[
        "commit",
        "-q",
        "--no-verify",
        "--allow-empty",
        "--allow-empty-message",
        "-m",
        "",
    ]);
    let head = String::from_utf8_lossy(&git(&["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_string();

    // A new branch: remote sha all zeros, so the body takes the widening
    // path and scans everything not already on a remote.
    let prepush_stdin = format!("refs/heads/main {head} refs/heads/main {}", "0".repeat(40));
    let script = format!(
        "#!/usr/bin/env bash\nset -u\nPREPUSH_STDIN=$(cat)\n{}",
        message_prepush_scan_body()
    );
    let path_env = format!("{}:{}", bin.display(), launcher_free_path());
    let code = run_script(&script, &[], &prepush_stdin, Some(&repo), Some(&path_env));

    let got = std::fs::read(&out).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bin);
    let _ = std::fs::remove_dir_all(&repo);

    assert_eq!(code, 0, "the stub passes, so the gate must pass");

    let text = String::from_utf8_lossy(&got);
    let records: Vec<&str> = text.split('\0').filter(|r| !r.is_empty()).collect();
    assert_eq!(
        records.len(),
        3,
        "one record per commit, empty message included. got: {text:?}"
    );

    let bodies: Vec<&str> = records
        .iter()
        .map(|r| r.split_once('\x1f').expect("every record is labelled").1)
        .collect();
    assert!(
        bodies.iter().any(|b| b.starts_with("feat: first subject")),
        "got: {bodies:?}"
    );
    assert!(
        bodies.iter().any(|b| b.starts_with("fix: second subject")),
        "got: {bodies:?}"
    );
    assert!(
        bodies.iter().any(|b| b.trim().is_empty()),
        "the empty message must reach the launcher. got: {bodies:?}"
    );
}

/// A launcher stub standing in for the push-tier policy: it refuses any
/// batch carrying a record that contains `BADMSG`.
fn policy_stub_path() -> (tempfile::TempDir, PathBuf, String) {
    let bin_guard = scratch("policy_bin");
    let bin = bin_guard.path().to_path_buf();
    let stub = bin.join("mock");
    crate::test_exec::write_executable(
        &stub,
        "#!/usr/bin/env bash\nif cat | tr '\\0' '\\n' | grep -q BADMSG; then exit 1; fi\nexit 0\n",
    );
    let path = format!("{}:{}", bin.display(), launcher_free_path());
    (bin_guard, bin, path)
}

/// A clone with a bare `origin`, trunk `main` carrying a published commit
/// whose message the policy rejects, and `feature` already pushed and then
/// merged with the trunk. Returns (clone, remote, old feature tip on the
/// remote, local feature tip).
fn feature_that_merged_a_bad_published_trunk_commit() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    PathBuf,
    PathBuf,
    String,
    String,
) {
    let remote_guard = scratch("remote");
    let remote = remote_guard.path().to_path_buf();
    let clone_guard = scratch("clone");
    let clone = clone_guard.path().to_path_buf();
    let env = |c: &mut Command| {
        c.env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t");
    };
    let git_in = |dir: &Path, args: &[&str]| -> String {
        let mut c = Command::new("git");
        c.current_dir(dir).args(args);
        env(&mut c);
        let out = c.output().unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git_in(&remote, &["init", "-q", "--bare", "-b", "main"]);
    git_in(&clone, &["init", "-q", "-b", "main"]);
    git_in(&clone, &[
        "remote",
        "add",
        "origin",
        remote.to_str().unwrap(),
    ]);
    git_in(&clone, &[
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "chore: root",
    ]);
    git_in(&clone, &["push", "-q", "origin", "main"]);
    git_in(&clone, &["switch", "-q", "-c", "feature"]);
    git_in(&clone, &[
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "feat: first",
    ]);
    git_in(&clone, &["push", "-q", "origin", "feature"]);
    let pushed = git_in(&clone, &["rev-parse", "HEAD"]);
    git_in(&clone, &["switch", "-q", "main"]);
    git_in(&clone, &[
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "BADMSG trunk",
    ]);
    git_in(&clone, &["push", "-q", "origin", "main"]);
    git_in(&clone, &["switch", "-q", "feature"]);
    git_in(&clone, &[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "chore: merge main",
        "main",
    ]);
    let tip = git_in(&clone, &["rev-parse", "HEAD"]);
    (clone_guard, remote_guard, clone, remote, pushed, tip)
}

#[test]
fn a_published_trunk_commit_merged_into_a_pushed_branch_is_not_rescanned() {
    // The trunk commit failing the policy is already on the remote, so no
    // push can change it. Re-validating it blocked every push of every
    // branch that merged the trunk. Runs the real body against a real
    // clone and remote, with a stub launcher applying the policy.
    let (_cg, _rg, clone, remote, pushed, tip) = feature_that_merged_a_bad_published_trunk_commit();
    let (_bg, bin, path) = policy_stub_path();
    let script = format!(
        "#!/usr/bin/env bash\nset -u\nPREPUSH_STDIN=$(cat)\n{}",
        message_prepush_scan_body()
    );
    let line = format!("refs/heads/feature {tip} refs/heads/feature {pushed}");
    let code = run_script(&script, &[], &line, Some(&clone), Some(&path));
    assert_eq!(code, 0, "only the merge commit is new to the remote");

    // the negative: a new unpublished commit with a bad message is still caught
    let mut c = Command::new("git");
    c.current_dir(&clone)
        .args(["commit", "-q", "--allow-empty", "-m", "BADMSG new"])
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t");
    assert!(c.output().unwrap().status.success());
    let new_tip = String::from_utf8_lossy(
        &Command::new("git")
            .current_dir(&clone)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .trim()
    .to_string();
    let line = format!("refs/heads/feature {new_tip} refs/heads/feature {pushed}");
    let code = run_script(&script, &[], &line, Some(&clone), Some(&path));
    assert_eq!(
        code, 1,
        "a commit this push publishes for the first time is still validated"
    );

    for d in [&clone, &remote, &bin] {
        let _ = std::fs::remove_dir_all(d);
    }
}
