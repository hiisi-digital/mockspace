//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each arm's distribution of each measure, and its difference from the
//! baseline over the seeds both measured.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{Better, Row};
use crate::analysis::{Stats, bootstrap_ci_median, compare};

/// One arm's values of one measure, summarised: how many seeds, the median with
/// the bounds of its 95% bootstrap interval, the mean, the least and greatest
/// value, and the means of the lowest and highest fifth.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Entry {
    /// How many values, one a seed.
    pub seeds:   usize,
    /// The median.
    pub median:  f64,
    /// The lower bound of the median's 95% interval.
    pub lo:      f64,
    /// The upper bound of the median's 95% interval.
    pub hi:      f64,
    /// The mean.
    pub mean:    f64,
    /// The least value.
    pub min:     f64,
    /// The greatest value.
    pub max:     f64,
    /// The mean of the lowest fifth of the values.
    pub low_20:  f64,
    /// The mean of the highest fifth of the values.
    pub high_20: f64,
}

impl Entry {
    /// The summary of `values`, its interval drawn with `seed`. `None` for no
    /// values.
    #[must_use]
    pub fn of(values: &[f64], seed: u64) -> Option<Entry> {
        if values.is_empty() {
            return None;
        }
        let mut v = values.to_vec();
        let s = Stats::from_values(&mut v);
        let (lo, median, hi) = bootstrap_ci_median(values, seed);
        Some(Entry {
            seeds: s.count,
            median,
            lo,
            hi,
            mean: s.mean,
            min: s.min,
            max: s.max,
            low_20: s.best_20pct,
            high_20: s.worst_20pct,
        })
    }
}

/// An arm's paired difference from the baseline in one measure, over the seeds
/// both measured: the median of `arm - baseline` per seed with its 95% interval.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Delta {
    /// The arm.
    pub arm:         String,
    /// The measure.
    pub measure:     String,
    /// How many seeds both measured.
    pub pairs:       usize,
    /// The median of the per-seed differences.
    pub median_diff: f64,
    /// The lower bound of its 95% interval; none under three pairs.
    pub lo:          Option<f64>,
    /// The upper bound of its 95% interval.
    pub hi:          Option<f64>,
    /// Whether the interval leaves out zero.
    pub significant: bool,
    /// Where it is significant and the measure ranks: whether the arm is the
    /// better of the two.
    pub better:      Option<bool>,
}

/// Every arm's entry of every measure it reported, and each arm's difference
/// from the baseline.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Analysis {
    /// The arm every difference is taken against.
    pub baseline: Option<String>,
    /// The entries, by arm and then by measure.
    pub arms:     BTreeMap<String, BTreeMap<String, Entry>>,
    /// The differences from the baseline, by arm and measure.
    pub deltas:   Vec<Delta>,
}

/// The values of each `(arm, measure)` ordered by seed index.
fn by_arm(rows: &[Row]) -> BTreeMap<(String, String), BTreeMap<u64, f64>> {
    let mut out: BTreeMap<(String, String), BTreeMap<u64, f64>> = BTreeMap::new();
    for r in rows {
        out.entry((r.arm.clone(), r.measure.clone()))
            .or_default()
            .insert(r.index, r.value);
    }
    out
}

impl Analysis {
    /// The analysis of `rows`. The baseline is `baseline` where that arm
    /// reported, otherwise the first arm by name; every interval is drawn with
    /// `seed`, so the same rows give the same numbers. `better` says, per
    /// measure, which way ranks; a measure it does not name ranks neither way.
    #[must_use]
    pub fn of(
        rows: &[Row],
        baseline: Option<&str>,
        better: &dyn Fn(&str) -> Better,
        seed: u64,
    ) -> Analysis {
        let series = by_arm(rows);
        let mut arms: BTreeMap<String, BTreeMap<String, Entry>> = BTreeMap::new();
        for ((arm, measure), values) in &series {
            let v: Vec<f64> = values.values().copied().collect();
            if let Some(e) = Entry::of(&v, seed) {
                arms.entry(arm.clone())
                    .or_default()
                    .insert(measure.clone(), e);
            }
        }
        let base = baseline
            .filter(|b| arms.contains_key(*b))
            .map(str::to_string)
            .or_else(|| arms.keys().next().cloned());
        let mut deltas = Vec::new();
        if let Some(base) = &base {
            for ((arm, measure), values) in &series {
                if arm == base {
                    continue;
                }
                let Some(base_values) = series.get(&(base.clone(), measure.clone())) else {
                    continue;
                };
                let (a, b): (Vec<f64>, Vec<f64>) = values
                    .iter()
                    .filter_map(|(i, v)| base_values.get(i).map(|bv| (*v, *bv)))
                    .unzip();
                if a.is_empty() {
                    continue;
                }
                let c = compare(&a, &b, seed);
                let (median_diff, lo, hi, significant) = if a.len() < 3 {
                    let d: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
                    (crate::analysis::median(&d), None, None, false)
                } else {
                    (
                        c.median_diff_ns,
                        Some(c.ci_lo_ns),
                        Some(c.ci_hi_ns),
                        c.significant,
                    )
                };
                let ranked = match better(measure) {
                    Better::Lower => Some(median_diff < 0.0),
                    Better::Higher => Some(median_diff > 0.0),
                    Better::Neither => None,
                };
                deltas.push(Delta {
                    arm: arm.clone(),
                    measure: measure.clone(),
                    pairs: a.len(),
                    median_diff,
                    lo,
                    hi,
                    significant,
                    better: if significant { ranked } else { None },
                });
            }
        }
        Analysis {
            baseline: base,
            arms,
            deltas,
        }
    }
}
