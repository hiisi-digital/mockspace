//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The numbers the driver takes from an arm's entry: its summary rows.

use super::*;
use crate::interval::batches_per_worker;
use crate::sample::Sample;

fn sample(pass: usize, cooldown_ms: u64, arm: &str, ns: f64) -> Sample {
    Sample {
        run: 1,
        pass,
        cooldown_ms,
        mode: "warm".into(),
        variant: arm.into(),
        algo_ns: ns,
        ..Sample::default()
    }
}

/// Three worker processes of an arm at levels of their own, four batches each.
fn three_workers(arm: &str) -> Vec<Sample> {
    let mut out = Vec::new();
    for (pass, level) in [(1, 100.0), (2, 101.0), (3, 103.0)] {
        for b in 0 .. 4 {
            out.push(sample(pass, 0, arm, level + (b % 2) as f64 * 0.5));
        }
    }
    out
}

/// The lower bound of a row is a lower bound: it lies below the row's median,
/// and the upper bound above it, where the worker processes differ. A driver
/// that took the median for the lower bound, as the destructuring of the
/// bootstrap's three values once did, writes a row whose lower bound is its
/// median.
///
/// Mutation that fails it: the row's `ci_lo_ns` set from the median, or from
/// the bootstrap of the batches.
#[test]
fn the_row_s_lower_bound_lies_below_its_median() {
    let samples = three_workers("fast");
    let analysis = Analysis::of(&samples, ROW_MODE, 4, 1);
    let cell = Cell {
        sweep: "hash".into(),
        n:     64,
    };
    let rows = history_rows(&analysis, 9, "abc", &cell, 64);
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    assert!(r.ci_lo_ns < r.median_ns, "{} < {}", r.ci_lo_ns, r.median_ns);
    assert!(r.median_ns < r.ci_hi_ns, "{} < {}", r.median_ns, r.ci_hi_ns);
    // The bounds are the least and greatest worker median: 100.25 and 103.25.
    assert_eq!((r.ci_lo_ns, r.ci_hi_ns), (100.25, 103.25));
    // The row is the entry, and carries the cell's name, mode and size.
    let e = analysis.entry("fast", "warm").expect("the entry");
    assert_eq!(
        (r.median_ns, r.ci_lo_ns, r.ci_hi_ns),
        (e.median_ns(), e.ci_lo_ns(), e.ci_hi_ns())
    );
    assert_eq!(
        (r.benchmark.as_str(), r.mode.as_str(), r.n, r.timestamp),
        ("hash_n64", "warm", 64, 9)
    );
    assert_eq!(r.git_commit, "abc");
    assert_eq!(
        history_rows(&analysis, 9, "", &cell, 64)[0].git_commit,
        "unknown"
    );
}

/// The row's median is the median of every warm batch of the arm, the one the
/// highlights print for it, and a cold sample enters neither.
///
/// Mutation that fails it: the median of the worker medians, or a cold batch
/// among the warm ones.
#[test]
fn the_median_is_the_one_median_of_every_warm_batch() {
    let mut samples = three_workers("fast");
    samples.push(Sample {
        mode: "cold".into(),
        ..sample(1, 0, "fast", 9_999.0)
    });
    let analysis = Analysis::of(&samples, ROW_MODE, 4, 1);
    let cell = Cell {
        sweep: "hash".into(),
        n:     64,
    };
    let row = history_rows(&analysis, 1, "c", &cell, 64).remove(0);
    let warm: Vec<f64> = samples
        .iter()
        .filter(|s| s.mode == "warm")
        .map(|s| s.algo_ns)
        .collect();
    assert_eq!(row.median_ns, crate::analysis::median(&warm));
    let ds = crate::analysis::DataSet::from_samples(&samples, "warm");
    assert_eq!(
        row.median_ns, ds.variants[0].algo_all.median,
        "the highlights' median for the arm"
    );
}

/// A routine that says nothing of its outputs, for the report's dataset.
struct Plain;

impl crate::core::Routine for Plain {
    type Input = u64;
    type Output = u64;

    fn build_input(seed: u64) -> u64 {
        seed
    }
}

/// A report rendered again from a run's samples file gives the numbers the
/// record holds: each arm's median and interval, in the comparison table, are
/// the arm's entry, from seven worker processes of one arm (so the bootstrap and
/// the cell's seed are in them) and three of another. The samples file keeps a
/// tenth of a nanosecond, so the batches are tenths.
///
/// Mutation that fails it: the regenerated report built without the cell's
/// methodology, which gives the bootstrap another seed, or a median taken over
/// anything but every warm batch.
#[test]
fn a_regenerated_report_gives_the_record_s_numbers() {
    let mut samples = Vec::new();
    for (arm, workers) in [("aaa", 7_usize), ("bbb", 3)] {
        for w in 0 .. workers {
            let level = (4_000 + (w * 317 % 11) * 130) as f64 / 10.0
                + if arm == "bbb" { 90.0 } else { 0.0 };
            for b in 0 .. 3 {
                samples.push(sample(
                    w + 1,
                    0,
                    arm,
                    level + b as f64 * 0.5 + (w % 3) as f64,
                ));
            }
        }
    }
    let config = BenchConfig {
        title: "t".into(),
        runs_per_pass: 3,
        batch_size: 1,
        master_seed: 0xA5A5_5A5A_1234_5678,
        ..BenchConfig::default()
    };
    let record = Analysis::of(
        &samples,
        ROW_MODE,
        batches_per_worker(config.runs_per_pass, config.batch_size),
        config.master_seed,
    );
    let dir = mockspace_manifest::scratch::held();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory");
    let csv = dir.join("samples.csv");
    std::fs::write(&csv, crate::sample::to_csv(&samples)).expect("samples");
    let report = dir.join("report.md");
    let routine = RoutineSpec {
        name:   "plain".into(),
        bridge: crate::core::routine_bridge!(Plain),
    };
    regenerate_report(&csv, &report, &routine, &config).expect("the report is regenerated");
    let md = std::fs::read_to_string(&report).expect("a report");
    std::fs::remove_dir_all(&dir).ok();

    let table = md
        .split("## Statistical comparison")
        .nth(1)
        .expect("the table");
    for (arm, e) in record.in_mode("warm") {
        assert_eq!(e.workers(), if arm == "aaa" { 7 } else { 3 });
        let row = table
            .lines()
            .find(|l| l.starts_with(&format!("| {arm} |")))
            .expect("the arm's row");
        let median = format!("| {arm} | {:.0}ns |", e.median_ns());
        let interval = format!("| [{:.0}, {:.0}] |", e.ci_lo_ns(), e.ci_hi_ns());
        assert!(row.starts_with(&median), "{arm}: {median} in {row}");
        assert!(row.contains(&interval), "{arm}: {interval} in {row}");
    }
}

/// A worker process runs `runs_per_pass / batch_size` batches, which is what
/// decides whether a worker process was cut short.
///
/// Mutation that fails it: the count taken as `runs_per_pass` or as
/// `batch_size`.
#[test]
fn a_worker_runs_its_runs_per_pass_over_its_batch_size_batches() {
    let c = BenchConfig {
        runs_per_pass: 20,
        batch_size: 5,
        ..BenchConfig::default()
    };
    assert_eq!(batches_per_worker(c.runs_per_pass, c.batch_size), 4);
    let none = BenchConfig {
        runs_per_pass: 20,
        batch_size: 0,
        ..BenchConfig::default()
    };
    assert_eq!(
        batches_per_worker(none.runs_per_pass, none.batch_size),
        20,
        "a zero batch size does not divide"
    );
    // One worker process stopped at two batches where four are run: counted
    // with the batches it finished, and named as short.
    let mut samples = three_workers("fast");
    samples.retain(|s| !(s.pass == 2 && s.algo_ns > 101.2));
    let e = Analysis::of(
        &samples,
        ROW_MODE,
        batches_per_worker(c.runs_per_pass, c.batch_size),
        1,
    )
        .entry("fast", "warm")
        .cloned()
        .expect("the entry");
    assert_eq!((e.workers(), e.workers_short()), (3, 1));
}
