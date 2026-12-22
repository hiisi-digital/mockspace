//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The measures section of a run's report, and its lines on the terminal.

use super::{Analysis, Catalogue, Seeds};

/// A number in at most six significant digits, plain where that reads, in
/// scientific notation where the magnitude is far from one.
#[must_use]
pub fn fmt_value(v: f64) -> String {
    let a = v.abs();
    if a != 0.0 && !(1e-3 .. 1e6).contains(&a) {
        format!("{v:.4e}")
    } else {
        let s = format!("{v:.6}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if s == "-0" { "0".into() } else { s.to_string() }
    }
}

/// The section of `report.md`: per measure, a table of each arm's distribution,
/// then each arm's paired difference from the baseline.
#[must_use]
pub fn render_markdown(analysis: &Analysis, catalogue: &Catalogue, seeds: Seeds) -> String {
    let mut md = String::from("## Measures\n\n");
    md.push_str(&format!(
        "Each arm reported every measure below once per seed, at seed indices {} to {} of the \
         sequence of master seed `{:#x}`. A median's interval is its 95% bootstrap interval over the \
         seeds. A measure that depends only on the seed is the same on every machine, so the runs of \
         this commit on other machines add seeds to it; one that depends on the machine is compared \
         within one machine class.\n\n",
        seeds.start(),
        seeds.indices().end - 1,
        seeds.master()
    ));
    if let Some(base) = &analysis.baseline {
        md.push_str(&format!("Baseline for the differences: `{base}`.\n\n"));
    }
    for (name, d) in &catalogue.measures {
        md.push_str(&format!(
            "### `{name}` ({}, depends on the {}, {} is better)\n\n\
             | arm | seeds | median | 95% interval | mean | low 20% | high 20% | min | max |\n\
             |---|---|---|---|---|---|---|---|---|\n",
            d.unit,
            d.depends.word(),
            d.better.word()
        ));
        for (arm, measures) in &analysis.arms {
            let Some(e) = measures.get(name) else { continue };
            md.push_str(&format!(
                "| {arm} | {} | {} | [{}, {}] | {} | {} | {} | {} | {} |\n",
                e.seeds,
                fmt_value(e.median),
                fmt_value(e.lo),
                fmt_value(e.hi),
                fmt_value(e.mean),
                fmt_value(e.low_20),
                fmt_value(e.high_20),
                fmt_value(e.min),
                fmt_value(e.max)
            ));
        }
        let deltas: Vec<_> = analysis
            .deltas
            .iter()
            .filter(|x| &x.measure == name)
            .collect();
        if !deltas.is_empty() {
            md.push_str(
                "\n| arm | paired seeds | median of arm - baseline | 95% interval | verdict |\n|---|---|---|---|---|\n",
            );
            for x in deltas {
                let interval = match (x.lo, x.hi) {
                    (Some(lo), Some(hi)) => format!("[{}, {}]", fmt_value(lo), fmt_value(hi)),
                    _ => "under three pairs".into(),
                };
                let verdict = match (x.significant, x.better) {
                    (false, _) => "no difference shown",
                    (true, Some(true)) => "better",
                    (true, Some(false)) => "worse",
                    (true, None) => "differs",
                };
                md.push_str(&format!(
                    "| {} | {} | {} {} | {interval} | {verdict} |\n",
                    x.arm,
                    x.pairs,
                    fmt_value(x.median_diff),
                    d.unit
                ));
            }
        }
        md.push('\n');
    }
    md
}

/// The lines the driver prints for a cell's measures: one per arm and measure.
#[must_use]
pub fn render_terminal(analysis: &Analysis, catalogue: &Catalogue) -> String {
    let mut s = String::new();
    for (arm, measures) in &analysis.arms {
        for (name, e) in measures {
            let unit = catalogue.get(name).map(|d| d.unit.as_str()).unwrap_or("");
            s.push_str(&format!(
                "    {arm:<24} {name:<20} {:>12} {unit:<6} [{}, {}]  {} seeds\n",
                fmt_value(e.median),
                fmt_value(e.lo),
                fmt_value(e.hi),
                e.seeds
            ));
        }
    }
    s
}
