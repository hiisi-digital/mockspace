//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The driver's part in a cell's measures: which seeds the run takes, the
//! measure pass over the arms that declare any, the group the record holds, and
//! the two files and the history check.

use std::path::Path;

use mockspace_bench_layout::{self as layout, Cell};

use crate::config::BenchConfig;
use crate::measure::{self, Analysis, Better, Decl, Group, Row, Seeds};
use crate::quiet::Verdict;
use crate::sample::Sample;

/// The seed range this run of the cell measures: the block the command line
/// gave, or the first block no earlier run of the cell at `commit` from the
/// same master seed measured, on any machine class.
pub(super) fn seed_range(config: &BenchConfig, results_root: &Path, cell: &Cell, commit: &str) -> Seeds {
    let count = config.measure_seeds as u64;
    match config.seed_block {
        Some(block) => Seeds::block(config.master_seed, block, count),
        None => {
            let measured =
                measure::measured_indices(results_root, &config.bench, cell, commit, config.master_seed);
            Seeds::next_free(config.master_seed, count, &measured)
        },
    }
}

/// What the measure pass gave a cell: the record's group and every value.
pub(super) struct CellMeasures {
    pub(super) group: Group,
    pub(super) rows:  Vec<Row>,
}

/// The measures the harness read itself in a timed cell: `time`, and the
/// counters where a sample carries them.
fn harness_decls(timed: bool, samples: &[Sample]) -> Vec<Decl> {
    if !timed {
        return Vec::new();
    }
    let counted = samples.iter().any(|s| s.instructions != 0 || s.cycles != 0);
    measure::builtin_decls()
        .into_iter()
        .filter(|d| d.name == "time" || counted)
        .collect()
}

/// Run the measure pass over `arms`, the paths of the cell's arms that declare
/// measures, and gather the group. Every arm the pass refused is printed with
/// its reason. `None` where no arm declares any.
pub(super) fn run_pass(config: &BenchConfig, arms: &[String], seeds: Seeds, samples: &[Sample]) -> Option<CellMeasures> {
    if arms.is_empty() {
        return None;
    }
    let check = config.tuning.determinism_check_seeds.min(config.measure_seeds);
    eprintln!(
        "  measures: {} arm(s) at seed indices {}..{} of {:#x}",
        arms.len(),
        seeds.start,
        seeds.start + seeds.count,
        seeds.master
    );
    let measured = match measure::worker::measure_arms(arms, &config.bench_name, config.n, seeds, check, config.threaded) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("  MEASURES: the pass did not run: {e}");
            measure::worker::Measured {
                dropped: arms.iter().map(|a| (a.clone(), e.to_string())).collect(),
                ..Default::default()
            }
        },
    };
    for (path, reason) in &measured.dropped {
        eprintln!("  MEASURES REFUSED: {path} :: {reason}");
    }
    let catalogue = measured.catalogue;
    let better = |name: &str| catalogue.get(name).map(|d| d.better).unwrap_or(Better::Neither);
    let analysis = Analysis::of(
        &measured.rows,
        config.normalise_baseline.as_deref(),
        &better,
        config.master_seed,
    );
    Some(CellMeasures {
        group: Group {
            timed: config.timed,
            harness: harness_decls(config.timed, samples),
            catalogue: catalogue.clone(),
            seeds,
            analysis,
            dropped: measured.dropped,
        },
        rows:  measured.rows,
    })
}

/// The run's measures file, written once, where any value was reported.
pub(super) fn write_values(dir: &Path, m: &CellMeasures) -> Result<(), String> {
    if m.rows.is_empty() {
        return Ok(());
    }
    crate::harness::write_new(&dir.join(layout::MEASURES_FILE), measure::to_csv(&m.rows).as_bytes())
        .map_err(|e| format!("writing {}: {e}", layout::MEASURES_FILE))
}

/// The run's measure summary and the check of it against the history.
///
/// Withheld whole where the `after_cell` hook failed the cell. Where the
/// machine was not quiet enough, the rows of measures that depend on the
/// machine are withheld and those of measures of the seed alone written, since
/// how busy the machine was moves a timing and never a value the seed decides.
/// A row worse than the history is printed as a regression.
#[allow(clippy::too_many_arguments)]
pub(super) fn write_history(
    dir: &Path,
    results_root: &Path,
    config: &BenchConfig,
    cell: &Cell,
    machine: &str,
    commit: &str,
    m: &CellMeasures,
    cell_failed: bool,
    verdict: Verdict,
) -> Result<(), String> {
    let rows = measure::summary_rows(
        &m.group.analysis,
        &m.group.catalogue,
        crate::history::timestamp(),
        commit,
        &cell.name(),
        config.n,
    );
    if cell_failed || rows.is_empty() {
        return Ok(());
    }
    let kept: Vec<measure::SummaryRow> = if verdict == Verdict::Unmet {
        rows.into_iter()
            .filter(|r| r.depends == measure::Depends::Seed)
            .collect()
    } else {
        rows
    };
    let historical = measure::load_history(results_root, &config.bench, cell, machine);
    for moved in measure::detect_moves(&kept, &historical, 5) {
        if moved.worse {
            eprintln!("  REGRESSION: {}", moved.render(&config.bench_name));
        }
    }
    if kept.is_empty() {
        return Ok(());
    }
    crate::harness::write_new(
        &dir.join(layout::MEASURE_SUMMARY_FILE),
        measure::render_summary(&kept).as_bytes(),
    )
    .map_err(|e| format!("writing {}: {e}", layout::MEASURE_SUMMARY_FILE))
}

/// The report of a cell that timed nothing: its title and its measures.
pub(super) fn experiment_report(title: &str, m: &CellMeasures) -> String {
    format!(
        "# {title}\n\nAn experiment: the arms were not timed, and report the measures below.\n\n{}",
        measure::report::render_markdown(&m.group.analysis, &m.group.catalogue, m.group.seeds)
    )
}

/// The measures section a timed cell's report ends with.
pub(super) fn report_section(m: &CellMeasures) -> String {
    format!("\n{}", measure::report::render_markdown(&m.group.analysis, &m.group.catalogue, m.group.seeds))
}

/// The terminal lines of a cell's measures.
pub(super) fn terminal(m: &CellMeasures) -> String {
    measure::report::render_terminal(&m.group.analysis, &m.group.catalogue)
}

/// Whether the pass measured nothing: it ran and refused every arm.
pub(super) fn nothing_measured(m: &CellMeasures) -> bool {
    m.group.catalogue.is_empty()
}
