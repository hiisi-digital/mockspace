//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! End to end through `mock bench run`: arms that report measures beside
//! their time, and an experiment whose arms report measures and are not timed.
//!
//! The tree is built against this repository by the `[build] mockspace` path
//! spec, as the generated-driver test builds its own. The experiment estimates
//! pi from darts thrown by two arms; the error of the estimate depends only on
//! the seed, so a second run measures the next seeds and the index pools both,
//! and a run told to measure the first block again adds no seed and finds no
//! conflict. An arm whose value moves between two calls at one seed is refused.

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;

use std::path::{Path, PathBuf};

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn runs_of(bench_dir: &Path, bench: &str) -> Vec<PathBuf> {
    mockspace_bench_harness::layout::runs(&bench_dir.join("results"))
        .into_iter()
        .filter(|r| r.bench == bench)
        .map(|r| r.dir)
        .collect()
}

fn record(run: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(run.join("meta.json")).unwrap()).unwrap()
}

/// An arm of the experiment: `THROW` places dart `i` in the unit square.
const DARTS: &str = r#"
use mockspace_bench_core::abi_hash;
use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const ABS_ERROR: Measure = Measure::new("abs_error", Unit::RATIO, Depends::Seed, Better::Lower);
const HITS: Measure = Measure::new("hits", Unit::COUNT, Depends::Seed, Better::Neither);
static MEASURES: Measures<2> = Measures::new([ABS_ERROR, HITS]);

fn next(s: &mut u64) -> f64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 11) as f64 / (1u64 << 53) as f64
}

fn report(seed: u64, _input: &[u8], _n: usize) -> [f64; 2] {
    let side = 32u64;
    let mut s = seed | 1;
    let mut hits = 0u64;
    for i in 0 .. side * side {
        let (x, y) = THROW;
        if x * x + y * y <= 1.0 {
            hits += 1;
        }
    }
    let estimate = 4.0 * hits as f64 / (side * side) as f64;
    [(estimate - core::f64::consts::PI).abs(), hits as f64]
}

mockspace_bench_core::export_measures!(MEASURES, report);

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    NAME.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}
"#;

/// A timed arm that also reports a measure of the seed alone.
const TIMED: &str = r#"
use mockspace_bench_core::{abi_hash, timed, FfiBenchCall};
use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

static MEASURES: Measures<1> = Measures::new([Measure::new("ones", Unit::COUNT, Depends::Seed, Better::Neither)]);

fn report(seed: u64, _input: &[u8], _n: usize) -> [f64; 1] {
    [seed.count_ones() as f64]
}

mockspace_bench_core::export_measures!(MEASURES, report);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(input_ptr: *const u8, output_ptr: *mut u8, _n: usize) -> FfiBenchCall {
    let input = unsafe { &*(input_ptr as *const u64) };
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! { run { *output = input.wrapping_add(1); } }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"plusone\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    8
}
"#;

/// An arm whose value at one seed moves from call to call, declared as a
/// measure of the seed alone.
const WOBBLE: &str = r#"
use core::sync::atomic::{AtomicU64, Ordering};
use mockspace_bench_core::abi_hash;
use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

static MEASURES: Measures<1> = Measures::new([Measure::new("drift", Unit::COUNT, Depends::Seed, Better::Lower)]);
static CALLS: AtomicU64 = AtomicU64::new(0);

fn report(_seed: u64, _input: &[u8], _n: usize) -> [f64; 1] {
    [CALLS.fetch_add(1, Ordering::Relaxed) as f64]
}

mockspace_bench_core::export_measures!(MEASURES, report);

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"wobble\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}
"#;

#[test]
fn measures_are_recorded_pooled_by_seed_and_checked_through_the_generated_driver() {
    let repo = env!("CARGO_MANIFEST_DIR");
    let repo_toml = mockspace_manifest::toml_text::basic_string(repo);
    let root_guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = root_guard.path().to_path_buf();
    let mock_dir = root.join("mock");
    let bench_dir = mock_dir.join("benches");

    write(
        &bench_dir.join("bench.toml"),
        &format!(
            r#"
[build]
mockspace = '{{ path = {repo_toml} }}'
opt-level = 0
lto = "off"
codegen-units = 16

[timing]
passes = 1
runs_per_pass = 20
batch_size = 5
harness_runs = 1
cooldowns_ms = [0]
"#
        ),
    );
    write(
        &bench_dir.join("pi").join("bench.toml"),
        r#"
title = "Pi from darts"
workload = "default"
arms = ["uniform", "stratified"]
points = [64]
master_seed = 7
baseline = "uniform"
timed = false
seeds = 6
"#,
    );
    let arm = |name: &str, throw: &str| {
        DARTS
            .replace("THROW", throw)
            .replace("NAME", &format!("b\"{name}\\0\""))
    };
    write(
        &bench_dir.join("pi/arms/uniform/src/lib.rs"),
        &arm("uniform", "(next(&mut s), next(&mut s))"),
    );
    write(
        &bench_dir.join("pi/arms/stratified/src/lib.rs"),
        &arm(
            "stratified",
            "(((i % side) as f64 + next(&mut s)) / side as f64, ((i / side) as f64 + next(&mut s)) / side as f64)",
        ),
    );
    write(
        &bench_dir.join("plus").join("bench.toml"),
        r#"
title = "Plus one"
workload = "default"
arms = ["plusone"]
points = [64]
master_seed = 7
seeds = 4
"#,
    );
    write(&bench_dir.join("plus/arms/plusone/src/lib.rs"), TIMED);

    let cfg = mockspace::config::Config::from_dir(&mock_dir);
    let code = mockspace::bench::cmd(&cfg, &["run"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::SUCCESS)
    );

    // ── the experiment's run: its record, its values and its history, and no
    // samples or time summary, since nothing was timed ──
    let pi = runs_of(&bench_dir, "pi");
    assert_eq!(pi.len(), 1, "{pi:?}");
    for file in ["meta.json", "measures.csv", "measures.tsv", "report.md"] {
        assert!(
            pi[0].join(file).is_file(),
            "missing {file} in {}",
            pi[0].display()
        );
    }
    for file in ["samples.csv", "summary.tsv"] {
        assert!(!pi[0].join(file).exists(), "an experiment writes no {file}");
    }
    let rec = record(&pi[0]);
    let m = &rec["measures"];
    assert_eq!(m["timed"], false, "{rec}");
    assert_eq!(m["harness"], serde_json::json!([]), "{rec}");
    assert_eq!(
        m["seeds"],
        serde_json::json!({"master": 7, "start": 0, "count": 6}),
        "{rec}"
    );
    assert_eq!(
        m["catalogue"]["measures"]["abs_error"],
        serde_json::json!({"name": "abs_error", "unit": "1", "depends": "seed", "better": "lower"}),
        "{rec}"
    );
    assert_eq!(m["analysis"]["baseline"], "uniform", "{rec}");
    for arm in ["uniform", "stratified"] {
        assert_eq!(m["analysis"]["arms"][arm]["abs_error"]["seeds"], 6, "{rec}");
    }
    assert!(rec.get("analysis").is_none(), "no time analysis: {rec}");
    assert!(
        rec["execution"]["quiet"]["verdict"].is_string(),
        "the machine was read around the pass: {rec}"
    );
    let values = std::fs::read_to_string(pi[0].join("measures.csv")).unwrap();
    let rows = mockspace_bench_harness::measure::parse_csv(&values).unwrap();
    assert_eq!(
        rows.len(),
        2 * 6 * 2,
        "two arms, six seeds, two measures: {values}"
    );
    assert!(rows.iter().all(|r| r.index < 6));
    let history = std::fs::read_to_string(pi[0].join("measures.tsv")).unwrap();
    let summary = mockspace_bench_harness::measure::parse_summary(&history).unwrap();
    assert_eq!(summary.len(), 4, "{history}");
    let report = std::fs::read_to_string(pi[0].join("report.md")).unwrap();
    assert!(
        report.contains("### `abs_error` (1, depends on the seed, lower is better)"),
        "{report}"
    );
    assert!(report.contains("| stratified | 6 |"), "{report}");

    // ── the timed bench's run: time as before, its measure beside it ──
    let plus = runs_of(&bench_dir, "plus");
    for file in ["samples.csv", "summary.tsv", "measures.csv", "measures.tsv", "report.md"] {
        assert!(
            plus[0].join(file).is_file(),
            "missing {file} in {}",
            plus[0].display()
        );
    }
    let rec = record(&plus[0]);
    assert_eq!(rec["measures"]["timed"], true, "{rec}");
    assert_eq!(
        rec["measures"]["harness"][0]["name"], "time",
        "time is a measure the harness reads: {rec}"
    );
    assert!(
        rec["analysis"]["plusone"]["warm"]["median_ns"].is_number(),
        "{rec}"
    );
    let ones = mockspace_bench_harness::measure::parse_csv(
        &std::fs::read_to_string(plus[0].join("measures.csv")).unwrap(),
    )
    .unwrap();
    for r in &ones {
        assert_eq!(
            r.value,
            f64::from(r.seed.count_ones()),
            "the value is the arm's for its seed"
        );
        assert_eq!(
            r.seed,
            mockspace_bench_harness::measure::seed_at(7, r.index)
        );
    }

    // ── a second run measures the next block, and the index pools both ──
    let code = mockspace::bench::cmd(&cfg, &["run", "pi"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::SUCCESS)
    );
    let pi = runs_of(&bench_dir, "pi");
    assert_eq!(pi.len(), 2);
    assert_eq!(
        record(&pi[1])["measures"]["seeds"]["start"],
        6,
        "the next free block"
    );
    let index = std::fs::read_to_string(bench_dir.join("results/INDEX.md")).unwrap();
    let row = |arm: &str| -> String {
        index
            .lines()
            .find(|l| l.starts_with(&format!("| {arm} | abs_error |")))
            .unwrap_or_else(|| panic!("no pooled row for {arm}: {index}"))
            .to_string()
    };
    assert!(
        row("uniform").contains("| 1 class(es) | 12 | 2 |"),
        "{}",
        row("uniform")
    );

    // ── a run told to measure the first block again adds no seed, and the
    // same values at the same seeds are no conflict ──
    let code = mockspace::bench::cmd(&cfg, &["run", "pi", "--seed-block", "0"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::SUCCESS)
    );
    let pi = runs_of(&bench_dir, "pi");
    assert_eq!(record(&pi[2])["measures"]["seeds"]["start"], 0);
    let index = std::fs::read_to_string(bench_dir.join("results/INDEX.md")).unwrap();
    let uniform = index
        .lines()
        .find(|l| l.starts_with("| uniform | abs_error |"))
        .unwrap()
        .to_string();
    assert!(
        uniform.contains("| 12 | 3 |") && uniform.ends_with("| 0 |"),
        "{uniform}"
    );

    // ── an arm whose value moves at one seed is refused, and fails the run ──
    write(
        &bench_dir.join("wobble").join("bench.toml"),
        r#"
title = "Wobble"
arms = ["wobble"]
points = [64]
master_seed = 7
timed = false
seeds = 3
"#,
    );
    write(&bench_dir.join("wobble/arms/wobble/src/lib.rs"), WOBBLE);
    let code = mockspace::bench::cmd(&cfg, &["run", "wobble"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::FAILURE),
        "a measure of the seed that moves between two calls refuses its arm"
    );
    for run in runs_of(&bench_dir, "wobble") {
        assert!(
            !run.join("measures.csv").exists(),
            "nothing of the refused arm is recorded"
        );
    }

    // ── two timed arms declaring one name differently refuse the whole cell,
    // before anything is timed, and fail the run though the bench is not
    // `required` ──
    write(
        &bench_dir.join("clash").join("bench.toml"),
        r#"
title = "Clash"
arms = ["seedy", "machiny"]
points = [64]
master_seed = 7
seeds = 3
"#,
    );
    for (arm, depends) in [("seedy", "Seed"), ("machiny", "Machine")] {
        let lib = TIMED.replace("plusone", arm).replace(
            r#"Measure::new("ones", Unit::COUNT, Depends::Seed"#,
            &format!(r#"Measure::new("ones", Unit::COUNT, Depends::{depends}"#),
        );
        assert!(
            lib.contains(&format!("Depends::{depends}")),
            "the arm declares its own dependence"
        );
        write(
            &bench_dir.join(format!("clash/arms/{arm}/src/lib.rs")),
            &lib,
        );
    }
    let code = mockspace::bench::cmd(&cfg, &["run", "clash"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::FAILURE),
        "a cell whose arms disagree on a measure is refused"
    );
    for run in runs_of(&bench_dir, "clash") {
        for file in ["meta.json", "samples.csv", "measures.csv", "summary.tsv"] {
            assert!(
                !run.join(file).exists(),
                "the refused cell records no {file}"
            );
        }
    }
}
