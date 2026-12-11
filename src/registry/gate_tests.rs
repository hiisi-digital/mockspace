//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The gate's refusals, each over a planted run that passes but for the one thing it names.

use std::collections::BTreeMap;

use super::gate::*;

const POINTS: [usize; 2] = [100, 1000];

fn cell(median: f64, hi: f64) -> Cell {
    Cell {
        median_ns: median,
        ci_hi_ns:  hi,
    }
}

/// A point at which every arm is as the gate wants it.
fn point() -> Point {
    let mut cells = BTreeMap::new();
    cells.insert("registry_check".to_string(), cell(100.0, 110.0));
    for arm in WARM_ARMS {
        cells.insert(arm.to_string(), cell(40.0, 90.0));
    }
    cells.insert("index_cold".to_string(), cell(130.0, 140.0));
    cells.insert("ref_check".to_string(), cell(1000.0, 1100.0));
    cells.insert("ref_index_warm".to_string(), cell(400.0, 500.0));
    Point {
        cells,
        quiet: Quiet::Met,
        cpu_pressure: Some(CPU_PRESSURE_MAX),
        processes_max: Some(PROCESSES_MAX),
    }
}

fn run(name: &str) -> Run {
    Run {
        name:    name.to_string(),
        dirty:   false,
        changed: Vec::new(),
        points:  POINTS.iter().map(|&n| (n, point())).collect(),
    }
}

fn refused(runs: &[Run]) -> Vec<Refusal> {
    gate(runs, &POINTS).expect_err("the gate refuses")
}

#[test]
fn a_run_that_is_as_the_gate_wants_it_passes_for_the_directory_and_the_ref() {
    assert_eq!(
        gate(&[run("a")], &POINTS),
        Ok(Accepted {
            ref_arms: true,
        })
    );
}

#[test]
fn a_warm_upper_bound_above_the_cold_median_at_one_point_is_refused_for_each_warm_arm() {
    for arm in WARM_ARMS {
        let mut r = run("a");
        r.points
            .get_mut(&1000)
            .unwrap()
            .cells
            .insert(arm.to_string(), cell(40.0, 101.0));
        assert_eq!(
            refused(&[r]),
            vec![Refusal::WarmAbove(1000, arm.to_string(), 1.0)],
            "{arm}"
        );
    }
}

#[test]
fn a_warm_upper_bound_at_the_cold_median_passes() {
    let mut r = run("a");
    r.points
        .get_mut(&100)
        .unwrap()
        .cells
        .insert("index_warm_rollover".to_string(), cell(40.0, 100.0));
    assert!(gate(&[r], &POINTS).is_ok());
}

#[test]
fn a_point_the_bench_declares_and_the_run_lacks_is_refused() {
    let mut r = run("a");
    r.points.remove(&1000);
    assert_eq!(refused(&[r]), vec![Refusal::PointMissing(1000)]);
}

#[test]
fn an_arm_a_point_lacks_is_refused() {
    let mut r = run("a");
    r.points
        .get_mut(&100)
        .unwrap()
        .cells
        .remove("index_warm_churned");
    assert_eq!(refused(&[r]), vec![Refusal::ArmMissing(
        100,
        "index_warm_churned".to_string()
    )]);
}

#[test]
fn a_cell_the_machine_was_too_busy_for_is_refused() {
    let mut r = run("a");
    r.points.get_mut(&100).unwrap().quiet = Quiet::Unmet;
    assert_eq!(refused(&[r]), vec![Refusal::CellUnmet(100)]);
}

#[test]
fn a_bound_declared_looser_than_the_gate_holds_is_refused() {
    for (cpu, procs) in [
        (Some(11.0), Some(2)),
        (Some(10.0), Some(3)),
        (None, Some(2)),
        (Some(10.0), None),
    ] {
        let mut r = run("a");
        let p = r.points.get_mut(&100).unwrap();
        p.cpu_pressure = cpu;
        p.processes_max = procs;
        assert_eq!(
            refused(&[r]),
            vec![Refusal::BoundLooser(100)],
            "{cpu:?} {procs:?}"
        );
    }
}

#[test]
fn a_dirty_run_never_counts() {
    let mut r = run("a-dirty");
    r.dirty = true;
    assert_eq!(refused(&[r]), vec![Refusal::NoCountingRun]);
}

#[test]
fn a_run_of_other_code_does_not_count_and_a_run_of_this_code_is_still_asked_for() {
    let mut old = run("old");
    old.changed = vec!["mock/crates/mockspace-store/src/dir.rs".to_string()];
    assert_eq!(refused(std::slice::from_ref(&old)), vec![
        Refusal::NoCountingRun
    ]);
    let mut failing = run("new");
    failing.points.get_mut(&100).unwrap().quiet = Quiet::Unmet;
    assert_eq!(refused(&[old, failing]), vec![Refusal::CellUnmet(100)]);
}

#[test]
fn any_failing_run_among_the_runs_of_the_same_code_refuses_whichever_is_newer() {
    let mut failing = run("b");
    failing.points.get_mut(&1000).unwrap().quiet = Quiet::Unmet;
    for runs in [[run("a"), failing.clone()], [failing, run("a")]] {
        assert_eq!(refused(&runs), vec![Refusal::CellUnmet(1000)]);
    }
}

#[test]
fn a_first_run_whose_payback_exceeds_the_bound_is_refused_and_one_at_the_bound_passes() {
    // saved by one warm run: 100 - 40 = 60; ten of them: 600
    let mut at = run("a");
    at.points
        .get_mut(&100)
        .unwrap()
        .cells
        .insert("index_cold".to_string(), cell(700.0, 710.0));
    assert!(gate(&[at], &POINTS).is_ok());
    let mut over = run("b");
    over.points
        .get_mut(&100)
        .unwrap()
        .cells
        .insert("index_cold".to_string(), cell(701.0, 710.0));
    match refused(&[over]).as_slice() {
        [Refusal::PaybackAbove(100, p)] => assert!(*p > FIRST_RUN_PAYBACK_MAX),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_first_run_that_costs_more_with_a_warm_run_that_saves_nothing_is_refused_as_never_paid_back() {
    let mut r = run("a");
    let p = r.points.get_mut(&100).unwrap();
    p.cells
        .insert("registry_index_warm".to_string(), cell(100.0, 100.0));
    p.cells.insert("index_cold".to_string(), cell(130.0, 140.0));
    match refused(&[r]).as_slice() {
        [Refusal::PaybackAbove(100, p)] => assert!(p.is_infinite()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_run_with_no_ref_arms_passes_for_a_directory_and_is_refused_for_a_ref() {
    let mut r = run("a");
    for p in r.points.values_mut() {
        p.cells.remove("ref_check");
        p.cells.remove("ref_index_warm");
    }
    assert_eq!(
        gate(&[r], &POINTS),
        Ok(Accepted {
            ref_arms: false,
        })
    );
}

#[test]
fn ref_arms_whose_warm_bound_is_above_the_ref_check_do_not_pass_the_ref() {
    let mut r = run("a");
    r.points
        .get_mut(&100)
        .unwrap()
        .cells
        .insert("ref_index_warm".to_string(), cell(900.0, 1001.0));
    assert_eq!(
        gate(&[r], &POINTS),
        Ok(Accepted {
            ref_arms: false,
        })
    );
}

#[test]
fn a_committed_run_is_read_into_the_cells_the_gate_judges() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let meta = dir
        .path()
        .join("bench/bench_n100/class/20260101T000000Z-abc1234/meta.json");
    std::fs::create_dir_all(meta.parent().unwrap()).unwrap();
    std::fs::write(
        &meta,
        r#"{"analysis":{"registry_check":{"warm":{"median_ns":5.0,"ci_lo_ns":4.0,"ci_hi_ns":6.0}}},
            "config":{"quiet":{"cpu_pressure_max":10.0,"processes_max":2}},
            "execution":{"quiet":{"verdict":"met"}}}"#,
    )
    .unwrap();
    let runs = read_runs(dir.path(), "bench");
    assert_eq!(runs.len(), 1);
    assert!(!runs[0].dirty);
    let p = &runs[0].points[&100];
    assert_eq!(p.quiet, Quiet::Met);
    assert_eq!(p.cpu_pressure, Some(10.0));
    assert_eq!(p.processes_max, Some(2));
    assert_eq!(p.cells["registry_check"], cell(5.0, 6.0));
}

/// The reading the gate relies on, over the results this repository commits and not over a run
/// planted in the reader's own pointers: the reader finds a committed run, its five points, every
/// arm of the run at each, the two bounds it declared and what the harness said of the machine.
#[test]
fn the_committed_results_are_read_into_the_run_the_gate_judges() {
    let results = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("mock/benches/results");
    let runs = read_runs(&results, "registry-cold");
    let run = runs
        .iter()
        .find(|r| r.name == "20261211T135338Z-28f5016a")
        .expect("the committed run is read");
    assert!(!run.dirty);
    assert_eq!(
        run.points.keys().copied().collect::<Vec<_>>(),
        [100, 1000, 3000, 10000, 30000]
    );
    let arms = [
        "cold_part_check",
        "cold_part_close",
        "cold_part_config",
        "cold_part_gather",
        "cold_part_parse",
        "cold_part_read",
        "cold_part_view",
        "index_cold",
        "index_open",
        "index_warm_churned",
        "index_warm_open",
        "index_warm_rollover",
        "ref_check",
        "ref_index_warm",
        "registry_check",
        "registry_index_warm",
    ];
    for (n, p) in &run.points {
        assert_eq!(
            p.cells.keys().map(String::as_str).collect::<Vec<_>>(),
            arms,
            "the arms at {n}"
        );
        assert!(
            p.cells
                .values()
                .all(|c| c.median_ns > 0.0 && c.ci_hi_ns >= c.median_ns),
            "a cell at {n} holds a median and an upper bound"
        );
        assert_eq!(p.cpu_pressure, Some(CPU_PRESSURE_MAX), "the bound at {n}");
        assert_eq!(p.processes_max, Some(PROCESSES_MAX), "the bound at {n}");
    }
    let met: Vec<usize> = run
        .points
        .iter()
        .filter(|(_, p)| p.quiet == Quiet::Met)
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(met, [1000], "the one point the machine was quiet enough at");
}

#[test]
fn a_run_with_no_declared_bounds_and_no_verdict_is_read_as_undeclared() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let meta = dir
        .path()
        .join("bench/bench_n100/class/20260101T000000Z-abc1234-dirty/meta.json");
    std::fs::create_dir_all(meta.parent().unwrap()).unwrap();
    std::fs::write(
        &meta,
        r#"{"analysis":{"registry_check":{"warm":{"median_ns":5.0,"ci_lo_ns":4.0,"ci_hi_ns":6.0}}}}"#,
    )
    .unwrap();
    let runs = read_runs(dir.path(), "bench");
    assert!(runs[0].dirty);
    let p = &runs[0].points[&100];
    assert_eq!(
        (p.quiet, p.cpu_pressure, p.processes_max),
        (Quiet::Undeclared, None, None)
    );
}

#[test]
fn a_verdict_the_reading_does_not_know_is_unknown_and_never_met() {
    assert_eq!(Quiet::of_verdict(Some("met")), Quiet::Met);
    assert_eq!(Quiet::of_verdict(Some("unmet")), Quiet::Unmet);
    assert_eq!(Quiet::of_verdict(Some("unknown")), Quiet::Unknown);
    assert_eq!(Quiet::of_verdict(Some("undeclared")), Quiet::Undeclared);
    assert_eq!(Quiet::of_verdict(None), Quiet::Undeclared);
    for other in ["Met", "met ", "mostly", ""] {
        assert_eq!(Quiet::of_verdict(Some(other)), Quiet::Unknown, "{other:?}");
    }
    let mut r = run("a");
    r.points.get_mut(&100).unwrap().quiet = Quiet::of_verdict(Some("Met"));
    assert_eq!(refused(&[r]), vec![Refusal::CellUnmet(100)]);
}
