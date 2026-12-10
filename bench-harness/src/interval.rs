//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The numbers of one arm: its median, the interval around it, and how many
//! worker processes they rest on.
//!
//! The unit of the interval is the worker process: the warm batches of one arm
//! in one worker process, told apart by harness run, pass and cooldown. The
//! median is the one median the harness has, [`crate::analysis::median`] over
//! every warm batch of the arm. From two to five worker processes the bounds
//! are the least and the greatest worker median; from six they are the median
//! less and plus the distances of the bootstrap of the worker medians.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::analysis::{bootstrap_ci_median, median};
use crate::sample::Sample;

/// The least number of worker processes whose bounds come from the bootstrap
/// of their medians; below it the bounds are the least and greatest median.
pub const BOOTSTRAP_FROM: usize = 6;

/// The coverage of the bootstrap's interval, which is nominal.
pub const BOOTSTRAP_COVERAGE: f64 = 0.95;

/// The warm batches of one arm in one worker process.
#[derive(Clone, Debug, PartialEq)]
pub struct Worker {
    /// The harness run the worker process belonged to.
    pub run:         usize,
    /// The pass within it.
    pub pass:        usize,
    /// The cooldown before it, in milliseconds.
    pub cooldown_ms: u64,
    /// Its batches, `algo_ns` of each, in the order the samples hold them.
    pub batches:     Vec<f64>,
}

/// One arm's numbers in one mode: what `analysis.<arm>.<mode>` of the record
/// holds, and what the row of `summary.tsv` is written from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    median_ns:     f64,
    ci_lo_ns:      f64,
    ci_hi_ns:      f64,
    workers:       usize,
    workers_short: usize,
    coverage:      Option<f64>,
}

impl Entry {
    /// An entry whose bounds are on their own sides of the median: a lower bound
    /// above the median is the median, and so is an upper bound below it. No
    /// entry holds a bound on the wrong side, so every reader of one can rely on
    /// `ci_lo_ns <= median_ns <= ci_hi_ns`.
    fn new(
        median_ns: f64,
        ci_lo_ns: f64,
        ci_hi_ns: f64,
        workers: usize,
        workers_short: usize,
        coverage: Option<f64>,
    ) -> Self {
        Self {
            median_ns,
            ci_lo_ns: ci_lo_ns.min(median_ns),
            ci_hi_ns: ci_hi_ns.max(median_ns),
            workers,
            workers_short,
            coverage,
        }
    }

    /// The median of every batch of the arm in the mode.
    #[must_use]
    pub const fn median_ns(&self) -> f64 {
        self.median_ns
    }

    /// The lower bound, never above the median.
    #[must_use]
    pub const fn ci_lo_ns(&self) -> f64 {
        self.ci_lo_ns
    }

    /// The upper bound, never below the median.
    #[must_use]
    pub const fn ci_hi_ns(&self) -> f64 {
        self.ci_hi_ns
    }

    /// The worker processes with at least one batch.
    #[must_use]
    pub const fn workers(&self) -> usize {
        self.workers
    }

    /// Those among them with fewer batches than a worker process runs.
    #[must_use]
    pub const fn workers_short(&self) -> usize {
        self.workers_short
    }

    /// The coverage the bounds are built for, `None` at one worker process.
    #[must_use]
    pub const fn coverage(&self) -> Option<f64> {
        self.coverage
    }
}

/// Every arm's entries, keyed by the arm's exported name and then by mode.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Analysis(BTreeMap<String, BTreeMap<String, Entry>>);

impl Analysis {
    /// The arms' entries for `mode`, from the samples of a cell.
    #[must_use]
    pub fn of(samples: &[Sample], mode: &str, batches_per_worker: usize, seed: u64) -> Self {
        let mut arms: BTreeMap<String, BTreeMap<String, Entry>> = BTreeMap::new();
        for arm in arm_names(samples, mode) {
            if let Some(e) = entry_of(&workers_of(samples, &arm, mode), batches_per_worker, seed) {
                arms.entry(arm).or_default().insert(mode.to_string(), e);
            }
        }
        Self(arms)
    }

    /// The entry of `arm` in `mode`, where it has one.
    #[must_use]
    pub fn entry(&self, arm: &str, mode: &str) -> Option<&Entry> {
        self.0.get(arm)?.get(mode)
    }

    /// The arms that have an entry in `mode`, in name order, each with it.
    pub fn in_mode<'a>(&'a self, mode: &'a str) -> impl Iterator<Item = (&'a str, &'a Entry)> {
        self.0
            .iter()
            .filter_map(move |(arm, modes)| Some((arm.as_str(), modes.get(mode)?)))
    }
}

/// The arms with a sample in `mode`, in name order.
fn arm_names(samples: &[Sample], mode: &str) -> Vec<String> {
    let mut names: Vec<String> = samples
        .iter()
        .filter(|s| s.mode == mode)
        .map(|s| s.variant.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The worker processes of `arm` in `mode`, in the order of harness run, pass
/// and cooldown. A worker process that left no sample is not here.
#[must_use]
pub fn workers_of(samples: &[Sample], arm: &str, mode: &str) -> Vec<Worker> {
    let keyed: Vec<(usize, usize, u64, f64)> = samples
        .iter()
        .filter(|s| s.mode == mode && s.variant == arm)
        .map(|s| (s.run, s.pass, s.cooldown_ms, s.algo_ns))
        .collect();
    workers_from_keyed(&keyed)
}

/// The worker processes of one arm from its batches keyed as the analysis keeps
/// them, `(run, pass, cooldown, algo_ns)`, in the order of that key.
#[must_use]
pub fn workers_from_keyed(keyed: &[(usize, usize, u64, f64)]) -> Vec<Worker> {
    let mut by_key: BTreeMap<(usize, usize, u64), Vec<f64>> = BTreeMap::new();
    for &(run, pass, cooldown_ms, ns) in keyed {
        by_key.entry((run, pass, cooldown_ms)).or_default().push(ns);
    }
    by_key
        .into_iter()
        .map(|((run, pass, cooldown_ms), batches)| {
            Worker {
                run,
                pass,
                cooldown_ms,
                batches,
            }
        })
        .collect()
}

/// How many warm batches one worker process runs: `runs_per_pass / batch_size`,
/// which is what the worker computes, with a batch size of zero read as one. The
/// one place the count is written for the numbers of an arm, the driver's and
/// the report's alike.
#[must_use]
pub const fn batches_per_worker(runs_per_pass: usize, batch_size: usize) -> usize {
    runs_per_pass / if batch_size == 0 { 1 } else { batch_size }
}

/// The coverage the bounds are built for at `n` worker processes: `1 - 2^(1 - n)`
/// from two to five, exact where the worker medians are alike and independent;
/// 0.95 from six, the bootstrap's; `None` at one.
#[must_use]
pub fn coverage_at(n: usize) -> Option<f64> {
    match n {
        0 | 1 => None,
        2 ..= 5 => Some(1.0 - 0.5_f64.powi(n as i32 - 1)),
        _ => Some(BOOTSTRAP_COVERAGE),
    }
}

/// The entry of one arm in one mode from its worker processes, `None` where it
/// has none. `batches_per_worker` is how many batches a worker process runs,
/// and `seed` the cell's.
#[must_use]
pub fn entry_of(workers: &[Worker], batches_per_worker: usize, seed: u64) -> Option<Entry> {
    let workers: Vec<&Worker> = workers.iter().filter(|w| !w.batches.is_empty()).collect();
    if workers.is_empty() {
        return None;
    }
    let every_batch: Vec<f64> = workers
        .iter()
        .flat_map(|w| w.batches.iter().copied())
        .collect();
    let median_ns = median(&every_batch);
    let medians: Vec<f64> = workers.iter().map(|w| median(&w.batches)).collect();
    let n = medians.len();
    let (ci_lo_ns, ci_hi_ns) = match n {
        1 => (median_ns, median_ns),
        2 .. BOOTSTRAP_FROM => {
            (
                medians.iter().copied().fold(f64::INFINITY, f64::min),
                medians.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            )
        },
        _ => {
            let (lo, mid, hi) = bootstrap_ci_median(&medians, seed);
            (median_ns - (mid - lo), median_ns + (hi - mid))
        },
    };
    Some(Entry::new(
        median_ns,
        ci_lo_ns,
        ci_hi_ns,
        n,
        workers
            .iter()
            .filter(|w| w.batches.len() < batches_per_worker)
            .count(),
        coverage_at(n),
    ))
}

#[cfg(test)]
mod tests;
