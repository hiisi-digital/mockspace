//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The index as a generated file in no commit: it lists every run there is,
//! it is rebuilt whole over a stale copy, it is ignored by the results
//! directory's own ignore file and nothing in the clone's git directory, two
//! result branches cut from one trunk merge with no conflict, a run changes
//! no tracked file outside its run directory, and a tracked index is reported.
//! Each git case has its control, the same steps with the index tracked.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

const M: &str = "linux-x86_64-c4-bare-amd";
const M2: &str = "macos-aarch64-c8-bare-apple";
const BENCH_TREE: &str = "mock/benches";

/// One run directory the way the harness leaves it: a report and a summary.
fn run(results: &Path, bench: &str, sweep: &str, n: usize, machine: &str, run: &str) -> PathBuf {
    let cell = layout::Cell {
        sweep: sweep.into(),
        n:     n as u64,
    };
    let dir = results.join(layout::run_rel(bench, &cell, machine, run));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(layout::REPORT_FILE), "# f\n").unwrap();
    let e = crate::history::HistoryEntry {
        timestamp: 1,
        git_commit: "a".into(),
        benchmark: format!("{sweep}_n{n}"),
        variant: "fnv1a".into(),
        n,
        mode: "warm".into(),
        median_ns: 10.0,
        ci_lo_ns: 10.0,
        ci_hi_ns: 10.0,
    };
    std::fs::write(
        dir.join(layout::SUMMARY_FILE),
        crate::history::render_summary(&[e]),
    )
    .unwrap();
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
    let path = write_index(&results)
        .unwrap()
        .expect("a results tree writes an index")
        .path;
    assert_eq!(path, results.join(layout::INDEX_FILE));
    let md = std::fs::read_to_string(&path).unwrap();
    for (b, s, n, m, r) in runs {
        let l = link(b, &format!("{s}_n{n}"), m, r);
        assert!(md.contains(&l), "{l} is not listed:\n{md}");
    }
    // Control: the list follows the tree.
    let gone = results.join(layout::run_rel(
        "lock",
        &layout::Cell {
            sweep: "room".into(),
            n:     7,
        },
        M2,
        "20261117T000000Z-e",
    ));
    std::fs::remove_dir_all(gone).unwrap();
    write_index(&results).unwrap();
    let md = std::fs::read_to_string(&path).unwrap();
    assert!(
        !md.contains("20261117T000000Z-e"),
        "a run no longer there is still listed:\n{md}"
    );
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
    assert!(
        md.contains(&link("hash", "hash_n64", M, "20261115T000000Z-real")),
        "{md}"
    );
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
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn index_rel() -> String {
    format!(
        "{BENCH_TREE}/{}/{}",
        layout::RESULTS_DIR,
        layout::INDEX_FILE
    )
}

/// How the trunk holds the index when the result branches are cut from it.
#[derive(Clone, Copy)]
enum Trunk {
    /// The index written and ignored, the ignore file committed.
    Ignored,
    /// One run committed and no index ever written: neither the index nor the
    /// ignore file is on the trunk, so each branch adds the ignore file.
    Fresh,
    /// The index tracked, as a repository did before: the control.
    Tracked,
}

/// A repository whose trunk holds one run, with nothing of the index in its
/// root `.gitignore`.
fn trunk(how: Trunk) -> (PathBuf, PathBuf) {
    let root = mockspace_manifest::scratch::held();
    let results = root.join(BENCH_TREE).join(layout::RESULTS_DIR);
    git_ok(&root, &["init", "-q", "-b", "dev"]);
    for kv in [["user.email", "t@example.com"], ["user.name", "t"], ["commit.gpgsign", "false"]] {
        git_ok(&root, &["config", kv[0], kv[1]]);
    }
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    run(&results, "levels", "room", 7, M2, "20261214T182715Z-first");
    if !matches!(how, Trunk::Fresh) {
        write_index(&results).unwrap();
    }
    git_ok(&root, &["add", ".gitignore", BENCH_TREE]);
    if matches!(how, Trunk::Tracked) {
        git_ok(&root, &["add", "-f", &index_rel()]);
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
fn merge_all(how: Trunk) -> bool {
    let (root, results) = trunk(how);
    let ids = ["20261214T193148Z-a", "20261214T193156Z-b", "20261214T200816Z-c"];
    for (i, id) in ids.iter().enumerate() {
        result_branch(&root, &results, &format!("bench/{i}"), id);
    }
    ids.iter().enumerate().all(|(i, _)| {
        git(&root, &["merge", "-q", "--no-edit", &format!("bench/{i}")])
            .status
            .success()
    })
}

/// Three result branches cut from one trunk commit, each adding its own run
/// and writing the index, merge one after the other with no conflict, whether
/// the trunk carries the ignore file or each branch adds it. Control: a trunk
/// that tracks the index, where the second merge conflicts in it.
#[test]
fn result_branches_cut_from_one_trunk_merge_with_no_conflict() {
    assert!(
        merge_all(Trunk::Ignored),
        "a result branch conflicted with the index ignored"
    );
    assert!(
        merge_all(Trunk::Fresh),
        "two branches that each add the ignore file conflicted"
    );
    assert!(
        !merge_all(Trunk::Tracked),
        "control: the tracked index should conflict"
    );
}

/// A branch cut while the trunk tracked the index, merged after the trunk took
/// it out of git, stops on the index alone, as a modify/delete, and on no run
/// file: keeping the removal is the whole of its resolution.
#[test]
fn a_branch_cut_while_the_index_was_tracked_stops_on_the_index_alone() {
    let (root, results) = trunk(Trunk::Tracked);
    result_branch(&root, &results, "bench/old", "20261214T193148Z-old");
    git_ok(&root, &["rm", "-q", "--cached", &index_rel()]);
    git_ok(&root, &["add", BENCH_TREE]);
    git_ok(&root, &["commit", "-q", "-m", "untrack"]);
    let merged = git(&root, &["merge", "-q", "--no-edit", "bench/old"]);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert!(!merged.status.success(), "the merge stops");
    assert_eq!(
        String::from_utf8_lossy(&unmerged.stdout).trim(),
        index_rel()
    );
    git_ok(&root, &["rm", "-q", "--cached", &index_rel()]);
    git_ok(&root, &["commit", "-q", "--no-edit"]);
    let ls = git(&root, &["ls-files", "--", &index_rel()]);
    assert!(ls.stdout.is_empty(), "the index came back into git");
}

/// After a run on a clean trunk, every path git reports changed or new lies
/// inside the run's own directories, but for the ignore file a first run adds
/// where the trunk has none. Control: with the index tracked, the index is
/// among them.
#[test]
fn a_run_changes_no_tracked_file_outside_its_run_directory() {
    let outside = |how: Trunk| -> Vec<String> {
        let (root, results) = trunk(how);
        let a = run(&results, "levels", "room", 7, M2, "20261215T000000Z-new");
        let b = run(&results, "levels", "room", 8, M2, "20261215T000000Z-new");
        write_index(&results).unwrap();
        let out = git(&root, &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
        ]);
        let rel = |p: &Path| p.strip_prefix(&root).unwrap().display().to_string();
        let (a, b) = (rel(&a), rel(&b));
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l[3 ..].to_string())
            .filter(|p| !p.starts_with(&a) && !p.starts_with(&b))
            .collect()
    };
    assert_eq!(outside(Trunk::Ignored), Vec::<String>::new());
    assert_eq!(
        outside(Trunk::Fresh),
        [format!(
            "{BENCH_TREE}/{}/{}",
            layout::RESULTS_DIR,
            layout::GITIGNORE_FILE
        )],
        "a first run on a trunk without it adds the ignore file and nothing else"
    );
    assert_eq!(outside(Trunk::Tracked), [index_rel()]);
}

/// The write keeps the index out of git by the results directory's own
/// ignore file and touches nothing of the clone's git directory: a line a data
/// ref instance wrote to `info/exclude` stays byte for byte. Outside a git
/// clone the write is the same.
#[test]
fn the_write_ignores_the_index_by_the_results_ignore_file_alone() {
    let (root, results) = trunk(Trunk::Fresh);
    let exclude = root.join(".git/info/exclude");
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    std::fs::write(&exclude, "/mock/research/\n").unwrap();
    write_index(&results).unwrap();
    write_index(&results).unwrap();
    assert_eq!(
        std::fs::read_to_string(&exclude).unwrap(),
        "/mock/research/\n"
    );
    let ignore = results.join(layout::GITIGNORE_FILE);
    assert_eq!(
        std::fs::read_to_string(&ignore).unwrap(),
        layout::RESULTS_GITIGNORE
    );
    let why = git(&root, &["check-ignore", "-v", &index_rel()]);
    let why = String::from_utf8_lossy(&why.stdout);
    assert!(
        why.starts_with(&format!(
            "{BENCH_TREE}/{}/{}",
            layout::RESULTS_DIR,
            layout::GITIGNORE_FILE
        )),
        "{why}"
    );
    // Control: without the ignore file git sees the index.
    std::fs::remove_file(&ignore).unwrap();
    let out = git(&root, &[
        "status",
        "--porcelain=v1",
        "--untracked-files=all",
    ]);
    assert!(String::from_utf8_lossy(&out.stdout).contains(layout::INDEX_FILE));

    let bare = mockspace_manifest::scratch::held();
    run(&bare, "levels", "room", 7, M2, "20261214T182715Z-first");
    write_index(&bare).unwrap();
    assert!(bare.join(layout::INDEX_FILE).is_file());
    assert_eq!(
        std::fs::read_to_string(bare.join(layout::GITIGNORE_FILE)).unwrap(),
        layout::RESULTS_GITIGNORE
    );
}

/// An ignore file the repository already has in the results directory is
/// never rewritten, whether it holds the index's line or not: a run changes no
/// tracked file. Where it lacks the line the index is reported as not ignored.
#[test]
fn an_ignore_file_already_there_is_left_as_it_is() {
    for (body, ignored) in [("/INDEX.md\n*.tmp\n", true), ("*.tmp\n", false)] {
        let results = mockspace_manifest::scratch::held();
        run(&results, "levels", "room", 7, M2, "20261214T182715Z-first");
        std::fs::write(results.join(layout::GITIGNORE_FILE), body).unwrap();
        let w = write_index(&results).unwrap().expect("an index");
        assert_eq!(
            std::fs::read_to_string(results.join(layout::GITIGNORE_FILE)).unwrap(),
            body
        );
        assert_eq!(w.ignored, ignored, "{body}");
    }
}

/// A repository that still tracks the index is told so by the write, and one
/// that does not is not. Control: the same tree before and after the untracking.
#[test]
fn a_tracked_index_is_reported_by_the_write() {
    let (root, results) = trunk(Trunk::Tracked);
    let w = write_index(&results).unwrap().expect("an index");
    assert!(w.tracked, "the trunk tracks the index");
    git_ok(&root, &["rm", "-q", "--cached", &index_rel()]);
    git_ok(&root, &["commit", "-q", "-m", "untrack"]);
    let w = write_index(&results).unwrap().expect("an index");
    assert!(!w.tracked, "the index is no longer tracked");
}

/// The warning a write gives: none where the index is ignored and untracked,
/// one naming `git rm --cached` on the index where git tracks it, one naming
/// the missing `/INDEX.md` line where the ignore file lacks it.
#[test]
fn the_warning_names_its_command_where_it_fires_and_is_silent_otherwise() {
    let (root, results) = trunk(Trunk::Ignored);
    let w = write_index(&results).unwrap().expect("an index");
    assert_eq!(
        w.warning(),
        None,
        "an ignored, untracked index warns of nothing"
    );

    let (_, tracked) = trunk(Trunk::Tracked);
    let w = write_index(&tracked).unwrap().expect("an index");
    let line = w.warning().expect("a tracked index warns");
    assert!(
        line.contains(&format!("git rm --cached {}", w.path.display())),
        "{line}"
    );

    std::fs::write(results.join(layout::GITIGNORE_FILE), "*.tmp\n").unwrap();
    let ignore_rel = format!(
        "{BENCH_TREE}/{}/{}",
        layout::RESULTS_DIR,
        layout::GITIGNORE_FILE
    );
    git_ok(&root, &["add", &ignore_rel]);
    git_ok(&root, &[
        "commit",
        "-q",
        "-m",
        "an ignore file of the owner's",
    ]);
    let w = write_index(&results).unwrap().expect("an index");
    let line = w.warning().expect("an index the ignore file misses warns");
    assert!(
        line.contains(&format!("`/{}`", layout::INDEX_FILE)),
        "{line}"
    );
    assert!(line.contains(layout::GITIGNORE_FILE), "{line}");
}

/// Outside a clone no commit can take the index in, so a results ignore file
/// that lacks the line draws no warning. Control: the same tree, once it is a
/// clone, warns.
#[test]
fn outside_a_clone_a_missing_line_is_not_warned_of() {
    let results = mockspace_manifest::scratch::held();
    run(&results, "levels", "room", 7, M2, "20261214T182715Z-first");
    std::fs::write(results.join(layout::GITIGNORE_FILE), "*.tmp\n").unwrap();
    let w = write_index(&results).unwrap().expect("an index");
    assert!(!w.ignored);
    assert_eq!(w.warning(), None);

    git_ok(&results, &["init", "-q"]);
    let w = write_index(&results).unwrap().expect("an index");
    assert!(w.warning().is_some(), "control: in a clone it warns");
}

/// A root ignore line names a tracked index all the same: the write reports it
/// as ignored and as tracked, each for what it is.
#[test]
fn a_tracked_index_the_root_ignore_file_names_is_reported_as_both() {
    let (root, results) = trunk(Trunk::Tracked);
    std::fs::write(results.join(layout::GITIGNORE_FILE), "*.tmp\n").unwrap();
    std::fs::write(
        root.join(".gitignore"),
        format!("target/\n/{}\n", index_rel()),
    )
    .unwrap();
    let w = write_index(&results).unwrap().expect("an index");
    assert!(w.tracked, "the trunk tracks the index");
    assert!(w.ignored, "the root ignore file names it");
}

/// An index the repository ignores some other way, by its root ignore file,
/// is ignored, and the write asks no line of the results ignore file for it.
/// Control: the same tree without the root line warns.
#[test]
fn an_index_ignored_by_the_root_ignore_file_is_not_warned_of() {
    for (root_line, warned) in [(true, false), (false, true)] {
        let (root, results) = trunk(Trunk::Fresh);
        std::fs::write(results.join(layout::GITIGNORE_FILE), "*.tmp\n").unwrap();
        if root_line {
            std::fs::write(
                root.join(".gitignore"),
                format!("target/\n/{}\n", index_rel()),
            )
            .unwrap();
        }
        let w = write_index(&results).unwrap().expect("an index");
        assert_eq!(w.ignored, !warned, "root line {root_line}");
        assert_eq!(
            w.warning().is_some(),
            warned,
            "root line {root_line}: {:?}",
            w.warning()
        );
    }
}
