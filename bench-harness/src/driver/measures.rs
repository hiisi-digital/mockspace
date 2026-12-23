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

/// How many seeds a run of the cell measures, as the range takes it.
pub(super) fn seed_count(config: &BenchConfig) -> std::num::NonZeroU64 {
    // A `usize` fits a `u64` on every target the harness builds for, and a
    // nonzero one stays nonzero.
    std::num::NonZeroU64::try_from(config.measure_seeds).unwrap_or(std::num::NonZeroU64::MAX)
}

/// The seed range this run of the cell measures: the block the command line
/// gave, or the first block no earlier run of the cell at `commit` from the
/// same master seed measured, on any machine class. Refused where the block's
/// indices do not fit a `u64`, or where an earlier run of the cell does not
/// read.
pub(super) fn seed_range(
    config: &BenchConfig,
    results_root: &Path,
    cell: &Cell,
    commit: &str,
) -> Result<Seeds, String> {
    let count = seed_count(config);
    let range = match config.seed_block {
        Some(block) => Seeds::block(config.master_seed, block, count),
        None => {
            let measured = measure::measured_indices(
                results_root,
                &config.bench,
                cell,
                commit,
                config.master_seed,
            )?;
            Seeds::next_free(config.master_seed, count, &measured)
        },
    };
    range.ok_or_else(|| {
        format!(
            "seed block {:?} of {count} seeds runs past the last seed index",
            config.seed_block
        )
    })
}

/// The paths of the cell's arms that declare measures, every arm of an
/// experiment and in a timed cell those that export them, once their
/// declarations are read and agree. An arm whose declarations do not read, and
/// two arms declaring one name differently, refuse the whole cell: the reason
/// names the arm, or both arms and the measure.
pub(super) fn declarations(config: &BenchConfig) -> Result<Vec<String>, String> {
    let mut catalogue = measure::Catalogue::default();
    let mut declaring = Vec::new();
    for path in config.variant_paths.iter().map(|p| p.display().to_string()) {
        if config.timed && !measure::worker::exports_measures(&path) {
            continue;
        }
        let (arm, decls) = measure::worker::preflight_measures(&path)
            .map_err(|e| format!("{path}: its measures: {e}"))?;
        catalogue.add(&arm, &decls)?;
        declaring.push(path);
    }
    Ok(declaring)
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
pub(super) fn run_pass(
    config: &BenchConfig,
    arms: &[String],
    seeds: Seeds,
    samples: &[Sample],
) -> Option<CellMeasures> {
    if arms.is_empty() {
        return None;
    }
    let check = config
        .tuning
        .determinism_check_seeds
        .min(config.measure_seeds.get());
    eprintln!(
        "  measures: {} arm(s) at seed indices {}..{} of {:#x}",
        arms.len(),
        seeds.start(),
        seeds.indices().end,
        seeds.master()
    );
    let measured = match measure::worker::measure_arms(
        arms,
        &config.bench_name,
        config.n,
        seeds,
        check,
        config.threaded,
    ) {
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
    let better = |name: &str| {
        catalogue
            .get(name)
            .map(|d| d.better)
            .unwrap_or(Better::Neither)
    };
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
    crate::harness::write_new(
        &dir.join(layout::MEASURES_FILE),
        measure::to_csv(&m.rows).as_bytes(),
    )
    .map_err(|e| format!("writing {}: {e}", layout::MEASURES_FILE))
}

/// Where one cell's run is written and what it is read against: its run
/// directory, the results root its history is in, its config, its cell, the
/// machine class it ran on and the commit it measured.
pub(super) struct CellRun<'a> {
    pub(super) dir:          &'a Path,
    pub(super) results_root: &'a Path,
    pub(super) config:       &'a BenchConfig,
    pub(super) cell:         &'a Cell,
    pub(super) machine:      &'a str,
    pub(super) commit:       &'a str,
}

/// How a cell came out once it was measured: whether its `after_cell` hook
/// failed it, and the verdict on how quiet the machine was.
#[derive(Clone, Copy)]
pub(super) struct Outcome {
    pub(super) cell_failed: bool,
    pub(super) verdict:     Verdict,
}

/// The run's measure summary and the check of it against the history.
///
/// Withheld whole where the `after_cell` hook failed the cell. Where the
/// machine was not quiet enough, the rows of measures that depend on the
/// machine are withheld and those of measures of the seed alone written, since
/// how busy the machine was moves a timing and never a value the seed decides.
/// A row worse than the history is printed as a regression.
pub(super) fn write_history(
    run: &CellRun<'_>,
    m: &CellMeasures,
    outcome: Outcome,
) -> Result<(), String> {
    let &CellRun {
        dir,
        results_root,
        config,
        cell,
        machine,
        commit,
    } = run;
    let Outcome {
        cell_failed,
        verdict,
    } = outcome;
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
    format!(
        "\n{}",
        measure::report::render_markdown(&m.group.analysis, &m.group.catalogue, m.group.seeds)
    )
}

/// The terminal lines of a cell's measures.
pub(super) fn terminal(m: &CellMeasures) -> String {
    measure::report::render_terminal(&m.group.analysis, &m.group.catalogue)
}

/// Whether the pass measured nothing: it ran and refused every arm.
pub(super) fn nothing_measured(m: &CellMeasures) -> bool {
    m.group.catalogue.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::{Catalogue, Depends, Entry};

    /// A cell whose arm reports one measure of the seed and one of the machine.
    fn cell_measures() -> CellMeasures {
        let decl = |name: &str, depends| {
            Decl {
                name: name.into(),
                unit: "1".into(),
                depends,
                better: Better::Lower,
            }
        };
        let mut catalogue = Catalogue::default();
        catalogue
            .add("arm", &[
                decl("error", Depends::Seed),
                decl("peak", Depends::Machine),
            ])
            .unwrap();
        let entry = Entry::of(&[1.0, 2.0, 3.0], 1).unwrap();
        let mut analysis = Analysis::default();
        let per_arm = analysis.arms.entry("arm".into()).or_default();
        per_arm.insert("error".into(), entry);
        per_arm.insert("peak".into(), entry);
        CellMeasures {
            group: Group {
                timed: false,
                harness: Vec::new(),
                catalogue,
                seeds: Seeds::block(1, 0, std::num::NonZeroU64::new(3).unwrap()).unwrap(),
                analysis,
                dropped: Vec::new(),
            },
            rows:  Vec::new(),
        }
    }

    /// The measures written to the history for one verdict and hook outcome.
    fn written(verdict: Verdict, cell_failed: bool) -> Vec<String> {
        let root = mockspace_manifest::scratch::held();
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("run");
        std::fs::create_dir_all(&dir).unwrap();
        let config = BenchConfig::default();
        let cell = Cell {
            sweep: "b".into(),
            n:     1,
        };
        let results_root = root.join("results");
        let run = CellRun {
            dir:          &dir,
            results_root: &results_root,
            config:       &config,
            cell:         &cell,
            machine:      "m",
            commit:       "c",
        };
        write_history(&run, &cell_measures(), Outcome {
            cell_failed,
            verdict,
        })
        .unwrap();
        let out = match std::fs::read_to_string(dir.join(layout::MEASURE_SUMMARY_FILE)) {
            Ok(text) => {
                measure::parse_summary(&text)
                    .unwrap()
                    .into_iter()
                    .map(|r| r.measure)
                    .collect()
            },
            Err(_) => Vec::new(),
        };
        std::fs::remove_dir_all(&root).ok();
        out
    }

    /// A quiet machine writes every row; a busy one keeps the rows of the seed
    /// and withholds those of the machine; a cell the hook failed writes none.
    #[test]
    fn the_history_keeps_only_what_the_cell_s_outcome_admits() {
        assert_eq!(written(Verdict::Met, false), ["error", "peak"]);
        assert_eq!(written(Verdict::Undeclared, false), ["error", "peak"]);
        assert_eq!(written(Verdict::Unmet, false), ["error"]);
        assert_eq!(written(Verdict::Met, true), Vec::<String>::new());
        assert_eq!(written(Verdict::Unmet, true), Vec::<String>::new());
    }
}
