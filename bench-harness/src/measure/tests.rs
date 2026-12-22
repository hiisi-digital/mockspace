//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::path::Path;

use mockspace_bench_layout::{self as layout, Cell, MEASURES_FILE, META_FILE};

use super::worker::read_report;
use super::*;

fn decl(name: &str, depends: Depends, better: Better) -> Decl {
    Decl {
        name: name.into(),
        unit: "1".into(),
        depends,
        better,
    }
}

fn row(arm: &str, measure: &str, index: u64, value: f64) -> Row {
    Row {
        arm: arm.into(),
        measure: measure.into(),
        index,
        seed: seed_at(7, index),
        value,
    }
}

fn nz(n: u64) -> std::num::NonZeroU64 {
    std::num::NonZeroU64::new(n).unwrap()
}

fn block(master: u64, b: u64, count: u64) -> Seeds {
    Seeds::block(master, b, nz(count)).unwrap()
}

#[test]
fn every_index_has_its_own_seed_and_the_same_one_every_time() {
    let seeds: BTreeSet<u64> = (0 .. 10_000).map(|i| seed_at(42, i)).collect();
    assert_eq!(seeds.len(), 10_000, "no two indices share a seed");
    assert_eq!(seed_at(42, 3), seed_at(42, 3));
    assert_ne!(
        seed_at(42, 3),
        seed_at(43, 3),
        "another master is another sequence"
    );
    let range = block(42, 2, 8);
    let got: Vec<(u64, u64)> = range.iter().collect();
    assert_eq!(got.len(), 8);
    assert_eq!(got[0], (16, seed_at(42, 16)));
    assert!(range.contains(16) && range.contains(23));
    assert!(!range.contains(15) && !range.contains(24));
}

/// A range whose end does not fit a `u64` is never made, from a block, from a
/// start, or read from a record.
#[test]
fn a_range_past_the_last_index_is_refused() {
    assert_eq!(
        Seeds::block(1, u64::MAX, nz(2)),
        None,
        "the start overflows"
    );
    assert_eq!(
        Seeds::block(1, u64::MAX / 2, nz(2)),
        None,
        "the end overflows"
    );
    assert!(Seeds::block(1, u64::MAX / 2 - 1, nz(2)).is_some());
    assert_eq!(Seeds::range(1, u64::MAX, nz(1)), None);
    let read = |json: &str| serde_json::from_str::<Seeds>(json);
    assert!(read(r#"{"master":1,"start":18446744073709551615,"count":1}"#).is_err());
    assert!(
        read(r#"{"master":1,"start":0,"count":0}"#).is_err(),
        "no index at all"
    );
    assert_eq!(
        read(r#"{"master":1,"start":8,"count":4}"#).unwrap(),
        block(1, 2, 4)
    );
}

/// A run given no block takes the first block no earlier run of the commit
/// touched, so a second machine measures new seeds; one partly touched block is
/// stepped past whole.
#[test]
fn a_run_takes_the_first_block_nothing_measured() {
    let none = BTreeSet::new();
    assert_eq!(Seeds::next_free(1, nz(8), &none), Some(block(1, 0, 8)));
    let first: BTreeSet<u64> = (0 .. 8).collect();
    assert_eq!(Seeds::next_free(1, nz(8), &first), Some(block(1, 1, 8)));
    let touched: BTreeSet<u64> = [0, 9].into_iter().collect();
    assert_eq!(Seeds::next_free(1, nz(8), &touched), Some(block(1, 2, 8)));
}

#[test]
fn a_measures_file_reads_back_as_written() {
    let rows = vec![
        row("a", "error", 0, 0.125),
        row("a", "error", 1, 1.0e-12),
        row("b", "size", 2, 123_456_789_012.5),
        row("b", "size", 3, -0.3),
    ];
    assert_eq!(parse_csv(&to_csv(&rows)), Ok(rows));
}

#[test]
fn a_measures_file_that_does_not_read_is_refused() {
    let h = layout::MEASURES_HEADER;
    for (text, says) in [
        (String::new(), "empty"),
        ("arm,measure\n".to_string(), "header"),
        (format!("{h}\na,error,0,1\n"), "five"),
        (format!("{h}\na,error,x,1,2\n"), "index"),
        (format!("{h}\na,error,0,1,NaN\n"), "finite"),
        (format!("{h}\na,error,0,1,inf\n"), "finite"),
        (format!("{h}\na,error,0,1,two\n"), "number"),
    ] {
        let e = parse_csv(&text).expect_err(&text);
        assert!(e.contains(says), "{text:?}: {e}");
    }
}

#[test]
fn two_arms_agree_on_what_a_name_means_or_the_cell_is_refused() {
    let mut c = Catalogue::default();
    c.add("a", &[decl("error", Depends::Seed, Better::Lower)])
        .unwrap();
    c.add("b", &[decl("error", Depends::Seed, Better::Lower)])
        .expect("the same declaration");
    let e = c
        .add("c", &[decl("error", Depends::Machine, Better::Lower)])
        .expect_err("depends differs");
    assert!(
        e.contains("`a`") && e.contains("`c`") && e.contains("error"),
        "{e}"
    );
    let e = c
        .add("d", &[decl("error", Depends::Seed, Better::Higher)])
        .expect_err("direction differs");
    assert!(e.contains("differently"), "{e}");
    let mut other_unit = decl("error", Depends::Seed, Better::Lower);
    other_unit.unit = "%".into();
    assert!(c.add("e", &[other_unit]).is_err(), "unit differs");
    assert!(
        c.add("f", &[decl("time", Depends::Machine, Better::Lower)])
            .is_err(),
        "a builtin name"
    );
    let twice = [decl("x", Depends::Seed, Better::Lower), decl("x", Depends::Seed, Better::Lower)];
    assert!(
        c.add("g", &twice).is_err(),
        "one arm declaring a name twice"
    );
    assert!(
        c.add("a", &[decl("y", Depends::Seed, Better::Lower)])
            .is_err(),
        "two arms of one name"
    );
    assert_eq!(c.arms.keys().cloned().collect::<Vec<_>>(), ["a", "b"]);
}

#[test]
fn time_and_the_counters_are_measures_of_the_same_kind() {
    let names: Vec<String> = builtin_decls().into_iter().map(|d| d.name).collect();
    assert_eq!(names, ["time", "instructions", "cycles"]);
    assert!(
        builtin_decls()
            .iter()
            .all(|d| d.depends == Depends::Machine && d.is_builtin())
    );
}

fn lower(_: &str) -> Better {
    Better::Lower
}

/// The difference from the baseline is paired by seed: an arm that is the
/// baseline plus a constant on every seed differs by exactly that constant,
/// however wide the spread across seeds, and seeds only one side measured take
/// no part.
#[test]
fn the_difference_is_paired_by_seed() {
    let mut rows = Vec::new();
    for i in 0 .. 12 {
        let base = (i * i) as f64;
        rows.push(row("base", "error", i, base));
        rows.push(row("rival", "error", i, base + 2.0));
    }
    rows.push(row("rival", "error", 99, 1.0e9));
    let a = Analysis::of(&rows, Some("base"), &lower, 1);
    assert_eq!(a.baseline.as_deref(), Some("base"));
    let d = &a.deltas[0];
    assert_eq!((d.arm.as_str(), d.pairs), ("rival", 12));
    assert_eq!(d.median_diff, 2.0);
    assert_eq!((d.lo, d.hi), (Some(2.0), Some(2.0)));
    assert!(d.significant);
    assert_eq!(
        d.better,
        Some(false),
        "higher error where lower is better is worse"
    );
    let e = a.arms["rival"]["error"];
    assert_eq!(e.seeds, 13);
    assert!(e.lo <= e.median && e.median <= e.hi);
    assert_eq!(e.max, 1.0e9);

    let higher = |_: &str| Better::Higher;
    let h = Analysis::of(&rows, Some("base"), &higher, 1);
    assert_eq!(h.deltas[0].better, Some(true));
    let neither = |_: &str| Better::Neither;
    assert_eq!(
        Analysis::of(&rows, Some("base"), &neither, 1).deltas[0].better,
        None
    );
}

#[test]
fn a_difference_over_fewer_than_three_seeds_claims_no_interval() {
    let rows = vec![
        row("a", "m", 0, 1.0),
        row("b", "m", 0, 5.0),
        row("a", "m", 1, 1.0),
        row("b", "m", 1, 5.0),
    ];
    let a = Analysis::of(&rows, None, &lower, 1);
    assert_eq!(
        a.baseline.as_deref(),
        Some("a"),
        "the first arm by name where none is declared"
    );
    let d = &a.deltas[0];
    assert_eq!(
        (d.median_diff, d.lo, d.hi, d.significant),
        (4.0, None, None, false)
    );
}

fn summary_row(
    variant: &str,
    commit: &str,
    ts: u64,
    depends: Depends,
    better: Better,
    lo: f64,
    hi: f64,
) -> SummaryRow {
    SummaryRow {
        timestamp: ts,
        git_commit: commit.into(),
        benchmark: "b_n1".into(),
        variant: variant.into(),
        n: 1,
        measure: "m".into(),
        unit: "1".into(),
        depends,
        better,
        seeds: 16,
        median: (lo + hi) / 2.0,
        lo,
        hi,
        mean: (lo + hi) / 2.0,
        min: lo - 1.0,
        max: hi + 1.0,
    }
}

#[test]
fn a_measure_summary_reads_back_as_written() {
    let rows = vec![
        summary_row("a", "abc", 1, Depends::Seed, Better::Lower, 0.49, 0.55),
        summary_row(
            "b",
            "abc-dirty",
            2,
            Depends::Machine,
            Better::Higher,
            1e-9,
            3e12,
        ),
    ];
    let text = render_summary(&rows);
    assert!(text.starts_with("# measures_v1\t"), "{text}");
    assert_eq!(parse_summary(&text), Ok(rows));
    assert!(
        parse_summary("# schema_v1\tx\n").is_err(),
        "a time summary is not a measure summary"
    );
}

#[test]
fn a_move_is_worse_only_past_the_spread_and_in_the_worse_direction() {
    let past: Vec<SummaryRow> = (1 .. 6)
        .map(|t| summary_row("a", "old", t, Depends::Seed, Better::Lower, 10.0, 12.0))
        .collect();
    let at = |lo: f64, hi: f64, better: Better| {
        vec![summary_row("a", "new", 99, Depends::Seed, better, lo, hi)]
    };
    assert!(
        !detect_moves(&at(11.0, 13.0, Better::Lower), &past, 5)[0].worse,
        "overlaps"
    );
    assert!(
        detect_moves(&at(12.5, 14.0, Better::Lower), &past, 5)[0].worse,
        "wholly above 12"
    );
    assert!(
        !detect_moves(&at(12.5, 14.0, Better::Higher), &past, 5)[0].worse,
        "higher is better"
    );
    assert!(
        detect_moves(&at(7.0, 9.5, Better::Higher), &past, 5)[0].worse,
        "wholly below 10"
    );
    assert!(
        !detect_moves(&at(50.0, 60.0, Better::Neither), &past, 5)[0].worse,
        "ranks neither way"
    );
    // A measure of the seed alone is not compared with its own commit's other
    // runs: those measured other seeds of the same quantity.
    let same: Vec<SummaryRow> = (1 .. 6)
        .map(|t| summary_row("a", "new", t, Depends::Seed, Better::Lower, 10.0, 12.0))
        .collect();
    assert!(detect_moves(&at(12.5, 14.0, Better::Lower), &same, 5).is_empty());
    let machine: Vec<SummaryRow> = (1 .. 6)
        .map(|t| summary_row("a", "new", t, Depends::Machine, Better::Lower, 10.0, 12.0))
        .collect();
    let now = vec![summary_row("a", "new", 99, Depends::Machine, Better::Lower, 12.5, 14.0)];
    assert!(
        detect_moves(&now, &machine, 5)[0].worse,
        "a machine measure is compared at any commit"
    );
}

/// Which rows of a planted run its history took in.
#[derive(Clone, Copy)]
enum Took {
    /// Every row: a quiet machine and an accepted cell.
    All,
    /// The rows of measures of the seed alone: a machine not quiet enough.
    SeedOnly,
    /// None, and no summary: a cell its `after_cell` hook failed.
    Nothing,
}

/// Plant one run directory with a record naming its commit, its measures and
/// its seeds, its values, and the summary of what its history took in.
fn plant(
    root: &Path,
    machine: &str,
    run: &str,
    commit: &str,
    decls: &[Decl],
    rows: &[Row],
    took: Took,
) {
    let cell = Cell {
        sweep: "b".into(),
        n:     1,
    };
    let dir = root.join(layout::run_rel("b", &cell, machine, run));
    std::fs::create_dir_all(&dir).unwrap();
    let mut cat = Catalogue::default();
    let arms: BTreeSet<String> = rows.iter().map(|r| r.arm.clone()).collect();
    for arm in &arms {
        cat.add(arm, decls).unwrap();
    }
    let indices: Vec<u64> = rows.iter().map(|r| r.index).collect();
    let (lo, hi) = (
        *indices.iter().min().unwrap(),
        *indices.iter().max().unwrap(),
    );
    let seeds = Seeds::range(7, lo, nz(hi - lo + 1)).unwrap();
    let meta = serde_json::json!({
        "git_commit": commit,
        "measures": { "catalogue": cat, "seeds": seeds },
    });
    std::fs::write(dir.join(META_FILE), meta.to_string()).unwrap();
    std::fs::write(dir.join(MEASURES_FILE), to_csv(rows)).unwrap();
    let mut summary = Vec::new();
    for arm in &arms {
        for d in decls {
            if matches!(took, Took::SeedOnly) && d.depends == Depends::Machine {
                continue;
            }
            let mut s = summary_row(arm, commit, 1, d.depends, d.better, 0.0, 1.0);
            s.measure = d.name.clone();
            summary.push(s);
        }
    }
    if !matches!(took, Took::Nothing) {
        std::fs::write(
            dir.join(layout::MEASURE_SUMMARY_FILE),
            render_summary(&summary),
        )
        .unwrap();
    }
}

const HERE: &str = "linux-x86_64-c4-bare-amd";
const THERE: &str = "macos-aarch64-c8-bare-apple";

fn two_measures() -> [Decl; 2] {
    [
        decl("error", Depends::Seed, Better::Lower),
        decl("peak", Depends::Machine, Better::Lower),
    ]
}

/// Four seeds from `start`, `error` the index and `peak` the value given.
fn four(start: u64, peak: f64) -> Vec<Row> {
    (start .. start + 4)
        .flat_map(|i| [row("a", "error", i, i as f64), row("a", "peak", i, peak)])
        .collect()
}

fn cell() -> Cell {
    Cell {
        sweep: "b".into(),
        n:     1,
    }
}

/// Runs on two machines at one commit add their seeds to one pool for a measure
/// of the seed alone; a seed both measured counts once, and a seed they measured
/// differently is a conflict. A measure of the machine pools one class only,
/// and another commit is another pool.
#[test]
fn runs_pool_by_seed_across_machines_and_by_class_for_the_machine() {
    let root = mockspace_manifest::scratch::held();
    let _ = std::fs::remove_dir_all(&root);
    let decls = two_measures();
    plant(
        &root,
        HERE,
        "20261211T000000Z-c1",
        "c1",
        &decls,
        &four(0, 100.0),
        Took::All,
    );
    plant(
        &root,
        THERE,
        "20261211T000100Z-c1",
        "c1",
        &decls,
        &four(4, 900.0),
        Took::All,
    );
    // the same seeds again on a third run, one of them measured differently
    let mut again = four(4, 100.0);
    again
        .iter_mut()
        .find(|r| r.measure == "error" && r.index == 5)
        .unwrap()
        .value = -1.0;
    plant(
        &root,
        HERE,
        "20261211T000200Z-c1",
        "c1",
        &decls,
        &again,
        Took::All,
    );
    plant(
        &root,
        HERE,
        "20261212T000000Z-c2",
        "c2",
        &decls,
        &four(0, 50.0),
        Took::All,
    );

    let pooled = pool(&root, "b", &cell(), HERE).unwrap();
    let get = |commit: &str, m: &str| {
        pooled
            .iter()
            .find(|p| p.commit == commit && p.decl.name == m)
            .unwrap()
    };

    let err = get("c1", "error");
    assert_eq!(
        err.values.len(),
        8,
        "seeds 0 to 7, each once: {:?}",
        err.values
    );
    assert_eq!(err.runs, 3);
    assert_eq!(
        err.machines.iter().map(String::as_str).collect::<Vec<_>>(),
        [HERE, THERE]
    );
    assert_eq!(err.conflicts, 1, "seed 5 measured as 5 and as -1");
    assert!(
        err.values.contains(&(seed_at(7, 5), 5.0)),
        "the earlier run's value stands, whichever class it ran on: {:?}",
        err.values
    );
    assert_eq!(err.newest, "20261211T000200Z-c1");

    let peak = get("c1", "peak");
    assert_eq!(
        peak.values.len(),
        8,
        "two runs on this class, four values each, repeats kept"
    );
    assert!(
        peak.values.iter().all(|(_, v)| *v == 100.0),
        "nothing from the other class"
    );
    assert_eq!(peak.machines.len(), 1);

    assert_eq!(
        get("c2", "error").values.len(),
        4,
        "another commit is another pool"
    );
    let e = err.entry(1).unwrap();
    assert_eq!((e.seeds, e.min, e.max), (8, 0.0, 7.0));

    let measured = measured_indices(&root, "b", &cell(), "c1", 7).unwrap();
    assert_eq!(measured, (0 .. 8).collect());
    assert!(
        measured_indices(&root, "b", &cell(), "c1", 8)
            .unwrap()
            .is_empty(),
        "another master seed"
    );
    assert_eq!(Seeds::next_free(7, nz(4), &measured), Some(block(7, 2, 4)));
    std::fs::remove_dir_all(&root).ok();
}

/// Only what a run's history took in pools: a run its hook failed adds nothing
/// and its seeds stay unmeasured, and a run on a busy machine adds its values of
/// the seed and none of the machine.
#[test]
fn only_what_the_history_took_in_pools() {
    let root = mockspace_manifest::scratch::held();
    let _ = std::fs::remove_dir_all(&root);
    let decls = two_measures();
    plant(
        &root,
        HERE,
        "20261211T000000Z-c1",
        "c1",
        &decls,
        &four(0, 100.0),
        Took::All,
    );
    plant(
        &root,
        HERE,
        "20261211T000100Z-c1",
        "c1",
        &decls,
        &four(4, 999.0),
        Took::Nothing,
    );
    plant(
        &root,
        HERE,
        "20261211T000200Z-c1",
        "c1",
        &decls,
        &four(8, 555.0),
        Took::SeedOnly,
    );

    let pooled = pool(&root, "b", &cell(), HERE).unwrap();
    let get = |m: &str| pooled.iter().find(|p| p.decl.name == m).unwrap();
    let err = get("error");
    let seeds: BTreeSet<u64> = err.values.iter().map(|(s, _)| *s).collect();
    let expected: BTreeSet<u64> = (0 .. 4).chain(8 .. 12).map(|i| seed_at(7, i)).collect();
    assert_eq!(
        seeds, expected,
        "the failed run's seeds 4 to 7 are not in the pool"
    );
    assert_eq!(err.runs, 2);
    let peak = get("peak");
    assert!(
        peak.values.iter().all(|(_, v)| *v == 100.0),
        "neither the failed nor the busy run: {:?}",
        peak.values
    );
    assert_eq!(peak.runs, 1);

    let measured = measured_indices(&root, "b", &cell(), "c1", 7).unwrap();
    assert_eq!(
        measured,
        (0 .. 4).chain(8 .. 12).collect(),
        "the failed run's block is free again"
    );
    assert_eq!(Seeds::next_free(7, nz(4), &measured), Some(block(7, 1, 4)));
    std::fs::remove_dir_all(&root).ok();
}

/// A run whose history took something in and whose record, summary or values
/// do not read is the error, naming the file; it is never left out. A run with
/// no summary is not read at all.
#[test]
fn an_accepted_run_that_does_not_read_is_named() {
    let decls = two_measures();
    let run = "20261211T000000Z-c1";
    for (file, contents) in [
        (MEASURES_FILE, Some("nonsense\n")),
        (MEASURES_FILE, None),
        (META_FILE, Some("{")),
        (META_FILE, Some("{\"git_commit\":\"c1\"}")),
        (META_FILE, None),
        (layout::MEASURE_SUMMARY_FILE, Some("# schema_v1\tx\n")),
    ] {
        let root = mockspace_manifest::scratch::held();
        let _ = std::fs::remove_dir_all(&root);
        plant(&root, HERE, run, "c1", &decls, &four(0, 100.0), Took::All);
        let path = root
            .join(layout::run_rel("b", &cell(), HERE, run))
            .join(file);
        match contents {
            Some(c) => std::fs::write(&path, c).unwrap(),
            None => std::fs::remove_file(&path).unwrap(),
        }
        let e = pool(&root, "b", &cell(), HERE).expect_err(file);
        assert!(
            e.contains(run) && e.contains(file),
            "{file} {contents:?}: {e}"
        );
        let e = measured_indices(&root, "b", &cell(), "c1", 7).expect_err(file);
        assert!(e.contains(file), "{e}");
        std::fs::remove_dir_all(&root).ok();
    }

    let root = mockspace_manifest::scratch::held();
    let _ = std::fs::remove_dir_all(&root);
    plant(
        &root,
        HERE,
        run,
        "c1",
        &decls,
        &four(0, 100.0),
        Took::Nothing,
    );
    let dir = root.join(layout::run_rel("b", &cell(), HERE, run));
    std::fs::write(dir.join(MEASURES_FILE), "nonsense\n").unwrap();
    assert_eq!(
        pool(&root, "b", &cell(), HERE),
        Ok(Vec::new()),
        "a run with no summary took nothing in"
    );
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn a_worker_report_reads_back_and_a_short_or_stray_one_is_refused() {
    let seeds = block(7, 0, 2);
    let s0 = seed_at(7, 0);
    let s1 = seed_at(7, 1);
    let good = format!(
        "MDECL\terror\t1\tseed\tlower\nMDECL\tpeak\tB\tmachine\tlower\n\
         MVAL\tarm\t0\t{s0}\t0.5\t10\nMVAL\tarm\t1\t{s1}\t0.25\t12\n"
    );
    let r = read_report(&good, seeds).unwrap();
    assert_eq!(r.arm, "arm");
    assert_eq!(r.decls[1], Decl {
        name:    "peak".into(),
        unit:    "B".into(),
        depends: Depends::Machine,
        better:  Better::Lower,
    });
    assert_eq!(r.rows.len(), 4);
    assert_eq!(r.rows[2], Row {
        arm:     "arm".into(),
        measure: "error".into(),
        index:   1,
        seed:    s1,
        value:   0.25,
    });

    let head = "MDECL\terror\t1\tseed\tlower\n";
    let failed = format!("{head}MFAIL\tit moved\n");
    assert_eq!(read_report(&failed, seeds), Err("it moved".to_string()));
    let short = format!("{head}MVAL\tarm\t0\t{s0}\t0.5\n");
    assert!(read_report(&short, seeds).unwrap_err().contains("1 of 2"));
    let wide = format!("{head}MVAL\tarm\t0\t{s0}\t0.5\t9\n");
    assert!(
        read_report(&wide, seeds)
            .unwrap_err()
            .contains("2 values for 1")
    );
    assert!(
        read_report("", seeds).is_err(),
        "a worker that printed nothing"
    );
    let s2 = seed_at(7, 2);
    let outside = format!("{head}MVAL\tarm\t0\t{s0}\t0.5\nMVAL\tarm\t2\t{s2}\t0.5\n");
    assert!(
        read_report(&outside, seeds)
            .unwrap_err()
            .contains("outside the range")
    );
    let wrong_seed = format!("{head}MVAL\tarm\t0\t{s0}\t0.5\nMVAL\tarm\t1\t{s0}\t0.5\n");
    assert!(
        read_report(&wrong_seed, seeds)
            .unwrap_err()
            .contains("not the seed there")
    );
    let twice = format!("{head}MVAL\tarm\t0\t{s0}\t0.5\nMVAL\tarm\t0\t{s0}\t0.5\n");
    assert!(
        read_report(&twice, seeds)
            .unwrap_err()
            .contains("a second time")
    );
}

#[test]
fn the_report_section_names_each_measure_and_the_verdict() {
    let mut cat = Catalogue::default();
    cat.add("base", &[decl("error", Depends::Seed, Better::Lower)])
        .unwrap();
    cat.add("rival", &[decl("error", Depends::Seed, Better::Lower)])
        .unwrap();
    let mut rows = Vec::new();
    for i in 0 .. 6 {
        rows.push(row("base", "error", i, 1.0 + i as f64));
        rows.push(row("rival", "error", i, 0.5 + i as f64));
    }
    let a = Analysis::of(&rows, Some("base"), &lower, 1);
    let md = report::render_markdown(&a, &cat, block(7, 0, 6));
    assert!(
        md.contains("### `error` (1, depends on the seed, lower is better)"),
        "{md}"
    );
    assert!(
        md.contains("| rival | 6 | -0.5 1 | [-0.5, -0.5] | better |"),
        "{md}"
    );
    assert!(md.contains("indices 0 to 5"), "{md}");
    let t = report::render_terminal(&a, &cat);
    assert_eq!(t.lines().count(), 2, "{t}");
}

#[test]
fn a_value_prints_short_and_plain() {
    use report::fmt_value;
    assert_eq!(fmt_value(0.5), "0.5");
    assert_eq!(fmt_value(2.0), "2");
    assert_eq!(fmt_value(0.0), "0");
    assert_eq!(fmt_value(1.0e-9), "1.0000e-9");
    assert_eq!(fmt_value(12_345_678.0), "1.2346e7");
}
