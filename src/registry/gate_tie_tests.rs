//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What ties a run to its code, over a repository of its own, and the gate over the runs this
//! repository commits.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::gate::{Run, gate, read_runs};
use super::gate_tie::{changed_since, narrowed_lock};
use super::keeper::KEEPER_RUN;

const LOCK: &str = r#"version = 4

[[package]]
name = "arm"
version = "0.1.0"
dependencies = ["encoder", "digest 0.10.7"]

[[package]]
name = "encoder"
version = "1.0.0"
source = "registry+https://example.test/index"
checksum = "aa"
dependencies = ["digest 0.10.7"]

[[package]]
name = "digest"
version = "0.10.7"
source = "registry+https://example.test/index"
checksum = "bb"

[[package]]
name = "digest"
version = "0.9.0"
source = "registry+https://example.test/index"
checksum = "dd"

[[package]]
name = "unrelated"
version = "2.0.0"
source = "registry+https://example.test/index"
checksum = "cc"
"#;

fn seeds() -> BTreeSet<String> {
    ["arm".to_string()].into()
}

fn names(lock: &str) -> Vec<String> {
    narrowed_lock(lock, &seeds())
        .into_iter()
        .map(|(n, _)| n)
        .collect()
}

#[test]
fn a_lock_is_narrowed_to_the_packages_the_bench_resolves_to() {
    assert_eq!(names(LOCK), vec![
        "arm 0.1.0",
        "digest 0.10.7",
        "encoder 1.0.0"
    ]);
}

#[test]
fn a_bump_of_a_crate_the_bench_does_not_build_leaves_its_lock_entries_as_they_were() {
    let bumped = LOCK
        .replace("checksum = \"cc\"", "checksum = \"c2\"")
        .replace(
            "\"digest\"\nversion = \"0.9.0\"",
            "\"digest\"\nversion = \"0.9.1\"",
        );
    assert_ne!(bumped, LOCK);
    assert_eq!(
        narrowed_lock(&bumped, &seeds()),
        narrowed_lock(LOCK, &seeds())
    );
}

#[test]
fn a_bump_of_a_crate_the_bench_builds_changes_its_lock_entries() {
    for (from, to) in [
        ("checksum = \"bb\"", "checksum = \"b2\""),
        ("checksum = \"aa\"", "checksum = \"a2\""),
        (
            "source = \"registry+https://example.test/index\"\nchecksum = \"bb\"",
            "source = \"registry+https://other.test/index\"\nchecksum = \"bb\"",
        ),
    ] {
        let bumped = LOCK.replacen(from, to, 1);
        assert_ne!(bumped, LOCK, "{from}");
        assert_ne!(
            narrowed_lock(&bumped, &seeds()),
            narrowed_lock(LOCK, &seeds()),
            "{from}"
        );
    }
}

// ── a repository of its own ──

fn write(p: &Path, s: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, s).unwrap();
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repository holding a bench `b`, another bench `other`, and a lock, committed once.
fn repo() -> (tempfile::TempDir, PathBuf, String) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    git(&root, &["init", "-q"]);
    write(&root.join("mock/benches/b/bench.toml"), "name = \"b\"\n");
    write(
        &root.join("mock/benches/b/arms/a/src/lib.rs"),
        "pub fn f() {}\n",
    );
    write(
        &root.join("mock/benches/b/arms/a/Cargo.toml"),
        "[package]\nname = \"arm\"\nversion = \"0.1.0\"\n\n[dependencies]\nencoder = \"1\"\n",
    );
    write(
        &root.join("mock/benches/other/bench.toml"),
        "name = \"other\"\n",
    );
    write(
        &root.join("mock/benches/other/arms/o/src/lib.rs"),
        "pub fn o() {}\n",
    );
    write(&root.join("Cargo.lock"), LOCK);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    (tmp, root, head)
}

fn changed(root: &Path, commit: &str) -> Vec<String> {
    changed_since(root, Path::new("mock"), Path::new("mock/benches/b"), commit).unwrap()
}

#[test]
fn a_tree_that_is_the_commit_changed_nothing() {
    let (_t, root, head) = repo();
    assert_eq!(changed(&root, &head), Vec::<String>::new());
}

#[test]
fn an_edit_of_a_file_the_bench_is_built_from_is_named() {
    let (_t, root, head) = repo();
    write(
        &root.join("mock/benches/b/arms/a/src/lib.rs"),
        "pub fn f() { 1; }\n",
    );
    assert_eq!(changed(&root, &head), vec![
        "mock/benches/b/arms/a/src/lib.rs"
    ]);
}

#[test]
fn an_edit_of_another_bench_is_no_change_of_this_one() {
    let (_t, root, head) = repo();
    write(
        &root.join("mock/benches/other/arms/o/src/lib.rs"),
        "pub fn o() { 1; }\n",
    );
    assert_eq!(changed(&root, &head), Vec::<String>::new());
}

#[test]
fn a_bump_of_an_unrelated_crate_in_the_lock_is_no_change_and_one_of_a_built_crate_is() {
    let (_t, root, head) = repo();
    write(
        &root.join("Cargo.lock"),
        &LOCK.replace("checksum = \"cc\"", "checksum = \"c2\""),
    );
    assert_eq!(changed(&root, &head), Vec::<String>::new());
    write(
        &root.join("Cargo.lock"),
        &LOCK.replace("checksum = \"bb\"", "checksum = \"b2\""),
    );
    assert_eq!(changed(&root, &head).len(), 1);
}

/// A manifest of the repository's own package, at the root, taking `unrelated` as a dependency,
/// committed on top of [`repo`]. The bench builds none of it.
fn repo_with_a_root_package() -> (tempfile::TempDir, PathBuf, String) {
    let (tmp, root, _) = repo();
    write(
        &root.join("Cargo.toml"),
        "[package]\nname = \"rootpkg\"\nversion = \"0.1.0\"\n\n[dependencies]\nunrelated = \"2\"\n",
    );
    git(&root, &["add", "Cargo.toml"]);
    git(&root, &["commit", "-q", "-m", "second"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    (tmp, root, head)
}

#[test]
fn a_bump_of_a_crate_only_the_root_package_takes_is_no_change_of_the_bench() {
    let (_t, root, head) = repo_with_a_root_package();
    assert_eq!(changed(&root, &head), Vec::<String>::new());
    write(
        &root.join("Cargo.lock"),
        &LOCK.replace("checksum = \"cc\"", "checksum = \"c2\""),
    );
    assert_eq!(changed(&root, &head), Vec::<String>::new());
    write(
        &root.join("Cargo.lock"),
        &LOCK.replace("checksum = \"bb\"", "checksum = \"b2\""),
    );
    assert_eq!(changed(&root, &head).len(), 1);
}

#[test]
fn a_commit_the_repository_does_not_hold_is_one_change_that_says_so() {
    let (_t, root, _head) = repo();
    let said = changed(&root, "0123456");
    assert_eq!(said.len(), 1);
    assert!(said[0].contains("not in this repository"));
}

// ── the runs this repository commits ──

/// The commit a run directory is named for.
fn commit_of(run: &str) -> &str {
    run.trim_end_matches("-dirty")
        .split_once('-')
        .map_or(run, |(_, commit)| commit)
}

fn declared_points(bench_toml: &str) -> Vec<usize> {
    let doc: toml_edit::DocumentMut = bench_toml.parse().expect("the bench's config parses");
    doc["points"]
        .as_array()
        .expect("the bench declares its points")
        .iter()
        .filter_map(|p| p.as_integer().map(|n| n as usize))
        .collect()
}

#[test]
fn the_tie_of_the_repositorys_bench_holds_the_manifests_generated_for_its_arms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let held = super::gate_tie::measured(
        root,
        &root.join("mock"),
        &root.join("mock/benches/registry-cold"),
    )
    .unwrap();
    let labels: Vec<&String> = held
        .keys()
        .filter(|l| l.starts_with("generated/"))
        .collect();
    assert!(
        labels.iter().any(|l| l.contains("registry-cold")),
        "the generated manifests of the bench's arms are among its inputs: {labels:?}"
    );
}

/// What git itself reports as changed under `repo`, as paths relative to it.
fn reported_by_git(repo: &Path) -> Vec<String> {
    // read untrimmed: the first line of a file only the work tree changed begins with a space
    let out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(out.status.success(), "git status in {}", repo.display());
    let out = String::from_utf8(out.stdout).unwrap();
    out.lines()
        .filter_map(|l| l.get(3 ..))
        .map(|p| p.trim_matches('"').to_string())
        .collect()
}

/// The tie's list of changes since the commit this tree is at names only what git reports: over
/// the repository's own bench, a file among the changes is one git lists as changed, and where git
/// lists nothing the list is empty, so the copy of a commit taken out for the comparison and the
/// texts generated from it cannot differ on their own.
#[test]
fn the_changes_since_a_commit_name_only_what_git_reports_as_changed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let reported = reported_by_git(root);
    let changed = changed_since(
        root,
        Path::new("mock"),
        Path::new("mock/benches/registry-cold"),
        "HEAD",
    )
    .unwrap();
    if reported.is_empty() {
        assert_eq!(changed, Vec::<String>::new(), "git reports no change");
    }
    // A clone of the commit is clean by construction, whatever state this tree is in, and sits at
    // another path than the copy the comparison takes out.
    let there = mockspace_manifest::scratch::tempdir().unwrap();
    let clone = there.path().join("clone");
    let cloned = Command::new("git")
        .args(["clone", "-q"])
        .arg(root)
        .arg(&clone)
        .status()
        .unwrap();
    assert!(cloned.success(), "git clones the repository");
    assert_eq!(
        reported_by_git(&clone),
        Vec::<String>::new(),
        "control: a clone is clean"
    );
    assert_eq!(
        changed_since(
            &clone,
            Path::new("mock"),
            Path::new("mock/benches/registry-cold"),
            "HEAD"
        )
        .unwrap(),
        Vec::<String>::new(),
        "nothing differs between a clean clone and the commit it is at"
    );
    for label in &changed {
        let is_text_or_lock = label.starts_with("generated/") || label.contains(": ");
        if is_text_or_lock {
            assert!(
                !reported.is_empty(),
                "{label} differs while git reports no change"
            );
        } else {
            assert!(
                reported
                    .iter()
                    .any(|p| p == label || (p.ends_with('/') && label.starts_with(p.as_str()))),
                "{label} is named as changed and git does not report it: {reported:?}"
            );
        }
    }
}

/// The constant of the engine names a run exactly where the runs committed pass the gate: where it
/// names none, no run that counts passes, and where it names one, that run still counts and the
/// gate passes it, the ref arms as the constant says.
#[test]
fn the_constant_names_a_run_where_and_only_where_the_committed_runs_pass_the_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bench = Path::new("mock/benches/registry-cold");
    let points =
        declared_points(&std::fs::read_to_string(root.join(bench).join("bench.toml")).unwrap());
    let mut runs: Vec<Run> = read_runs(&root.join("mock/benches/results"), "registry-cold");
    for run in runs.iter_mut().filter(|r| !r.dirty) {
        run.changed = changed_since(root, Path::new("mock"), bench, commit_of(&run.name)).unwrap();
    }
    let verdict = gate(&runs, &points);
    match KEEPER_RUN {
        None => {
            assert!(
                verdict.is_err(),
                "a run that counts passes the gate, so the constant names it: {runs:?}"
            );
        },
        Some(named) => {
            let run = runs
                .iter()
                .find(|r| r.name == named.name)
                .expect("the named run is committed");
            assert!(
                run.counts(),
                "the run {} no longer counts: these inputs of the registry bench changed since it, {:?}. \
                 Run `registry-cold` again and commit the run, or name no run in the constant.",
                named.name,
                run.changed
            );
            let accepted = verdict.expect("the named run passes the gate");
            assert_eq!(accepted.ref_arms, named.holds_ref_arms);
        },
    }
}
