//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A test run tests the lints of its own worktree, whatever a second worktree of the repository
//! does while it runs.
//!
//! Two worktrees of one repository share one generated lint crate, and each has a lint file
//! carrying one `#[test]`, the first's passing and the second's failing. The member test of the
//! first worktree waits on a file the driver creates, so the test run is held open while the
//! driver runs a lint verb of the second to its end. A run that reads the shared crate runs the
//! second's failing test; one that holds the lock through the run keeps the second's lint verb from
//! ending, which the bound on that verb reports. The controls are the same two runs with no
//! writing while the first is held, and a lint run in each worktree followed by a test run.
//!
//! Every case builds the generated lint crate, so each is heavy. The remotes differ by case, so
//! each has a key of its own and builds a crate of its own; the build goes into the target
//! directory this test was built in, so the dependencies are compiled once.

#[path = "common/ambient.rs"]
mod ambient;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const FIRST_TEST: &str = "the_lint_file_of_the_first_worktree_passes";
const SECOND_TEST: &str = "the_lint_file_of_the_second_worktree_fails";

fn dep_spec() -> String {
    let lint_rules = mockspace_manifest::toml_text::basic_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/lint-rules"
    ));
    format!("{{ package = \"mockspace-lint-rules\", path = {lint_rules} }}")
}

/// The target directory this test binary was built in: the engine binary sits in its profile
/// directory.
fn this_target() -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_mockspace"))
        .parent()
        .and_then(Path::parent)
        .expect("the engine binary sits in a profile directory of a target")
        .to_path_buf()
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "probe")
        .env("GIT_AUTHOR_EMAIL", "probe@example.invalid")
        .env("GIT_COMMITTER_NAME", "probe")
        .env("GIT_COMMITTER_EMAIL", "probe@example.invalid")
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn passing_lint_file() -> String {
    format!("#[test]\nfn {FIRST_TEST}() {{}}\n")
}

fn failing_lint_file() -> String {
    format!(
        "#[test]\nfn {SECOND_TEST}() {{\n    panic!(\"the failing test of the second worktree\");\n}}\n"
    )
}

/// The member's test: with `PROBE_HOLD_DIR` set it says it started and waits for `release`.
const HOLD_TEST: &str = r#"use std::path::PathBuf;
use std::time::Duration;

#[test]
fn holds_until_released() {
    let Some(dir) = std::env::var_os("PROBE_HOLD_DIR").map(PathBuf::from) else {
        return;
    };
    std::fs::write(dir.join("started"), "").unwrap();
    for _ in 0..3000 {
        if dir.join("release").exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the driver never released the test");
}
"#;

struct Pair {
    _tmp:   tempfile::TempDir,
    first:  PathBuf,
    second: PathBuf,
    hold:   PathBuf,
}

/// A repository with a mock directory, one member whose test can be held open and a lint file
/// carrying a passing test, and a second worktree of it whose lint file carries a failing one.
/// `tag` is in the remote, so each case has a key of its own.
fn pair(tag: &str) -> Pair {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().join("first");
    let mock = root.join("mock");
    write(&mock.join("mockspace.toml"), "project_name = \"probe\"\n");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n",
    );
    write(
        &mock.join("crates").join("m1").join("Cargo.toml"),
        "[package]\nname = \"probe-m1\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n",
    );
    write(
        &mock.join("crates").join("m1").join("src").join("lib.rs"),
        "//! A member with a held test.\n",
    );
    write(
        &mock.join("crates").join("m1").join("tests").join("hold.rs"),
        HOLD_TEST,
    );
    write(
        &mock.join("lints").join("probe_check.rs"),
        &passing_lint_file(),
    );
    git(&root, &["init", "-q"]);
    git(&root, &[
        "remote",
        "add",
        "origin",
        &format!("ssh://git@example.invalid/o/mock-test-beside-another-worktree-{tag}.git"),
    ]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "one"]);
    let second_root = tmp.path().join("second");
    git(&root, &[
        "worktree",
        "add",
        "-q",
        second_root.to_str().unwrap(),
        "-b",
        "second",
    ]);
    write(
        &second_root
            .join("mock")
            .join("lints")
            .join("probe_check.rs"),
        &failing_lint_file(),
    );
    let hold = tmp.path().join("hold");
    fs::create_dir_all(&hold).unwrap();
    Pair {
        _tmp: tmp,
        first: mock,
        second: second_root.join("mock"),
        hold,
    }
}

/// The engine of this tree with the lint-rules dependency by path, as the launcher hands it.
fn engine(mock: &Path, args: &[&str]) -> Command {
    let dep = dep_spec();
    let mut all = vec!["--mockspace-lint-rules-dep", dep.as_str()];
    all.extend_from_slice(args);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mockspace"));
    cmd.args(&all)
        .env("CARGO_TARGET_DIR", this_target())
        .env_remove("CARGO_BUILD_TARGET_DIR")
        .env(
            "GIT_CEILING_DIRECTORIES",
            mock.parent().and_then(Path::parent).unwrap_or(mock),
        )
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("PROBE_HOLD_DIR")
        .current_dir(mock);
    cmd
}

/// What a finished run said, standard output then standard error, and its code.
struct Ran {
    code: Option<i32>,
    text: String,
}

fn run(mock: &Path, args: &[&str]) -> Ran {
    let out = engine(mock, args).output().expect("the engine runs");
    Ran {
        code: out.status.code(),
        text: format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    }
}

/// A run held open by the driver: its output goes to a file, and it is released and killed when
/// the case ends however it ends, so a failing case leaves no test waiting.
struct Held {
    child: Child,
    log:   PathBuf,
    hold:  PathBuf,
}

impl Held {
    fn start(mock: &Path, hold: &Path, args: &[&str]) -> Held {
        let log = hold.join("held.log");
        let file = fs::File::create(&log).unwrap();
        let child = engine(mock, args)
            .env("PROBE_HOLD_DIR", hold)
            .stdout(Stdio::from(file.try_clone().unwrap()))
            .stderr(Stdio::from(file))
            .spawn()
            .expect("the engine runs");
        Held {
            child,
            log,
            hold: hold.to_path_buf(),
        }
    }

    fn text(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }

    /// Waits until the member test says it started, as long as `bound` and no longer.
    fn wait_for_the_test(&mut self, bound: Duration) {
        let until = Instant::now() + bound;
        while !self.hold.join("started").exists() {
            if let Ok(Some(status)) = self.child.try_wait() {
                panic!(
                    "the held run ended ({status}) before its member test started:\n{}",
                    self.text()
                );
            }
            assert!(
                Instant::now() < until,
                "the member test never started:\n{}",
                self.text()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn release(&self) {
        let _ = fs::write(self.hold.join("release"), "");
    }

    /// Releases the test and waits for the run, as long as `bound` and no longer.
    fn finish(mut self, bound: Duration) -> Ran {
        self.release();
        let until = Instant::now() + bound;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(
                Instant::now() < until,
                "the held run never ended:\n{}",
                self.text()
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        Ran {
            code: status.code(),
            text: self.text(),
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.release();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A lint verb of `mock` run to its end within `bound`, or the case fails saying it hung.
fn lint_verb_within(mock: &Path, bound: Duration) -> Ran {
    let mut child = engine(mock, &["--lint-only"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the engine runs");
    let until = Instant::now() + bound;
    loop {
        if child.try_wait().unwrap().is_some() {
            let out = child.wait_with_output().unwrap();
            return Ran {
                code: out.status.code(),
                text: format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
            };
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "the lint verb of the second worktree did not end while the first worktree's test run \
                 was held open: the test run holds the lock of the lint crate through its tests"
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

const BOUND: Duration = Duration::from_secs(900);

/// The case this exists for. The first worktree's test run is held open, the second's lint verb
/// ends meanwhile and rewrites the shared crate, and the first run tests its own lints all the
/// same.
#[test]
fn a_peer_writing_during_a_test_run_does_not_reach_it() {
    let p = pair("peer");
    // the dependency graph is built and both worktrees' libraries exist before the run is held,
    // so what the held run waits for is the member test and nothing slower
    assert_eq!(run(&p.first, &["--lint-only"]).code, Some(0));
    assert_eq!(run(&p.second, &["--lint-only"]).code, Some(0));

    let mut held = Held::start(&p.first, &p.hold, &["test", "--full"]);
    held.wait_for_the_test(BOUND);
    // a change to the second worktree's lint file, so its verb has a write and a build to do
    // while the first run holds on
    write(
        &p.second.join("lints").join("probe_check.rs"),
        &format!(
            "{}\n// changed while the first run was held\n",
            failing_lint_file()
        ),
    );
    let peer = lint_verb_within(&p.second, BOUND);
    assert_eq!(peer.code, Some(0), "{}", peer.text);
    let ran = held.finish(BOUND);

    assert_eq!(
        ran.code,
        Some(0),
        "the first worktree's run must pass:\n{}",
        ran.text
    );
    assert!(
        ran.text.contains(FIRST_TEST),
        "its own lint test must run:\n{}",
        ran.text
    );
    assert!(
        !ran.text.contains(SECOND_TEST),
        "the peer's lint test ran in it:\n{}",
        ran.text
    );
    assert!(
        !ran.text.contains("another worktree"),
        "it names another worktree:\n{}",
        ran.text
    );
}

/// The control of the case above, and of every case of the second worktree: the same run held
/// open with nothing written meanwhile passes, so a pass above is the copy's and not the driver's.
#[test]
fn a_held_test_run_with_no_peer_writing_passes() {
    let p = pair("held-alone");
    assert_eq!(run(&p.first, &["--lint-only"]).code, Some(0));
    let mut held = Held::start(&p.first, &p.hold, &["test", "--full"]);
    held.wait_for_the_test(BOUND);
    let ran = held.finish(BOUND);
    assert_eq!(ran.code, Some(0), "{}", ran.text);
    assert!(ran.text.contains(FIRST_TEST), "{}", ran.text);
}

/// A lint run in each worktree and then a test run in the first: the lint tree is the first's.
/// It passes on the tree as it stands, because a test run writes the crate at its start, and it
/// keeps passing; it holds that a test run is a writer, which breaks if the run starts to read
/// the shared crate without writing it.
#[test]
fn a_test_run_after_two_lint_runs_tests_its_own_lints() {
    let p = pair("two-lint-runs");
    assert_eq!(run(&p.first, &["--lint-only"]).code, Some(0));
    assert_eq!(run(&p.second, &["--lint-only"]).code, Some(0));
    let ran = run(&p.first, &["test", "--full"]);
    assert_eq!(ran.code, Some(0), "{}", ran.text);
    assert!(ran.text.contains(FIRST_TEST), "{}", ran.text);
    assert!(!ran.text.contains(SECOND_TEST), "{}", ran.text);
}

/// Both worktrees test their lints in turn, under the one target directory the engines are given.
/// The copy of each is a crate of its own, so the second to run is not found fresh from the first's
/// binary: the first passes its lint test, the second fails its own.
#[test]
fn worktrees_testing_in_turn_under_one_target_each_run_their_own_lints() {
    let p = pair("in-turn");
    // each worktree's lint run leaves its copy, the second's after the first's; then the first
    // tests, and the second's files are older than the build the first left
    assert_eq!(run(&p.first, &["--lint-only"]).code, Some(0));
    assert_eq!(run(&p.second, &["--lint-only"]).code, Some(0));
    let first = run(&p.first, &["test", "--full"]);
    assert_eq!(first.code, Some(0), "{}", first.text);
    assert!(first.text.contains(FIRST_TEST), "{}", first.text);
    assert!(!first.text.contains(SECOND_TEST), "{}", first.text);

    let second = run(&p.second, &["test", "--full"]);
    assert_ne!(
        second.code,
        Some(0),
        "the second worktree's own lint test fails:\n{}",
        second.text
    );
    assert!(second.text.contains(SECOND_TEST), "{}", second.text);
    assert!(
        !second.text.contains(FIRST_TEST),
        "the first worktree's binary was run:\n{}",
        second.text
    );
}

/// A copy is the one this run wrote. A worktree whose lint files are gone since a run that wrote
/// a copy has no lint crate to test, and the run says so and tests its other trees: a copy found
/// on disk by name would be a stale one tested as current.
#[test]
fn a_test_run_with_no_lint_files_tests_no_lints_tree() {
    let p = pair("no-lint-files");
    assert_eq!(run(&p.first, &["--lint-only"]).code, Some(0));
    let with = run(&p.first, &["test", "--full"]);
    assert_eq!(with.code, Some(0), "{}", with.text);
    assert!(
        with.text.contains("=== lints"),
        "the control: lint files, so a lints tree\n{}",
        with.text
    );

    fs::remove_file(p.first.join("lints").join("probe_check.rs")).unwrap();
    let without = run(&p.first, &["test", "--full"]);
    assert_eq!(without.code, Some(0), "{}", without.text);
    assert!(
        !without.text.contains("=== lints"),
        "a lints tree was tested with no lint file:\n{}",
        without.text
    );
    assert!(
        without.text.contains("tests are not in this run"),
        "{}",
        without.text
    );
}
