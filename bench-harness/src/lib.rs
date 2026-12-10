//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Canonical bench harness for mockspace consumers.
//!
//! Loads variant cdylibs in subprocess isolation, drives them with
//! workload programs, collects per-batch samples, validates outputs
//! across variants, runs Pareto + multi-dim analysis, and emits
//! each run's samples, meta, `report.md` and `summary.tsv` into a run directory
//! of its own, which the history is read across.
//!
//! ## Two entry points, and only one of them validates
//!
//! [`driver::drive_spec`] is the whole manifest-driven loop, and the one
//! runner: `mock bench run` generates the binary that calls it from
//! `bench.toml`, and a consumer-owned driver is refused. It loads
//! `mock/benches/bench.toml`, resolves every `(bench, size)` cell, runs the
//! duplicate-disassembly check and [`validation::validate`] before any timing,
//! drives the orchestrator, and writes each cell's run into its own directory
//! under `results/` (see [`layout`]) and the index over them.
//!
//! [`run`] is the lower entry point: it takes one [`BenchConfig`] and calls
//! [`harness::run_orchestrator`] directly. **It does not validate.** No
//! cross-variant comparison, no per-variant `validate_output`, no determinism
//! check, no duplicate-disassembly check: it times whatever dylibs the config
//! names. A consumer that calls [`run`] and wants those checks calls
//! [`validation::validate`] itself and feeds it the surviving paths.
//!
//! A binary that will be spawned as a validation worker needs a
//! `--mode validate` arm dispatching to [`harness::run_worker_validate`].
//! Without one the worker prints no `VOUT` lines, every variant is skipped for
//! returning zero of N outputs, and the pass reports success over an empty set.

#![forbid(unsafe_op_in_unsafe_fn)]

/// What these tests take out of the environment before they run.
#[cfg(test)]
#[path = "../../tests/common/ambient.rs"]
mod test_ambient;

pub use mockspace_bench_core as core;
pub use mockspace_bench_layout as layout;

pub mod analysis;
pub mod cache;
pub mod config;
pub mod disasm;
pub mod driver;
pub mod env;
pub mod error;
pub mod harness;
pub mod history;
pub mod inline_bench;
pub mod interval;
pub mod library;
pub mod matrix;
pub mod meta_report;
pub mod observe;
pub mod perf;
pub mod quality;
pub mod quiet;
pub mod record;
pub mod report;
pub mod sample;
pub mod spec;
pub mod staging;
pub mod summary;
pub mod test_baseline;
pub mod test_sample;
pub mod tree;
pub mod validation;
pub mod workload;

pub use analysis::{
    Comparison,
    CostModel,
    DataSet,
    DataSetMeta,
    Stats,
    VariantAnalysis,
    bh_fdr_adjust,
    bootstrap_ci_diff,
    bootstrap_ci_median,
    compare,
    fit_cost_model,
    lag1_autocorrelation,
    pct_delta,
    sign_test,
};
pub use cache::{
    Cache,
    CachedBatch,
    DEFAULT_CACHE_ROOT,
    apply_drift,
    config_hash,
    consensus_drift,
    dylib_hash,
    global_mean,
    global_mean_for_mode,
};
pub use config::{
    BenchConfig,
    BenchManifest,
    BenchSection,
    HarnessTuning,
    SizeSection,
    TimingSection,
};
pub use disasm::check_duplicates as check_disasm_duplicates;
pub use driver::{
    AfterCell,
    CellVerdict,
    DriverSpec,
    Hooks,
    InitContext,
    InitVerdict,
    RunPlan,
    drive_spec,
};
pub use env::{EnvMeta, collect_env_meta};
pub use error::BenchError;
pub use harness::{run_orchestrator, run_worker, run_worker_validate, write_run};
pub use history::{
    HistoryEntry,
    Regression,
    detect_regressions,
    detect_regressions_window,
    flagged_for as regression_flagged_for,
    ledger_commit,
    load_cell as load_cell_history,
    parse_summary,
    render_summary,
    timestamp,
};
pub use inline_bench::{InlineResult, InlineVariant, run_inline};
pub use meta_report::{VariantResult, classify_family, generate as generate_meta_report};
pub use perf::{
    PerfSnapshot,
    available as perf_available,
    read as perf_read,
    read_all_raw as perf_read_all_raw,
    setup as perf_setup,
    teardown as perf_teardown,
};
pub use quality::{VariantQuality, measure as measure_quality};
pub use report::generate as generate_report;
pub use sample::{BenchResult, CSV_HEADER, Sample, load_samples_csv, to_csv as samples_to_csv};
pub use spec::{RoutineSpec, VariantSpec};
pub use validation::validate;
pub use workload::{
    AllocHandle,
    Chain,
    OneOf,
    Program,
    ProgramBuilder,
    Shuffle,
    Stage,
    StageStrategy,
    Workload,
    WorkloadCtx,
    WorkloadItemKind,
    algo_call,
    branch_work,
    domain_work,
    graph_work,
    heavy_memory,
    light_scalar,
    mix,
    scalar_work,
};

/// Run the harness against one [`BenchConfig`] using the given
/// [`RoutineSpec`], spawning one worker subprocess per
/// `(variant × cooldown × pass × mode)`.
///
/// **No validation runs on this path.** See the crate docs: the checks live in
/// [`driver::drive_spec`], and a consumer calling this one directly calls
/// [`validation::validate`] itself if it wants them.
///
/// `workload` is accepted and not used. The orchestrator does not run the
/// workload; each worker subprocess builds its own from its own `main`, so the
/// value passed here reaches nothing. It stays in the signature because a
/// consumer holds one anyway and removing it would churn every call site for
/// no gain, but a workload passed here and a different one built in the
/// worker arm is not a configuration, it is a silent disagreement.
pub fn run(
    config: &BenchConfig,
    routine: &RoutineSpec,
    workload: &Workload,
) -> Result<BenchResult, BenchError> {
    harness::run_orchestrator(config, routine, workload)
}

/// Build a [`DataSet`] from a [`BenchResult`] for the given mode
/// (`"warm"` / `"cold"`), generate the markdown report via
/// [`generate_report`], and write it to `path`.
///
/// `mode` selects which subset of samples feeds the analysis.
/// The driver calls it once, for `"warm"`, writing the run's `report.md`.
///
/// **Throughput tables**: this variant does not auto-fill
/// `DataSet.meta.ops_per_call`, so the report skips the throughput /
/// Gops/s rows. Use [`write_report_for_routine`] to get throughput
/// tables filled from the Routine's `ops_per_call` declaration.
pub fn write_report(result: &BenchResult, mode: &str, path: &str) -> Result<(), BenchError> {
    let ds = result.dataset(mode);
    let md = generate_report(&ds, &result.title);
    std::fs::write(path, md).map_err(|e| BenchError::io("writing report.md", e))?;
    Ok(())
}

/// Routine-aware [`write_report`]: auto-fills `meta.ops_per_call`
/// from the [`RoutineSpec`] bridge so the report includes
/// throughput / Gops/s tables when the routine declares ops.
pub fn write_report_for_routine(
    result: &BenchResult,
    routine: &RoutineSpec,
    mode: &str,
    path: &str,
) -> Result<(), BenchError> {
    let ds = result.dataset_for_routine(routine, mode);
    let md = generate_report(&ds, &result.title);
    std::fs::write(path, md).map_err(|e| BenchError::io("writing report.md", e))?;
    Ok(())
}

/// Generate a run's report from its `samples.csv` without re-running
/// the orchestrator (#604: v1-parity bench findings markdown
/// generator).
///
/// Loads samples from `csv_path` via [`load_samples_csv`], wraps
/// them in a synthetic [`BenchResult`] carrying the given `title`,
/// and renders the markdown report for `mode` (typically `"warm"`
/// or `"cold"`) to `output_path`.
///
/// The synthetic result carries the CSV path as its `cache_path`
/// and an empty [`EnvMeta`]. Nothing in this crate reads the
/// run's `meta.json` back, so a report regenerated this way is
/// missing the environment the run happened in, and it is missing
/// the methodology too: `passes`, `runs_per_pass`, `batch_size`,
/// `harness_runs`, `cooldowns_ms` and `master_seed` are not
/// persisted anywhere, and [`DataSet::with_methodology`] is the only
/// way to supply them. For those, run the orchestrator via [`run`]
/// and feed the [`BenchResult`] through [`write_report`] directly.
///
/// Equivalent throughput-aware variant: [`report_from_csv_for_routine`].
pub fn report_from_csv(
    csv_path: &std::path::Path,
    output_path: &str,
    mode: &str,
    title: &str,
) -> Result<(), BenchError> {
    let samples = sample::load_samples_csv(csv_path)?;
    let result = BenchResult {
        title: title.to_string(),
        env: env::EnvMeta::default(),
        samples,
        cache_path: csv_path.display().to_string(),
        report_path: output_path.to_string(),
    };
    write_report(&result, mode, output_path)
}

/// Routine-aware [`report_from_csv`]: includes throughput / Gops/s
/// tables when the routine declares ops via its
/// [`mockspace_bench_core::RoutineBridge`].
pub fn report_from_csv_for_routine(
    csv_path: &std::path::Path,
    output_path: &str,
    mode: &str,
    title: &str,
    routine: &RoutineSpec,
) -> Result<(), BenchError> {
    let samples = sample::load_samples_csv(csv_path)?;
    let result = BenchResult {
        title: title.to_string(),
        env: env::EnvMeta::default(),
        samples,
        cache_path: csv_path.display().to_string(),
        report_path: output_path.to_string(),
    };
    write_report_for_routine(&result, routine, mode, output_path)
}
