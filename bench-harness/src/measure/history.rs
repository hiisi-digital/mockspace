//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The history of a cell's measures: one row per arm and measure per run, in
//! the run's [`MEASURE_SUMMARY_FILE`](mockspace_bench_layout::MEASURE_SUMMARY_FILE),
//! and the check of a run's rows against the rows before them.

use mockspace_bench_layout::MEASURE_SUMMARY_HEADER;

use super::{Analysis, Better, Catalogue, Depends};

/// One row of a run's measure summary.
#[derive(Clone, Debug, PartialEq)]
pub struct SummaryRow {
    /// The run's start, unix seconds.
    pub timestamp:  u64,
    /// The commit the run measured.
    pub git_commit: String,
    /// The cell, `<sweep>_n<point>`.
    pub benchmark:  String,
    /// The arm.
    pub variant:    String,
    /// The point.
    pub n:          usize,
    /// The measure.
    pub measure:    String,
    /// Its unit.
    pub unit:       String,
    /// What it depends on.
    pub depends:    Depends,
    /// Which way is better.
    pub better:     Better,
    /// How many seeds.
    pub seeds:      usize,
    /// The median.
    pub median:     f64,
    /// The lower bound of the median's 95% interval.
    pub lo:         f64,
    /// The upper bound of the median's 95% interval.
    pub hi:         f64,
    /// The mean.
    pub mean:       f64,
    /// The least value.
    pub min:        f64,
    /// The greatest value.
    pub max:        f64,
}

/// The rows of one run's measures: one for each arm and measure in `analysis`,
/// in arm and then measure order.
#[must_use]
pub fn summary_rows(
    analysis: &Analysis,
    catalogue: &Catalogue,
    timestamp: u64,
    commit: &str,
    cell: &str,
    n: usize,
) -> Vec<SummaryRow> {
    let mut out = Vec::new();
    for (arm, measures) in &analysis.arms {
        for (name, e) in measures {
            let Some(d) = catalogue.get(name) else { continue };
            out.push(SummaryRow {
                timestamp,
                git_commit: crate::history::ledger_commit(commit),
                benchmark: cell.to_string(),
                variant: arm.clone(),
                n,
                measure: name.clone(),
                unit: d.unit.clone(),
                depends: d.depends,
                better: d.better,
                seeds: e.seeds,
                median: e.median,
                lo: e.lo,
                hi: e.hi,
                mean: e.mean,
                min: e.min,
                max: e.max,
            });
        }
    }
    out
}

/// The summary file of `rows`: the header, then a row a line, every number in
/// the shortest form that reads back as the same number.
#[must_use]
pub fn render_summary(rows: &[SummaryRow]) -> String {
    let mut out = format!("{MEASURE_SUMMARY_HEADER}\n");
    for r in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.timestamp,
            r.git_commit,
            r.benchmark,
            r.variant,
            r.n,
            r.measure,
            r.unit,
            r.depends.word(),
            r.better.word(),
            r.seeds,
            r.median,
            r.lo,
            r.hi,
            r.mean,
            r.min,
            r.max
        ));
    }
    out
}

/// The rows of a measure summary file. A file with no `measures_v1` header, or
/// a row that does not read, is refused with its line number.
pub fn parse_summary(text: &str) -> Result<Vec<SummaryRow>, String> {
    let mut lines = text.lines().enumerate();
    match lines.next() {
        Some((_, h)) if h == MEASURE_SUMMARY_HEADER => {},
        Some((_, h)) => return Err(format!("line 1 is `{h}`, not the measures_v1 header")),
        None => return Err("the file is empty, with no header".into()),
    }
    let mut out = Vec::new();
    for (i, line) in lines {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let bad = |what: &str| format!("line {}: {what}: `{line}`", i + 1);
        if f.len() != 16 {
            return Err(bad("not sixteen fields"));
        }
        let num = |k: usize| {
            f[k].parse::<f64>()
                .map_err(|_| bad("a value is not a number"))
        };
        out.push(SummaryRow {
            timestamp:  f[0]
                .parse()
                .map_err(|_| bad("the timestamp is not a number"))?,
            git_commit: f[1].to_string(),
            benchmark:  f[2].to_string(),
            variant:    f[3].to_string(),
            n:          f[4].parse().map_err(|_| bad("the point is not a number"))?,
            measure:    f[5].to_string(),
            unit:       f[6].to_string(),
            depends:    Depends::from_word(f[7])
                .ok_or_else(|| bad("`depends` is not machine or seed"))?,
            better:     Better::from_word(f[8])
                .ok_or_else(|| bad("`better` is not lower, higher or neither"))?,
            seeds:      f[9]
                .parse()
                .map_err(|_| bad("the seed count is not a number"))?,
            median:     num(10)?,
            lo:         num(11)?,
            hi:         num(12)?,
            mean:       num(13)?,
            min:        num(14)?,
            max:        num(15)?,
        });
    }
    Ok(out)
}

/// Every measure summary row of one cell's earlier runs a check reads: rows of
/// a measure that depends on the machine from runs on `machine`, the rest from
/// runs on every machine class. A run with no measure summary adds nothing.
#[must_use]
pub fn load_cell(
    results_root: &std::path::Path,
    bench: &str,
    cell: &mockspace_bench_layout::Cell,
    machine: &str,
) -> Vec<SummaryRow> {
    mockspace_bench_layout::runs(results_root)
        .into_iter()
        .filter(|r| r.bench == bench && &r.cell == cell)
        .flat_map(|r| {
            let text =
                std::fs::read_to_string(r.dir.join(mockspace_bench_layout::MEASURE_SUMMARY_FILE))
                    .ok();
            let rows = text
                .and_then(|t| parse_summary(&t).ok())
                .unwrap_or_default();
            rows.into_iter()
                .filter(move |row| row.depends == Depends::Seed || r.machine == machine)
        })
        .collect()
}

/// One arm's measure against its own history.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    /// The arm.
    pub variant:    String,
    /// The measure.
    pub measure:    String,
    /// The change of the median against the median of the past medians, in
    /// percent of the latter.
    pub pct_change: f64,
    /// The whole interval moved past where the past intervals reached, in the
    /// direction that is worse. Never for a measure that ranks neither way.
    pub worse:      bool,
}

impl Moved {
    /// The operator's line.
    #[must_use]
    pub fn render(&self, bench: &str) -> String {
        format!(
            "{bench} {} {} {:+.1}% vs history",
            self.variant, self.measure, self.pct_change
        )
    }
}

/// Each current row against the last `window` earlier rows of the same arm,
/// measure and point. A measure that depends only on the seed is compared with
/// the rows of other commits, from every machine class, since a run of the same
/// commit measures the same quantity on other seeds; one that depends on the
/// machine with the rows of the same machine class, which the caller hands over.
///
/// Worse is the current interval lying wholly past the median of the past
/// bounds on the worse side: for a measure where lower is better, its lower
/// bound above the median of the past upper bounds; where higher is better, its
/// upper bound below the median of the past lower bounds. A row with no history
/// gives no line.
#[must_use]
pub fn detect_moves(
    current: &[SummaryRow],
    historical: &[SummaryRow],
    window: usize,
) -> Vec<Moved> {
    let mut out = Vec::new();
    for c in current {
        let mut past: Vec<&SummaryRow> = historical
            .iter()
            .filter(|h| {
                h.variant == c.variant
                    && h.measure == c.measure
                    && h.n == c.n
                    && h.timestamp < c.timestamp
                    && (c.depends == Depends::Machine || h.git_commit != c.git_commit)
            })
            .collect();
        past.sort_by_key(|h| h.timestamp);
        let k = window.min(past.len());
        if k == 0 {
            continue;
        }
        let w = &past[past.len() - k ..];
        let med = crate::analysis::median(&w.iter().map(|h| h.median).collect::<Vec<f64>>());
        let his = crate::analysis::median(&w.iter().map(|h| h.hi).collect::<Vec<f64>>());
        let los = crate::analysis::median(&w.iter().map(|h| h.lo).collect::<Vec<f64>>());
        let pct = if med != 0.0 { (c.median - med) / med.abs() * 100.0 } else { 0.0 };
        let worse = match c.better {
            Better::Lower => c.lo > his,
            Better::Higher => c.hi < los,
            Better::Neither => false,
        };
        out.push(Moved {
            variant: c.variant.clone(),
            measure: c.measure.clone(),
            pct_change: pct,
            worse,
        });
    }
    out
}
