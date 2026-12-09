//! What a run of the engine says and writes where it keeps the gate: nothing where the hooks are
//! current, and one line on every run for a hook file that is not the engine's.
//!
//! The runs are over a repository each test makes, through the function `ensure_gate` calls with
//! a sink for its lines, so what the engine would print is what the sink holds. The config home of
//! a test is its own scratch directory (`durable_hooks_dir`), never the machine's.

use std::collections::BTreeMap;
use std::process::Command;
use std::time::SystemTime;

use super::*;
use super::shook::test_shook_dir;

/// Everything under `dir`: each file's length, modification time and bytes.
type Snapshot = BTreeMap<String, (u64, SystemTime, Vec<u8>)>;

fn snapshot(dir: &Path) -> Snapshot {
    fn walk(root: &Path, at: &Path, out: &mut Snapshot) {
        let Ok(entries) = fs::read_dir(at) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).unwrap();
            if meta.is_dir() {
                walk(root, &path, out);
            } else if meta.is_file() {
                let name = path.strip_prefix(root).unwrap().display().to_string();
                out.insert(name, (meta.len(), meta.modified().unwrap(), fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Snapshot::new();
    walk(dir, dir, &mut out);
    out
}

/// A repository with a mock directory, and a directory whose `git-shook` refuses to run.
fn clone() -> (tempfile::TempDir, PathBuf, tempfile::TempDir) {
    let guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = guard.path().to_path_buf();
    let out = Command::new("git").args(["init", "-q"]).current_dir(&root).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    fs::create_dir_all(root.join("mock/crates")).unwrap();
    fs::write(root.join("mockspace.toml"), "").unwrap();
    let bin = mockspace_manifest::scratch::tempdir().unwrap();
    crate::test_exec::write_executable(&bin.path().join("git-shook"), "#!/bin/sh\nexit 1\n");
    (guard, root, bin)
}

fn gate(root: &Path, on_path: Option<&Path>) -> Vec<String> {
    let mock = root.join("mock");
    let mut said = Vec::new();
    ensure_gate_in(
        root,
        &mock,
        &[mock.join("crates")],
        crate::config::DEFAULT_NUKE_MARKER,
        &root.join("mockspace.toml"),
        on_path,
        &mut |line| said.push(line.to_string()),
    );
    said
}

fn durable() -> PathBuf {
    durable_hooks_dir().expect("the test config home")
}

/// Two runs over one repository: what the first said, and whether the second said or wrote anything.
fn the_second_run(root: &Path, on_path: Option<&Path>) -> (Vec<String>, Vec<String>) {
    let first = gate(root, on_path);
    let (repo_before, home_before) = (snapshot(root), snapshot(&durable()));
    let second = gate(root, on_path);
    assert_eq!(repo_before, snapshot(root), "the second run wrote into the repository");
    assert_eq!(home_before, snapshot(&durable()), "the second run wrote into the durable directory");
    (first, second)
}

// Mutation: register on every run where git-shook holds the key (`true ||` before
// `shook::is_registered`); the second run then writes the manifest again.
#[test]
fn a_run_that_finds_the_hooks_current_writes_nothing_and_says_nothing_where_git_shook_runs() {
    let Some(shook) = test_shook_dir() else {
        eprintln!("SKIPPED: git shook is not found");
        return;
    };
    let (_g, root, _bin) = clone();

    let (first, second) = the_second_run(&root, Some(&shook));

    assert!(!first.is_empty(), "control: the first run sets the gate up and says so: {first:?}");
    assert!(second.is_empty(), "the second run says nothing: {second:?}");
}

// Mutation: activate on every run where the gate holds the key (`|| true` after `shook::runs`).
#[test]
fn a_run_that_finds_the_hooks_current_writes_nothing_and_says_nothing_where_it_does_not() {
    let (_g, root, bin) = clone();

    let (first, second) = the_second_run(&root, Some(bin.path()));

    assert!(
        first.iter().any(|l| l.contains("git shook does not run here")),
        "control: the first run takes the key itself and says why: {first:?}"
    );
    assert!(second.is_empty(), "the second run says nothing: {second:?}");
}

#[test]
fn a_hook_file_that_is_not_the_engines_is_said_on_every_run_and_left_as_it_is() {
    let (_g, root, bin) = clone();
    gate(&root, Some(bin.path()));
    let own = generated_hooks_dir(&root.join("mock")).join("pre-commit");
    fs::write(&own, "#!/bin/sh\necho somebody else's\n").unwrap();

    for run in ["first", "second"] {
        let said = gate(&root, Some(bin.path()));

        let lines: Vec<_> = said.iter().filter(|l| l.contains("pre-commit") && l.contains("left as it is")).collect();
        assert_eq!(lines.len(), 1, "the {run} run says it once: {said:?}");
        assert_eq!(
            fs::read_to_string(&own).unwrap(),
            "#!/bin/sh\necho somebody else's\n",
            "the {run} run leaves the file"
        );
    }
}
