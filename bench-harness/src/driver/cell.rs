//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One cell, from its preflight to its numbers: the arms checked, validated
//! where they are timed, the measures they declare agreed on, then timed and
//! measured, or measured alone in an experiment. What the cell's run directory
//! is written from is what this returns.

use std::path::{Path, PathBuf};

use super::measures::{self, CellMeasures};
use super::{ROW_MODE, cell_of, samples, timeable_after_validation};
use crate::config::BenchConfig;
use crate::interval::Analysis;
use crate::sample::BenchResult;
use crate::spec::RoutineSpec;
use crate::workload::Workload;
use crate::{harness, validation};

/// What a cell that ran gives: its result, the analysis of its time where it
/// was timed, its measures where its arms declare any, and the arms dropped on
/// the way.
pub(super) struct Ran {
    pub(super) result:   BenchResult,
    pub(super) analysis: Option<Analysis>,
    pub(super) measures: Option<CellMeasures>,
    pub(super) dropped:  Vec<String>,
}

/// How a cell came out.
pub(super) enum Step {
    /// It ran, boxed since a result is far larger than the other outcomes.
    Ran(Box<Ran>),
    /// Nothing of it is recorded; the lines above say why.
    Skip,
    /// The run stops.
    Abort,
}

/// What one cell runs with besides its config: the routine its inputs come
/// from, the workload around a timed call, the results root its earlier runs
/// are in, and the report path an experiment's result names.
pub(super) struct Inputs<'a> {
    pub(super) routine:       &'a RoutineSpec,
    pub(super) workload:      &'a Workload,
    pub(super) results_root:  &'a Path,
    pub(super) findings_path: &'a str,
}

/// The failures that decide the run's exit status, as the cells set them.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Failures {
    /// An arm or a cell was refused before it ran.
    pub(super) refused:  bool,
    /// A `required` bench dropped an arm.
    pub(super) required: bool,
}

/// Run one cell, setting `failures` as the driver's exit status reads them.
pub(super) fn run(config: &mut BenchConfig, inputs: &Inputs<'_>, failures: &mut Failures) -> Step {
    let &Inputs {
        routine,
        workload,
        results_root,
        findings_path,
    } = inputs;
    // ── preflight: every variant loads and fits its routine ──
    // Before validation, which needs two variants and so never sees a
    // bench of one, and before any worker, which would run a refused
    // variant into an empty sample set. A refusal fails the run and
    // takes out only its own variant; the rest of the cell, and every
    // other cell, still runs and is promoted.
    // An experiment's arms export measures and need not export a timed
    // entry, so they are checked for what the measure worker loads.
    {
        let (n, output_size, timed) = (config.n, routine.bridge.output_size, config.timed);
        let preflight = |p: &str| {
            if timed {
                harness::preflight_variant(p, n, output_size)
            } else {
                crate::measure::worker::preflight_measures(p).map(|_| ())
            }
        };
        config.variant_paths.retain(|path| {
            match preflight(&path.display().to_string()) {
                Ok(()) => true,
                Err(reason) => {
                    eprintln!("  REFUSED: {} :: {reason}", path.display());
                    failures.refused = true;
                    false
                },
            }
        });
        if config.variant_paths.is_empty() {
            eprintln!(
                "  SKIPPED: every variant of `{}` n={} was refused; nothing to measure",
                config.bench_name, config.n
            );
            return Step::Skip;
        }
    }

    // ── pre-run validation (feeds `required`) ──
    // An experiment's arms are not compared by their outputs: each answers
    // with its measures, which the measure pass checks seed by seed.
    let mut dropped: Vec<String> = Vec::new();
    if config.timed && config.variant_paths.len() >= 2 {
        let path_strings: Vec<String> = config
            .variant_paths
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        // Disassembly dup-check before timing: two variants that compile to
        // identical machine code will benchmark identically, so a measured
        // "difference" between them would be pure noise. This is a fairness
        // guard (it catches a comparison that is secretly against itself, e.g.
        // an axis value that the optimizer collapsed into another), and it is
        // cheap (one objdump per variant, once, before the run). Warn-only: a
        // legitimately-identical pair is the bench's call, not a hard error.
        crate::disasm::check_duplicates(&path_strings);
        let outcome = validation::validate(
            routine,
            &path_strings,
            config.n,
            &config.bench_name,
            config.max_call_us,
            Some(&config.tuning),
        );
        match &outcome {
            Ok(survivors) => {
                let lost = path_strings.len() - survivors.len();
                if lost > 0 {
                    eprintln!("  VALIDATION: {lost} variant(s) dropped");
                }
            },
            Err(e) => eprintln!("  VALIDATION ERROR: {e}"),
        }
        let (timeable, lost) = timeable_after_validation(outcome.as_deref(), &path_strings);
        dropped.extend(lost);
        config.variant_paths = timeable.iter().map(PathBuf::from).collect();
        if config.required && !dropped.is_empty() {
            failures.required = true;
        }
        if config.variant_paths.is_empty() {
            eprintln!(
                "  SKIPPED: every variant of `{}` n={} failed validation; \
                 nothing to measure",
                config.bench_name, config.n
            );
            return Step::Skip;
        }
    } else {
        // A single-variant bench has nothing to cross-validate
        // against; `validate` requires two, so it is skipped and
        // the `required` flag has no validation to act on here.
    }

    // ── the measures the arms declare: read from each arm that declares any,
    // agreed on by every arm, or the cell is refused ──
    let declaring = match measures::declarations(config) {
        Ok(d) => d,
        Err(reason) => {
            eprintln!(
                "  REFUSED: `{}` n={}: {reason}",
                config.bench_name, config.n
            );
            failures.refused = true;
            return Step::Skip;
        },
    };

    // ── seed range of the measures: the block given, or the first block no
    // earlier run of the cell at this commit measured ──
    let cell = cell_of(config);
    let seeds = match measures::seed_range(config, results_root, &cell, &crate::env::run_commit()) {
        Ok(s) => s,
        Err(reason) => {
            eprintln!(
                "  REFUSED: `{}` n={}: {reason}",
                config.bench_name, config.n
            );
            failures.refused = true;
            return Step::Skip;
        },
    };

    // ── timed run, then the measure pass over the arms that declare
    // measures; an experiment runs the measure pass alone, around which the
    // machine is read ──
    let (result, analysis, cell_measures) = if config.timed {
        let result = match harness::run_orchestrator(config, routine, workload) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("error: bench `{}` n={}: {e}", config.bench_name, config.n);
                if config.required {
                    failures.required = true;
                }
                return Step::Skip;
            },
        };
        // Samples are labelled by the variant's exported `bench_name`, and
        // every grouping downstream keys on that label. Two dylibs exporting
        // one name therefore merge into a single arm carrying samples from
        // both, and the median that comes out is internally consistent and
        // describes neither of them, which is the worst shape a wrong number
        // can take. The manifest cannot catch this: the name lives in the
        // dylib, not in the path.
        // A worker that failed or was killed leaves no samples and so no name
        // either, which reads exactly like a collision; no samples at all is
        // only ever that, and fewer names with some samples is either.
        {
            let labels: Vec<&str> = result.samples.iter().map(|s| s.variant.as_str()).collect();
            match samples::names(&labels, config.variant_paths.len()) {
                samples::Names::Whole => {},
                samples::Names::NoneLeft => {
                    eprintln!(
                        "error: bench `{}` n={} ran {} variants and none left a sample: \
                         every worker failed or was killed, as the lines above say.",
                        config.bench_name,
                        config.n,
                        config.variant_paths.len(),
                    );
                    return Step::Abort;
                },
                samples::Names::Fewer {
                    names,
                } => {
                    eprintln!(
                        "error: bench `{}` n={} ran {} variants whose samples carry only \
                         {names} distinct names: a worker above failed or was killed, or \
                         two variants export the same `bench_name`, so their samples \
                         merged and the reported median would describe neither. Give each \
                         variant its own name.",
                        config.bench_name,
                        config.n,
                        config.variant_paths.len(),
                    );
                    return Step::Abort;
                },
            }
        }
        // Each arm's numbers, worked out once from the samples and used three
        // times: the record, which is written here, before the report and the
        // hook; the rows of the run's summary; and the table the run prints.
        let analysis = Analysis::of(
            &result.samples,
            ROW_MODE,
            crate::interval::batches_per_worker(config.runs_per_pass, config.batch_size),
            config.master_seed,
        );
        let m = measures::run_pass(config, &declaring, seeds, &result.samples);
        (result, Some(analysis), m)
    } else {
        let (m, observed) = crate::observe::observe(
            &crate::observe::LiveMachine,
            &crate::observe::MonotonicClock::start(),
            &config.quiet.processes,
            || measures::run_pass(config, &declaring, seeds, &[]),
        );
        // The environment is collected after the pass, as a timed cell's is
        // after its last timed pass.
        let mut env = crate::env::collect_env_meta();
        env.observed = Some(observed);
        let result = BenchResult {
            title: config.title.clone(),
            env,
            samples: Vec::new(),
            cache_path: String::new(),
            report_path: findings_path.to_string(),
        };
        (result, None, m)
    };
    if let Some(m) = &cell_measures {
        for (path, reason) in &m.group.dropped {
            dropped.push(format!("{path} (measures: {reason})"));
        }
        if !m.group.dropped.is_empty() {
            // An experiment's arm refused by the pass did not run at all,
            // as one refused at preflight; a timed arm's measures are
            // dropped as a validation drop is.
            if !config.timed {
                failures.refused = true;
            } else if config.required {
                failures.required = true;
            }
        }
    }
    if !config.timed
        && cell_measures
            .as_ref()
            .is_none_or(measures::nothing_measured)
    {
        eprintln!(
            "  SKIPPED: no arm of `{}` n={} reported a measure; nothing to record",
            config.bench_name, config.n
        );
        return Step::Skip;
    }
    Step::Ran(Box::new(Ran {
        result,
        analysis,
        measures: cell_measures,
        dropped,
    }))
}
