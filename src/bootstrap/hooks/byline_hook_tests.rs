//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::*;

pub(super) fn scratch(_tag: &str) -> tempfile::TempDir {
    mockspace_manifest::scratch::tempdir().unwrap()
}

/// Write `content` as an executable hook and run it (args, stdin, cwd, PATH
/// all controllable). Returns the exit code.
pub(super) fn run_script(
    content: &str,
    args: &[&Path],
    stdin: &str,
    cwd: Option<&Path>,
    path_env: Option<&str>,
) -> i32 {
    let dir_guard = scratch("hook");
    let dir = dir_guard.path().to_path_buf();
    let hook = dir.join("hook.sh");
    crate::test_exec::write_executable(&hook, content);
    let mut cmd = Command::new(&hook);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(c) = cwd {
        cmd.current_dir(c);
    }
    if let Some(p) = path_env {
        cmd.env("PATH", p);
    }
    let mut child = cmd.spawn().unwrap();
    // A hook that exits without reading its stdin closes the pipe under the
    // write; that is the hook's answer, and its exit code is the result.
    let mut stdin_pipe = child.stdin.take().unwrap();
    match stdin_pipe.write_all(stdin.as_bytes()) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => panic!("{e}"),
        _ => {},
    }
    drop(stdin_pipe);
    let code = child.wait().unwrap().code().unwrap_or(-1);
    let _ = std::fs::remove_dir_all(&dir);
    code
}

/// A hook that exits without reading its stdin is not a failure of the runner.
/// The write to the closed pipe is refused, and `unwrap` on it raced the exit
/// code: with input larger than the pipe holds, the test died on `BrokenPipe`
/// whenever the hook was quicker than the write.
#[test]
fn a_hook_that_exits_without_reading_its_stdin_still_returns_its_code() {
    let big = "x".repeat(4 << 20);
    for _ in 0 .. 5 {
        let code = run_script("#!/bin/sh\nexit 3\n", &[], &big, None, None);
        assert_eq!(code, 3);
    }
}

/// A PATH with git + coreutils but WITHOUT the cargo bin, so the durable
/// pre-push prelude takes the no-launcher branch deterministically.
pub(super) fn launcher_free_path() -> String {
    let out = Command::new("sh")
        .arg("-c")
        .arg("command -v git")
        .output()
        .unwrap();
    let gitpath = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let gitdir = Path::new(&gitpath)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    format!("{gitdir}:/usr/local/bin:/usr/bin:/bin")
}

/// A temp git repo with one commit carrying `msg`. Returns (dir, head_sha).
pub(super) fn repo_with_commit(msg: &str) -> (tempfile::TempDir, PathBuf, String) {
    let dir_guard = scratch("repo");
    let dir = dir_guard.path().to_path_buf();
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(&dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap()
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("f.txt"), "x").unwrap();
    git(&["add", "."]);
    let mf = dir.join("MSG");
    std::fs::write(&mf, msg).unwrap();
    git(&["commit", "-q", "--no-verify", "-F", mf.to_str().unwrap()]);
    let out = git(&["rev-parse", "HEAD"]);
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (dir_guard, dir, sha)
}

/// Run the durable pre-push hook against a repo whose HEAD carries `msg`,
/// as a new-branch push (remote-sha all zeros). Returns the exit code.
fn run_durable_pre_push(msg: &str) -> i32 {
    let (_g, repo, sha) = repo_with_commit(msg);
    let zero = "0".repeat(40);
    let stdin = format!("refs/heads/main {sha} refs/heads/main {zero}\n");
    let code = run_script(
        &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
        &[],
        &stdin,
        Some(&repo),
        Some(&launcher_free_path()),
    );
    let _ = std::fs::remove_dir_all(&repo);
    code
}

// The hook's contract is now that it delegates to the configured message
// lints. What those lints decide is their own concern and is tested where
// they live, in the pack; duplicating policy assertions here would recreate
// the very drift this change removed.

/// Run the generated commit-msg hook with `launcher` first on PATH.
///
/// `launcher` is a stub script standing in for `mock`, so the hook's own
/// behaviour is observable without building or invoking the real engine.
fn run_commit_msg_with_launcher(msg: &str, stub: Option<&str>) -> i32 {
    let dir_guard = scratch("msg");
    let dir = dir_guard.path().to_path_buf();
    let msgfile = dir.join("COMMIT_EDITMSG");
    std::fs::write(&msgfile, msg).unwrap();

    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    if let Some(body) = stub {
        let mock = bin.join("mock");
        crate::test_exec::write_executable(&mock, body);
    }
    // Only the stub dir plus the bare minimum, so a real `mock` installed on
    // this machine cannot leak into the test.
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let code = run_script(
        &gen_commit_msg(&dir.join("no-user-hook")),
        &[&msgfile],
        "",
        None,
        Some(&path),
    );
    let _ = std::fs::remove_dir_all(&dir);
    code
}

#[test]
fn the_commit_msg_hook_hands_the_message_to_the_launcher() {
    // The stub records its arguments and passes, so this asserts the exact
    // command shape the engine is invoked with.
    let dir_guard = scratch("args");
    let dir = dir_guard.path().to_path_buf();
    let out = dir.join("args.txt");
    let stub = format!(
        "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" > {}\nexit 0\n",
        out.display()
    );
    assert_eq!(run_commit_msg_with_launcher("feat: x", Some(&stub)), 0);
    let recorded = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(recorded.contains("check-message"), "got: {recorded}");
    assert!(
        recorded.contains("--domain commit-message"),
        "got: {recorded}"
    );
    assert!(recorded.contains("--gate commit"), "got: {recorded}");
    assert!(recorded.contains("--file"), "got: {recorded}");
}

#[test]
fn the_commit_msg_hook_fails_when_the_lints_reject() {
    let stub = "#!/usr/bin/env bash\nexit 1\n";
    assert_eq!(run_commit_msg_with_launcher("feat: x", Some(stub)), 1);
}

#[test]
fn the_commit_msg_hook_fails_closed_with_no_launcher() {
    // Guessing a weaker policy here would contradict the configured one, so
    // the gate refuses and says how to install the launcher instead. Same
    // treatment every other anomalous state gets.
    assert_eq!(run_commit_msg_with_launcher("feat: x", None), 1);
}

#[test]
fn an_empty_or_missing_message_file_is_not_the_hooks_business() {
    // git calls commit-msg with a path; if there is nothing there, there is
    // nothing to lint, and erroring would block on git's own behaviour.
    let dir_guard = scratch("nofile");
    let dir = dir_guard.path().to_path_buf();
    let missing = dir.join("does-not-exist");
    let code = run_script(
        &gen_commit_msg(&dir.join("no-user-hook")),
        &[&missing],
        "",
        None,
        Some("/usr/bin:/bin"),
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 0);
}

// The durable gate's own contract: discover, then delegate or block. It
// carries no policy of its own, so none of these assert on byline content.

#[test]
fn durable_ignores_a_repo_it_does_not_govern() {
    // No mockspace.toml. The gate must not block, or it would hijack every
    // unrelated repo on the machine that ever had core.hooksPath set.
    assert_eq!(run_durable_pre_push("fix: normal commit"), 0);
}

/// A repo with a `mockspace.toml`, optionally with an executable generated
/// hook stub, run through the durable pre-push. Returns the exit code.
fn durable_in_project(config: &str, stub: Option<&str>) -> i32 {
    let (_g, repo, sha) = repo_with_commit("fix: whatever");
    std::fs::write(repo.join("mockspace.toml"), config).unwrap();
    if let Some(body) = stub {
        let hooks = repo.join("mock/target/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        let path = hooks.join("pre-push");
        crate::test_exec::write_executable(&path, body);
    }
    let zero = "0".repeat(40);
    let stdin = format!("refs/heads/main {sha} refs/heads/main {zero}\n");
    let code = run_script(
        &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
        &[],
        &stdin,
        Some(&repo),
        Some(&launcher_free_path()),
    );
    let _ = std::fs::remove_dir_all(&repo);
    code
}

#[test]
fn durable_delegates_to_the_generated_hook_when_initialised() {
    // A stub exiting 42 proves the delegation actually happened rather than
    // the durable hook deciding for itself.
    let code = durable_in_project(
        "mock_dir = \"mock\"\n",
        Some("#!/usr/bin/env bash\nexit 42\n"),
    );
    assert_eq!(code, 42, "durable pre-push did not delegate");
}

#[test]
fn durable_blocks_an_uninitialised_project_at_all_scope() {
    let code = durable_in_project(
        "mock_dir = \"mock\"\nuninitialised_blocks = \"all\"\n",
        None,
    );
    assert_eq!(code, 1, "expected a block at 'all' scope");
}

#[test]
fn durable_passes_an_uninitialised_project_outside_the_surface() {
    // Default `surface` scope with nothing staged under mock/: the gate
    // governs the design surface, so unrelated work passes.
    let code = durable_in_project("mock_dir = \"mock\"\n", None);
    assert_eq!(code, 0, "surface scope must not block work outside it");
}

/// The repository's own hook, under `.git/hooks/<name>`: records its
/// arguments and its stdin to `own.log` at the repo root, then exits `code`.
fn plant_own_hook(repo: &Path, name: &str, code: i32) -> PathBuf {
    let hooks = repo.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let path = hooks.join(name);
    crate::test_exec::write_executable(
        &path,
        format!(
            "#!/usr/bin/env bash\nlog=\"$(git rev-parse --show-toplevel)/own.log\"\n\
             printf 'args:%s\\n' \"$*\" >> \"$log\"\ncat >> \"$log\"\nexit {code}\n"
        ),
    );
    path
}

fn own_log(repo: &Path) -> Option<String> {
    std::fs::read_to_string(repo.join("own.log")).ok()
}

fn refs_line(sha: &str) -> String {
    format!("refs/heads/main {sha} refs/heads/main {}\n", "0".repeat(40))
}

/// The durable pre-push over a repo carrying an own hook that exits 42,
/// with `config` as its `mockspace.toml` where given and `generated` as an
/// executable generated hook where given. Returns the exit code and the
/// own hook's log, if it ran.
fn durable_with_own_hook(config: Option<&str>, generated: Option<&str>) -> (i32, Option<String>) {
    let (_g, repo, sha) = repo_with_commit("fix: whatever");
    if let Some(c) = config {
        std::fs::write(repo.join("mockspace.toml"), c).unwrap();
    }
    if let Some(body) = generated {
        let hooks = repo.join("mock/target/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        let path = hooks.join("pre-push");
        crate::test_exec::write_executable(&path, body);
    }
    plant_own_hook(&repo, "pre-push", 42);
    let code = run_script(
        &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
        &[],
        &refs_line(&sha),
        Some(&repo),
        Some(&launcher_free_path()),
    );
    let log = own_log(&repo);
    let _ = std::fs::remove_dir_all(&repo);
    (code, log)
}

#[test]
fn durable_chains_to_the_repositorys_own_hook_where_it_governs_nothing() {
    // No mockspace.toml, so the gate has nothing to say; the hook under
    // .git/hooks, which git never reads while core.hooksPath points at the
    // gate, still runs, on the same refs, and its exit is the push's.
    let (code, log) = durable_with_own_hook(None, None);
    assert_eq!(code, 42, "the own hook's exit status is the hook's");
    let log = log.expect("the own hook ran");
    assert!(
        log.contains("refs/heads/main"),
        "the refs reached it: {log}"
    );
}

#[test]
fn durable_chains_after_passing_an_uninitialised_project_outside_the_surface() {
    let (code, log) = durable_with_own_hook(Some("mock_dir = \"mock\"\n"), None);
    assert_eq!(code, 42);
    assert!(log.is_some_and(|l| l.contains("refs/heads/main")));
}

#[test]
fn durable_never_chains_past_a_block() {
    let (code, log) = durable_with_own_hook(
        Some("mock_dir = \"mock\"\nuninitialised_blocks = \"all\"\n"),
        None,
    );
    assert_eq!(code, 1, "the block stands");
    assert!(log.is_none(), "nothing runs past a refusal");
}

#[test]
fn durable_chains_from_a_linked_worktree_to_the_clones_own_hook() {
    // Every agent here works from a worktree, whose own git dir has no
    // hooks; the clone's does, and that is where the chain has to look.
    let (_g, clone, sha) = repo_with_commit("fix: whatever");
    plant_own_hook(&clone, "pre-push", 42);
    let wt_guard = scratch("wt");
    let wt = wt_guard.path().to_path_buf();
    let _ = std::fs::remove_dir(&wt);
    let out = Command::new("git")
        .args(["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "side"])
        .current_dir(&clone)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = run_script(
        &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
        &[],
        &refs_line(&sha),
        Some(&wt),
        Some(&launcher_free_path()),
    );
    assert_eq!(code, 42, "the clone's own hook ran from the worktree");
    // the hook runs with the worktree as its working directory, so its
    // log lands there: what is shared is the hook, not the tree
    assert!(own_log(&wt).is_some_and(|l| l.contains("refs/heads/main")));
    assert!(own_log(&clone).is_none());
    let _ = std::fs::remove_dir_all(&wt);
    let _ = std::fs::remove_dir_all(&clone);
}

#[test]
fn the_generated_commit_msg_chains_on_its_two_early_passes() {
    // no message file, or a path that is not one: passes that used to be
    // bare exits, and the own hook runs on them too
    let (_g, repo, _) = repo_with_commit("fix: whatever");
    let own = plant_own_hook(&repo, "commit-msg", 42);
    let hook = gen_commit_msg(&own);
    assert_eq!(
        run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
        42
    );
    let missing = repo.join("no-such-file");
    assert_eq!(
        run_script(
            &hook,
            &[&missing],
            "",
            Some(&repo),
            Some(&launcher_free_path())
        ),
        42
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn durable_leaves_the_chain_to_the_generated_hook_when_initialised() {
    // The generated hook chains at its own tail; a stub that does not is
    // how the durable gate is shown not to chain a second time.
    let (code, log) = durable_with_own_hook(
        Some("mock_dir = \"mock\"\n"),
        Some("#!/usr/bin/env bash\nexit 0\n"),
    );
    assert_eq!(code, 0);
    assert!(log.is_none(), "the delegate owns the chain");
}

#[test]
fn the_generated_pre_commit_chains_on_the_pass_with_nothing_staged() {
    // The early pass, which used to be a bare exit, is where a commit with
    // nothing on the design surface leaves; the own hook runs there too.
    let (_g, repo, _) = repo_with_commit("fix: whatever");
    let own = plant_own_hook(&repo, "pre-commit", 42);
    let hook = gen_pre_commit("mock", &HookLayout::of(&["crates"]), &own);
    let code = run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path()));
    assert_eq!(code, 42, "the own hook's exit is the commit's");
    assert!(
        own_log(&repo).is_some_and(|l| l.starts_with("args:\n")),
        "no arguments, none forwarded"
    );
    // and an own hook that passes leaves the commit passing
    plant_own_hook(&repo, "pre-commit", 0);
    let _ = std::fs::remove_file(repo.join("own.log"));
    assert_eq!(
        run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
        0
    );
    assert!(own_log(&repo).is_some());
    // and none at all is the pass as it was
    let _ = std::fs::remove_file(&own);
    assert_eq!(
        run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
        0
    );
    let _ = std::fs::remove_dir_all(&repo);
}

/// A PATH whose `mock` and `cargo` are stubs: the launcher swallows the
/// batch it is handed, and `cargo mock` appends `gate` to the own log so the
/// order of the gate and the own hook can be read off one file.
fn stubbed_path(repo: &Path) -> String {
    let bin = repo.join("stub-bin");
    std::fs::create_dir_all(&bin).unwrap();
    for (name, body) in [
        ("mock", "#!/usr/bin/env bash\ncat >/dev/null\nexit 0\n"),
        (
            "cargo",
            "#!/usr/bin/env bash\necho gate >> \"$(git rev-parse --show-toplevel)/own.log\"\nexit 0\n",
        ),
    ] {
        let p = bin.join(name);
        crate::test_exec::write_executable(&p, body);
    }
    format!("{}:{}", bin.display(), launcher_free_path())
}

#[test]
fn the_generated_pre_push_hands_the_captured_refs_to_the_own_hook_after_the_gate() {
    // The own hook ran first once, ahead of this hook's capture of stdin,
    // so a hook that reads the refs, which a release gate does, took them
    // from the scan. Now the scan captures, the gate runs, and the own hook
    // gets the same refs replayed.
    let (_g, repo, sha) = repo_with_commit("fix: whatever");
    std::fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
    let own = plant_own_hook(&repo, "pre-push", 0);
    let hook = gen_pre_push("mock", &HookLayout::of(&["crates"]), &own);
    let path = stubbed_path(&repo);
    let code = run_script(&hook, &[], &refs_line(&sha), Some(&repo), Some(&path));
    let log = own_log(&repo).unwrap_or_default();
    assert_eq!(code, 0, "{log}");
    let gate = log.find("gate\n").expect("the gate ran");
    let own_at = log.find("args:").expect("the own hook ran");
    assert!(gate < own_at, "the gate runs before the own hook: {log}");
    assert!(
        log[own_at ..].contains(&format!("refs/heads/main {sha}")),
        "the refs were replayed: {log}"
    );
    // and the own hook's refusal is the push's
    plant_own_hook(&repo, "pre-push", 42);
    assert_eq!(
        run_script(&hook, &[], &refs_line(&sha), Some(&repo), Some(&path)),
        42
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn the_generated_commit_msg_hands_the_message_file_to_the_own_hook_after_the_lints() {
    let (_g, repo, _) = repo_with_commit("fix: whatever");
    let msgfile = repo.join("COMMIT_EDITMSG");
    std::fs::write(&msgfile, "fix: a message\n").unwrap();
    let own = plant_own_hook(&repo, "commit-msg", 42);
    let hook = gen_commit_msg(&own);
    let path = stubbed_path(&repo);
    let code = run_script(&hook, &[&msgfile], "", Some(&repo), Some(&path));
    assert_eq!(code, 42);
    let log = own_log(&repo).unwrap_or_default();
    assert!(
        log.contains(&format!("args:{}", msgfile.display())),
        "{log}"
    );
    let _ = std::fs::remove_dir_all(&repo);
}
