//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock bench index` on a tree whose runs arrived without a run here, as on a
//! fresh clone or after a merge of result branches: it writes the index from
//! the run directories over a stale copy, with the ignore file beside it, and
//! refuses arguments and a missing bench tree.

use std::path::Path;
use std::process::ExitCode;

use mockspace_bench_harness::history::{HistoryEntry, render_summary};
use mockspace_bench_harness::layout;

const M: &str = "macos-aarch64-c8-bare-apple";

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn run(results: &Path, n: u64, run: &str) {
    let cell = layout::Cell {
        sweep: "room".into(),
        n,
    };
    let dir = results.join(layout::run_rel("levels", &cell, M, run));
    write(&dir.join(layout::REPORT_FILE), "# f\n");
    let e = HistoryEntry {
        timestamp:  1,
        git_commit: "a".into(),
        benchmark:  format!("room_n{n}"),
        variant:    "domain".into(),
        n:          n as usize,
        mode:       "warm".into(),
        median_ns:  10.0,
        ci_lo_ns:   10.0,
        ci_hi_ns:   10.0,
    };
    write(&dir.join(layout::SUMMARY_FILE), &render_summary(&[e]));
}

fn code(c: ExitCode) -> String {
    format!("{c:?}")
}

#[test]
fn the_index_verb_writes_the_index_from_the_runs_over_a_stale_copy() {
    let root = mockspace_manifest::scratch::tempdir().unwrap();
    let mock_dir = root.path().join("mock");
    let bench_dir = mock_dir.join("benches");
    let results = bench_dir.join(layout::RESULTS_DIR);
    write(&bench_dir.join("bench.toml"), "\n");
    run(&results, 7, "20261214T182715Z-first");
    run(&results, 7, "20261214T193148Z-merged");
    run(&results, 8, "20261214T193148Z-merged");
    let index = results.join(layout::INDEX_FILE);
    write(
        &index,
        "# Bench Results Index\n\n- [ghost](levels/room_n7/x/ghost/report.md)\n",
    );
    let cfg = mockspace::config::Config::from_dir(&mock_dir);

    assert_eq!(
        code(mockspace::bench::cmd(&cfg, &["index"])),
        code(ExitCode::SUCCESS)
    );
    let md = std::fs::read_to_string(&index).unwrap();
    assert!(!md.contains("ghost"), "the stale copy survived:\n{md}");
    for (n, r) in [
        (7, "20261214T182715Z-first"),
        (7, "20261214T193148Z-merged"),
        (8, "20261214T193148Z-merged"),
    ] {
        let l = format!("(levels/room_n{n}/{M}/{r}/report.md)");
        assert!(md.contains(&l), "{l} is not listed:\n{md}");
    }
    assert_eq!(
        std::fs::read_to_string(results.join(layout::GITIGNORE_FILE)).unwrap(),
        layout::RESULTS_GITIGNORE,
        "the verb adds the ignore file beside the index"
    );

    // Refusals: an argument, and a tree with no benches.
    assert_eq!(
        code(mockspace::bench::cmd(&cfg, &["index", "levels"])),
        code(ExitCode::FAILURE)
    );
    let bare = mockspace_manifest::scratch::tempdir().unwrap();
    let bare_cfg = mockspace::config::Config::from_dir(&bare.path().join("mock"));
    assert_eq!(
        code(mockspace::bench::cmd(&bare_cfg, &["index"])),
        code(ExitCode::FAILURE)
    );
}
