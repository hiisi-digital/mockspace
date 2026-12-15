//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The index as a generated file in no commit: it lists every run there is,
//! it is rebuilt whole over a stale copy, and with it ignored two result
//! branches cut from one trunk merge with no conflict while a run changes no
//! tracked file outside its run directory. Each git case has its control, the
//! same steps with the index tracked, which must fail the way the tracked
//! index used to.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

const M: &str = "linux-x86_64-c4-bare-amd";
const M2: &str = "macos-aarch64-c8-bare-apple";
const BENCH_TREE: &str = "mock/benches";

/// One run directory the way the harness leaves it: a report and a summary.
fn run(results: &Path, bench: &str, sweep: &str, n: usize, machine: &str, run: &str) -> PathBuf {
    let cell = layout::Cell { sweep: sweep.into(), n: n as u64 };
    let dir = results.join(layout::run_rel(bench, &cell, machine, run));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(layout::REPORT_FILE), "# f\n").unwrap();
    let e = crate::history::HistoryEntry {
        timestamp:  1,
        git_commit: "a".into(),
        benchmark:  format!("{sweep}_n{n}"),
        variant:    "fnv1a".into(),
        n,
        mode:       "warm".into(),
        median_ns:  10.0,
        ci_lo_ns:   10.0,
        ci_hi_ns:   10.0,
    };
    std::fs::write(dir.join(layout::SUMMARY_FILE), crate::history::render_summary(&[e])).unwrap();
    dir
}

fn link(bench: &str, cell: &str, machine: &str, run: &str) -> String {
    format!("({bench}/{cell}/{machine}/{run}/report.md)")
}

/// Every run under `results/`, of every bench, cell and machine class, is
/// linked; a run directory taken away is gone from the next index, so the
/// list is read from the tree and not kept.
#[test]
fn the_generated_index_lists_every_run_that_is_there() {
    let results = mockspace_manifest::scratch::held();
    let runs = [
        ("hash", "hash", 64, M, "20261114T000000Z-a"),
        ("hash", "hash", 64, M, "20261115T000000Z-b"),
        ("hash", "hash", 64, M2, "20261115T000000Z-c"),
        ("hash", "hash", 128, M, "20261116T000000Z-d"),
        ("lock", "room", 7, M2, "20261117T000000Z-e"),
    ];
    for (b, s, n, m, r) in runs {
        run(&results, b, s, n, m, r);
    }
    let path = write_index(&results).unwrap().expect("a results tree writes an index");
    assert_eq!(path, results.join(layout::INDEX_FILE));
    let md = std::fs::read_to_string(&path).unwrap();
    for (b, s, n, m, r) in runs {
        let l = link(b, &format!("{s}_n{n}"), m, r);
        assert!(md.contains(&l), "{l} is not listed:\n{md}");
    }
    // Control: the list follows the tree.
    let gone = results.join(layout::run_rel("lock", &layout::Cell { sweep: "room".into(), n: 7 }, M2, "20261117T000000Z-e"));
    std::fs::remove_dir_all(gone).unwrap();
    write_index(&results).unwrap();
    let md = std::fs::read_to_string(&path).unwrap();
    assert!(!md.contains("20261117T000000Z-e"), "a run no longer there is still listed:\n{md}");
}

/// A copy left from an earlier state of the tree, naming a run that is not
/// there and missing one that is, is replaced whole by the next write, and
/// nothing of it survives.
#[test]
fn a_stale_generated_copy_is_rebuilt_and_never_trusted() {
    let results = mockspace_manifest::scratch::held();
    run(&results, "hash", "hash", 64, M, "20261115T000000Z-real");
    let index = results.join(layout::INDEX_FILE);
    std::fs::write(
        &index,
        "# Bench Results Index\n\n## hash/hash_n64\n\nLatest: `20261101T000000Z-ghost`\n\n\
         - [20261101T000000Z-ghost](hash/hash_n64/linux-x86_64-c4-bare-amd/20261101T000000Z-ghost/report.md)\n",
    )
    .unwrap();
    // Control: the stale copy lacks the real run and names the ghost.
    let before = std::fs::read_to_string(&index).unwrap();
    assert!(!before.contains("20261115T000000Z-real") && before.contains("ghost"));
    write_index(&results).unwrap();
    let md = std::fs::read_to_string(&index).unwrap();
    assert!(md.contains(&link("hash", "hash_n64", M, "20261115T000000Z-real")), "{md}");
    assert!(!md.contains("ghost"), "the stale copy survived:\n{md}");
}

fn git(dir: &Path, args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    for (k, _) in std::env::vars() {
        if k.starts_with("GIT_") {
            cmd.env_remove(k);
        }
    }
    cmd.output().unwrap_or_else(|e| panic!("git {args:?}: {e}"))
}

fn git_ok(dir: &Path, args: &[&str]) {
    let out = git(dir, args);
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A repository whose trunk holds one run, with nothing of the index in its
/// `.gitignore`: the write keeps the index out by the clone's exclude line. For
/// the control the trunk tracks the index all the same, as a repository did
/// before, which no ignore line undoes.
fn trunk(ignored: bool) -> (PathBuf, PathBuf) {
    let root = mockspace_manifest::scratch::held();
    let results = root.join(BENCH_TREE).join(layout::RESULTS_DIR);
    git_ok(&root, &["init", "-q", "-b", "dev"]);
    for kv in [["user.email", "t@example.com"], ["user.name", "t"], ["commit.gpgsign", "false"]] {
        git_ok(&root, &["config", kv[0], kv[1]]);
    }
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    run(&results, "levels", "room", 7, M2, "20261214T182715Z-first");
    write_index(&results).unwrap();
    git_ok(&root, &["add", ".gitignore", BENCH_TREE]);
    if !ignored {
        git_ok(&root, &["add", "-f", &format!("{BENCH_TREE}/{}/{}", layout::RESULTS_DIR, layout::INDEX_FILE)]);
    }
    git_ok(&root, &["commit", "-q", "-m", "trunk"]);
    (root, results)
}

/// What a bench node does: a branch from the trunk, one run, the index the
/// run writes, and a commit of the bench tree as git sees it.
fn result_branch(root: &Path, results: &Path, name: &str, run_id: &str) {
    git_ok(root, &["checkout", "-q", "-b", name, "dev"]);
    run(results, "levels", "room", 7, M2, run_id);
    run(results, "levels", "room", 8, M2, run_id);
    write_index(results).unwrap();
    git_ok(root, &["add", BENCH_TREE]);
    git_ok(root, &["commit", "-q", "-m", name]);
    git_ok(root, &["checkout", "-q", "dev"]);
}

/// Merge each branch onto the trunk in turn; whether every merge was clean.
fn merge_all(ignored: bool) -> bool {
    let (root, results) = trunk(ignored);
    let ids = ["20261214T193148Z-a", "20261214T193156Z-b", "20261214T200816Z-c"];
    for (i, id) in ids.iter().enumerate() {
        result_branch(&root, &results, &format!("bench/{i}"), id);
    }
    ids.iter().enumerate().all(|(i, _)| git(&root, &["merge", "-q", "--no-edit", &format!("bench/{i}")]).status.success())
}

/// Three result branches cut from one trunk commit, each adding its own run
/// and writing the index, merge one after the other with no conflict when the
/// index is kept out of git by its write. Control: a trunk that tracks the
/// index, where the second merge conflicts in it.
#[test]
fn result_branches_cut_from_one_trunk_merge_with_no_conflict() {
    assert!(merge_all(true), "a result branch conflicted with the index ignored");
    assert!(!merge_all(false), "control: the tracked index should conflict");
}

/// After a run on a clean trunk, every path git reports changed or new lies
/// inside the run's own directories. Control: with the index tracked, the
/// index is among them.
#[test]
fn a_run_changes_no_tracked_file_outside_its_run_directory() {
    let outside = |ignored: bool| -> Vec<String> {
        let (root, results) = trunk(ignored);
        let a = run(&results, "levels", "room", 7, M2, "20261215T000000Z-new");
        let b = run(&results, "levels", "room", 8, M2, "20261215T000000Z-new");
        write_index(&results).unwrap();
        let out = git(&root, &["status", "--porcelain=v1", "--untracked-files=all"]);
        let rel = |p: &Path| p.strip_prefix(&root).unwrap().display().to_string();
        let (a, b) = (rel(&a), rel(&b));
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l[3 ..].to_string())
            .filter(|p| !p.starts_with(&a) && !p.starts_with(&b))
            .collect()
    };
    assert_eq!(outside(true), Vec::<String>::new());
    assert_eq!(outside(false), [format!("{BENCH_TREE}/{}/{}", layout::RESULTS_DIR, layout::INDEX_FILE)]);
}

/// Each write keeps the index out of git by one line in the clone's own
/// `info/exclude`, which is not a tracked file: written once however often
/// the index is, and nothing at all outside a git clone.
#[test]
fn the_write_keeps_the_index_out_of_git_by_one_exclude_line() {
    let (root, results) = trunk(true);
    write_index(&results).unwrap();
    write_index(&results).unwrap();
    let exclude = std::fs::read_to_string(root.join(".git/info/exclude")).unwrap();
    let line = layout::index_ignore_line(Path::new(BENCH_TREE));
    assert_eq!(exclude.lines().filter(|l| *l == line).count(), 1, "{exclude}");
    let ls = git(&root, &["ls-files", "--", ".git"]);
    assert!(ls.stdout.is_empty(), "the exclude file is tracked");
    // Control: the line is what keeps it out; without it git sees the index.
    std::fs::write(root.join(".git/info/exclude"), "").unwrap();
    let out = git(&root, &["status", "--porcelain=v1", "--untracked-files=all"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains(layout::INDEX_FILE));
}
