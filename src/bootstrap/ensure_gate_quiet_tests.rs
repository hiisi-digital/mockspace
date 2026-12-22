//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a run of the engine says and writes where it keeps the gate: nothing where the hooks are
//! current, and one line on every run for a hook file that is not the engine's.
//!
//! The runs are over a repository each test makes, through the function `ensure_gate` calls with
//! a sink for its lines, so what the engine would print is what the sink holds. The config home of
//! a test is its own scratch directory (`durable_hooks_dir`), never the machine's.

use std::collections::BTreeMap;
use std::process::Command;
use std::time::SystemTime;

use super::shook::test_shook_dir;
use super::*;

/// What stands at a path: a file's length, modification time and bytes, a directory's modification
/// time (which moves where an entry is made in it or taken out), a link's target.
#[derive(Debug, PartialEq)]
enum Entry {
    File(u64, SystemTime, Vec<u8>),
    Dir(SystemTime),
    Link(PathBuf),
}

/// Everything under `dir`: files, directories and links alike.
type Snapshot = BTreeMap<String, Entry>;

fn snapshot(dir: &Path) -> Snapshot {
    fn walk(root: &Path, at: &Path, out: &mut Snapshot) {
        let Ok(entries) = fs::read_dir(at) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).unwrap();
            let name = path.strip_prefix(root).unwrap().display().to_string();
            if meta.is_dir() {
                out.insert(name, Entry::Dir(meta.modified().unwrap()));
                walk(root, &path, out);
            } else if meta.is_symlink() {
                out.insert(name, Entry::Link(fs::read_link(&path).unwrap()));
            } else if meta.is_file() {
                out.insert(
                    name,
                    Entry::File(
                        meta.len(),
                        meta.modified().unwrap(),
                        fs::read(&path).unwrap(),
                    ),
                );
            }
        }
    }
    let mut out = Snapshot::new();
    walk(dir, dir, &mut out);
    out
}

// Mutation: leave directories and links out of the snapshot, as it did; a run that makes either
// then compares equal.
#[test]
fn the_snapshot_sees_a_directory_and_a_link_a_run_makes() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let before = snapshot(tmp.path());

    fs::create_dir(tmp.path().join("made")).unwrap();
    let with_dir = snapshot(tmp.path());
    assert_ne!(before, with_dir, "a directory made is seen");

    std::os::unix::fs::symlink("made", tmp.path().join("link")).unwrap();
    assert_ne!(with_dir, snapshot(tmp.path()), "a link made is seen");

    // control: nothing made, nothing seen
    assert_eq!(snapshot(tmp.path()), snapshot(tmp.path()));
}

/// A repository with a mock directory, and a directory whose `git-shook` refuses to run.
fn clone() -> (tempfile::TempDir, PathBuf, tempfile::TempDir) {
    let guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = guard.path().to_path_buf();
    let out = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .output()
        .unwrap();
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
    assert_eq!(
        repo_before,
        snapshot(root),
        "the second run wrote into the repository"
    );
    assert_eq!(
        home_before,
        snapshot(&durable()),
        "the second run wrote into the durable directory"
    );
    (first, second)
}

/// A directory whose `git-shook` stands in for the real one, for a machine that has none. The
/// engine reads three things of git-shook: that `version` answers, the entries `install --only`
/// makes for the events of the manifest it was told, and the hooks path it sets. The stand-in makes
/// those and nothing else.
fn stand_in_for_git_shook() -> tempfile::TempDir {
    let bin = mockspace_manifest::scratch::tempdir().unwrap();
    let script = r##"#!/bin/sh
case "$1" in
    version) exit 0 ;;
    install) ;;
    *) exit 1 ;;
esac
gd=$(git rev-parse --absolute-git-dir) || exit 1
sd="$gd/shook"
mkdir -p "$sd/hooks"
name=00-mockspace
sed -n 's/^\[hooks\.\(.*\)\]$/\1/p' "$sd/manifests/$name.toml" | while read -r event; do
    mkdir -p "$sd/entries/$event"
    : > "$sd/entries/$event/$name"
done
git config --local core.hooksPath "$sd/hooks"
"##;
    crate::test_exec::write_executable(&bin.path().join("git-shook"), script);
    bin
}

// Mutation: register on every run where git-shook holds the key (`true ||` before
// `shook::is_registered`); the second run then writes the manifest again.
//
// Run over the stand-in always, so it asserts wherever it runs, and over the real git-shook where
// the machine has it.
#[test]
fn a_run_that_finds_the_hooks_current_writes_nothing_and_says_nothing_where_git_shook_runs() {
    let stand_in = stand_in_for_git_shook();
    let mut shooks = vec![stand_in.path().to_path_buf()];
    shooks.extend(test_shook_dir());

    for shook in shooks {
        let (_g, root, _bin) = clone();

        let (first, second) = the_second_run(&root, Some(&shook));

        assert!(
            first
                .iter()
                .any(|l| l.contains("registered with git-shook, which took core.hooksPath")),
            "control: the first run registers the gate with {} and says so: {first:?}",
            shook.display()
        );
        assert!(
            second.is_empty(),
            "the second run says nothing with {}: {second:?}",
            shook.display()
        );
    }
}

// Mutation: activate on every run where the gate holds the key (`|| true` after `shook::runs`).
#[test]
fn a_run_that_finds_the_hooks_current_writes_nothing_and_says_nothing_where_it_does_not() {
    let (_g, root, bin) = clone();

    let (first, second) = the_second_run(&root, Some(bin.path()));

    assert!(
        first
            .iter()
            .any(|l| l.contains("git shook does not run here")),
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

        let lines: Vec<_> = said
            .iter()
            .filter(|l| l.contains("pre-commit") && l.contains("left as it is"))
            .collect();
        assert_eq!(lines.len(), 1, "the {run} run says it once: {said:?}");
        assert_eq!(
            fs::read_to_string(&own).unwrap(),
            "#!/bin/sh\necho somebody else's\n",
            "the {run} run leaves the file"
        );
    }
}
