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
mod tests {
    use super::*;

    /// A seeded stream, so a draw is the same on every run.
    struct Draws(u64);

    impl Draws {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        /// A value in `0 .. 1000`, to a tenth.
        fn value(&mut self) -> f64 {
            (self.next() % 10_000) as f64 / 10.0
        }

        fn below(&mut self, n: u64) -> usize {
            (self.next() % n) as usize
        }
    }

    fn worker(run: usize, pass: usize, cooldown_ms: u64, batches: &[f64]) -> Worker {
        Worker {
            run,
            pass,
            cooldown_ms,
            batches: batches.to_vec(),
        }
    }

    /// `n` worker processes of passes 1 to n, each of `per` batches at the level
    /// the closure gives it plus the batch's own offset.
    fn workers(n: usize, per: usize, level: impl Fn(usize) -> f64) -> Vec<Worker> {
        (0 .. n)
            .map(|i| {
                let batches: Vec<f64> = (0 .. per).map(|b| level(i) + b as f64).collect();
                worker(1, i + 1, 0, &batches)
            })
            .collect()
    }

    fn all_batches(ws: &[Worker]) -> Vec<f64> {
        ws.iter().flat_map(|w| w.batches.iter().copied()).collect()
    }

    fn worker_medians(ws: &[Worker]) -> Vec<f64> {
        ws.iter().map(|w| median(&w.batches)).collect()
    }

    fn sample(run: usize, pass: usize, cooldown_ms: u64, mode: &str, arm: &str, ns: f64) -> Sample {
        Sample {
            run,
            pass,
            cooldown_ms,
            mode: mode.into(),
            variant: arm.into(),
            algo_ns: ns,
            ..Sample::default()
        }
    }

    /// Mutation that fails it: the bounds taken from the batches, or shifted
    /// about the median by a width, in place of the least and greatest worker
    /// median.
    #[test]
    fn from_two_to_five_workers_the_bounds_are_the_least_and_greatest_worker_median() {
        for n in 2 ..= 5 {
            // Worker medians that are not in order, so the least and the greatest
            // are found and not read off the ends.
            let level = |i: usize| [100.0, 140.0, 90.0, 120.0, 105.0][i];
            let ws = workers(n, 4, level);
            let medians = worker_medians(&ws);
            let least = medians.iter().copied().fold(f64::INFINITY, f64::min);
            let greatest = medians.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let e = entry_of(&ws, 4, 7).expect("an entry");
            assert_eq!(
                e.ci_lo_ns, least,
                "{n} worker processes: the least worker median"
            );
            assert_eq!(
                e.ci_hi_ns, greatest,
                "{n} worker processes: the greatest worker median"
            );
            assert_eq!(e.workers, n);
            // The bounds are not any batch's value shifted: the batches span a wider
            // range than the worker medians do.
            let lowest_batch = all_batches(&ws).into_iter().fold(f64::INFINITY, f64::min);
            assert!(e.ci_lo_ns > lowest_batch, "{n}: not the least batch");
        }
        // One worker process holds more batches than the others, so the median of
        // every batch is not the median of the worker medians, and the bounds
        // are not the median shifted by the worker medians' distances from theirs.
        for n in 2 ..= 5 {
            let level = |i: usize| [100.0, 140.0, 90.0, 120.0, 105.0][i];
            let mut ws = workers(n, 4, level);
            ws[0].batches.extend([300.0, 310.0, 320.0, 330.0]);
            let medians = worker_medians(&ws);
            let least = medians.iter().copied().fold(f64::INFINITY, f64::min);
            let greatest = medians.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let centre = median(&all_batches(&ws));
            let of_medians = median(&medians);
            assert_ne!(
                centre, of_medians,
                "{n}: the case tells the two centres apart"
            );
            let shifted_lo = centre - (of_medians - least);
            let shifted_hi = centre + (greatest - of_medians);
            assert_ne!(shifted_lo, least, "{n}: the case tells the lower bounds apart");
            assert_ne!(shifted_hi, greatest, "{n}: the case tells the upper bounds apart");
            let e = entry_of(&ws, 4, 7).expect("an entry");
            assert_eq!(e.median_ns, centre, "{n}: the median of every batch");
            assert_eq!(e.ci_lo_ns, least, "{n}: the least worker median");
            assert_eq!(e.ci_hi_ns, greatest, "{n}: the greatest worker median");
        }
    }

    /// From six worker processes the bounds are the median of every batch less
    /// and plus the distances of the bootstrap of the worker medians, taken from
    /// `bootstrap_ci_median` over them, and the batch is not the unit.
    ///
    /// Mutation that fails it: the bootstrap over the batches in place of the
    /// worker medians, the median of the worker medians as the centre, or a
    /// worker median read out of its worker's batches.
    #[test]
    fn from_six_workers_the_bounds_are_the_median_and_the_bootstrap_distances() {
        for n in [6, 7, 10, 13] {
            // Fixed shifts, with batches of both parities inside each, and a worker
            // that holds more batches than the others so the median of every batch
            // is not the median of the worker medians.
            let mut ws = workers(n, 5, |i| 100.0 + ((i * 37) % 11) as f64 * 3.0);
            ws[0].batches.extend([400.0, 410.0, 420.0, 430.0]);
            let medians = worker_medians(&ws);
            let (blo, bmed, bhi) = bootstrap_ci_median(&medians, 0xFEED);
            let centre = median(&all_batches(&ws));
            assert_ne!(
                centre,
                median(&medians),
                "{n}: the case tells the two centres apart"
            );
            let e = entry_of(&ws, 5, 0xFEED).expect("an entry");
            assert_eq!(e.median_ns, centre, "{n}: the median of every batch");
            assert_eq!(
                e.ci_lo_ns,
                centre - (bmed - blo),
                "{n}: less the distance down"
            );
            assert_eq!(
                e.ci_hi_ns,
                centre + (bhi - bmed),
                "{n}: plus the distance up"
            );
            let over_batches = bootstrap_ci_median(&all_batches(&ws), 0xFEED);
            assert_ne!(e.ci_lo_ns, over_batches.0, "{n}: the batch is not the unit");
            // The worker processes arrive in another order and give the same entry.
            let mut shuffled = ws.clone();
            shuffled.reverse();
            assert_eq!(
                entry_of(&shuffled, 5, 0xFEED),
                Some(e),
                "{n}: the order they arrive in"
            );
        }
    }

    /// No entry holds a bound on the wrong side of its median: a lower bound
    /// above it and an upper bound below it come out as the median, and bounds on
    /// their own sides stay as given.
    ///
    /// Mutation that fails it: the bounds stored as given.
    #[test]
    fn an_entry_holds_no_bound_on_the_wrong_side_of_its_median() {
        let wrong = Entry::new(10.0, 12.0, 8.0, 3, 0, None);
        assert_eq!(
            (wrong.ci_lo_ns(), wrong.median_ns(), wrong.ci_hi_ns()),
            (10.0, 10.0, 10.0)
        );
        let right = Entry::new(10.0, 8.0, 12.0, 3, 0, None);
        assert_eq!(
            (right.ci_lo_ns(), right.median_ns(), right.ci_hi_ns()),
            (8.0, 10.0, 12.0)
        );
        let at = Entry::new(10.0, 10.0, 10.0, 1, 0, None);
        assert_eq!((at.ci_lo_ns(), at.ci_hi_ns()), (10.0, 10.0));
    }

    /// The coverage is the range's from two to five worker processes, the
    /// bootstrap's from six, and `null` at one.
    ///
    /// Mutation that fails it: the nominal 0.95 below six, the closed form from
    /// six, or a number at one worker process.
    #[test]
    fn the_coverage_is_the_range_s_from_two_to_five_the_bootstrap_s_from_six_and_null_at_one() {
        let want = [None, Some(0.5), Some(0.75), Some(0.875), Some(0.9375)];
        for (i, w) in want.iter().enumerate() {
            let n = i + 1;
            let e = entry_of(&workers(n, 3, |i| 50.0 + i as f64), 3, 5).expect("an entry");
            assert_eq!(e.coverage, *w, "{n} worker processes");
        }
        for n in [6, 7, 30] {
            let e = entry_of(&workers(n, 3, |i| 50.0 + i as f64), 3, 5).expect("an entry");
            assert_eq!(e.coverage, Some(0.95), "{n} worker processes");
        }
        assert_eq!(coverage_at(0), None);
    }

    /// One worker process gives its median as both bounds and no coverage.
    ///
    /// Mutation that fails it: a bound taken from the batches of the one worker
    /// process, or a coverage written for it.
    #[test]
    fn one_worker_gives_its_median_as_both_bounds_and_no_coverage() {
        let ws = [worker(1, 1, 0, &[10.0, 12.0, 30.0, 11.0])];
        let e = entry_of(&ws, 4, 9).expect("an entry");
        let m = median(&ws[0].batches);
        assert_eq!((e.ci_lo_ns, e.median_ns, e.ci_hi_ns), (m, m, m));
        assert_eq!((e.workers, e.workers_short, e.coverage), (1, 0, None));
    }

    /// A worker process that stopped before its last batch is counted with the
    /// batches it finished, and named in `workers_short`.
    ///
    /// Mutation that fails it: the short worker process left out of `workers`, or
    /// out of `workers_short`, or its batches left out of the median.
    #[test]
    fn a_worker_cut_short_is_counted_with_its_batches_and_named() {
        let ws = [
            worker(1, 1, 0, &[10.0, 10.0, 10.0, 10.0]),
            worker(1, 2, 0, &[10.0, 90.0]),
            worker(1, 3, 0, &[10.0, 10.0, 10.0, 10.0]),
        ];
        let e = entry_of(&ws, 4, 2).expect("an entry");
        assert_eq!((e.workers, e.workers_short), (3, 1));
        assert_eq!(
            e.ci_hi_ns, 50.0,
            "the short worker's median counts as the others do"
        );
        let whole = [ws[0].clone(), worker(1, 2, 0, &[10.0; 4]), ws[2].clone()];
        assert_eq!(entry_of(&whole, 4, 2).expect("an entry").workers_short, 0);
    }

    /// A worker process with no sample leaves nothing to count: it is not among
    /// the workers read from the samples, and an arm none of whose worker
    /// processes left one has no entry.
    ///
    /// Mutation that fails it: a worker process with no sample counted as an
    /// empty one, or an entry written for an arm with no warm batch.
    #[test]
    fn a_worker_with_no_sample_is_not_counted() {
        // Pass 2 of the arm left no sample, and the other arm has only cold ones.
        let samples = [
            sample(1, 1, 0, "warm", "a", 10.0),
            sample(1, 1, 0, "warm", "a", 11.0),
            sample(1, 3, 0, "warm", "a", 12.0),
            sample(1, 1, 0, "cold", "b", 99.0),
        ];
        let ws = workers_of(&samples, "a", "warm");
        assert_eq!(ws.len(), 2, "{ws:?}");
        assert_eq!(entry_of(&ws, 2, 1).expect("an entry").workers, 2);
        assert!(workers_of(&samples, "b", "warm").is_empty());
        let analysis = Analysis::of(&samples, "warm", 2, 1);
        assert!(
            analysis.entry("b", "warm").is_none(),
            "no warm batch, no entry"
        );
        assert_eq!(analysis.entry("a", "warm").map(|e| e.workers), Some(2));
        assert!(entry_of(&[], 2, 1).is_none());
    }

    /// Worker processes are told apart by harness run, pass and cooldown, and
    /// by nothing else: the same pass at another cooldown, or in another run, is
    /// another worker process.
    ///
    /// Mutation that fails it: a key of the pass alone, or one of the run and the
    /// pass without the cooldown.
    #[test]
    fn worker_processes_are_told_apart_by_run_pass_and_cooldown() {
        let samples = [
            sample(1, 1, 0, "warm", "a", 1.0),
            sample(1, 1, 100, "warm", "a", 2.0),
            sample(2, 1, 0, "warm", "a", 3.0),
            sample(1, 2, 0, "warm", "a", 4.0),
            sample(1, 1, 0, "warm", "a", 5.0),
        ];
        let ws = workers_of(&samples, "a", "warm");
        let keys: Vec<(usize, usize, u64)> =
            ws.iter().map(|w| (w.run, w.pass, w.cooldown_ms)).collect();
        assert_eq!(keys, [(1, 1, 0), (1, 1, 100), (1, 2, 0), (2, 1, 0)]);
        assert_eq!(ws[0].batches, [1.0, 5.0]);
    }

    /// The median lies within its interval, over seeded draws at every count of
    /// worker processes from one to twelve.
    ///
    /// Mutation that fails it: a bound that crosses the median, as the median of
    /// the worker medians used as the centre would at an uneven count of batches.
    #[test]
    fn the_median_lies_within_its_interval() {
        let mut d = Draws(0xBEEF);
        for n in 1 ..= 12 {
            for _ in 0 .. 60 {
                let ws: Vec<Worker> = (0 .. n)
                    .map(|i| {
                        let per = 1 + d.below(7);
                        let level = d.value();
                        let batches: Vec<f64> =
                            (0 .. per).map(|_| level + d.value() / 4.0).collect();
                        worker(1 + i / 4, 1 + i % 4, 0, &batches)
                    })
                    .collect();
                let e = entry_of(&ws, 7, d.next()).expect("an entry");
                assert!(
                    e.ci_lo_ns <= e.median_ns && e.median_ns <= e.ci_hi_ns,
                    "{n} worker processes: {} <= {} <= {}",
                    e.ci_lo_ns,
                    e.median_ns,
                    e.ci_hi_ns
                );
            }
        }
    }

    /// The entry's median is `analysis::median` over every warm batch of the arm,
    /// the number the highlights print for it as well.
    ///
    /// Mutation that fails it: the median of the worker medians, or the mean of
    /// the batches, as the entry's median.
    #[test]
    fn the_median_is_the_one_median_of_every_warm_batch() {
        let ws = [
            worker(1, 1, 0, &[1.0, 2.0, 100.0]),
            worker(1, 2, 0, &[3.0, 4.0]),
            worker(1, 3, 0, &[5.0, 6.0, 7.0, 8.0]),
        ];
        let e = entry_of(&ws, 4, 3).expect("an entry");
        assert_eq!(e.median_ns, median(&all_batches(&ws)));
        assert_ne!(e.median_ns, median(&worker_medians(&ws)));
        // The highlights take an arm's median from the statistics over the same
        // warm batches; the entry agrees with them.
        let samples: Vec<Sample> = ws
            .iter()
            .flat_map(|w| {
                w.batches
                    .iter()
                    .map(|b| sample(w.run, w.pass, w.cooldown_ms, "warm", "a", *b))
            })
            .collect();
        let ds = crate::analysis::DataSet::from_samples(&samples, "warm");
        let highlighted = ds
            .variants
            .iter()
            .find(|v| v.name == "a")
            .expect("the arm")
            .algo_all
            .median;
        assert_eq!(
            e.median_ns, highlighted,
            "the median the highlights print for the arm"
        );
        assert_eq!(
            Analysis::of(&samples, "warm", 4, 3)
                .entry("a", "warm")
                .map(|x| x.median_ns),
            Some(highlighted)
        );
    }

    /// The median of every batch lies between the least and the greatest worker
    /// median, over seeded draws with odd and even counts of batches, and in the
    /// case where exactly half of all the batches lie at or below the greatest
    /// worker median.
    ///
    /// Mutation that fails it: the median taken as that of the worker medians'
    /// least or greatest, or a bound taken from the batches.
    #[test]
    fn the_median_of_every_batch_lies_between_the_least_and_greatest_worker_median() {
        // Two worker processes of two batches, each with half of its batches at or
        // below its median: exactly half of all four batches lie at or below the
        // greatest worker median, 5, and the median of every batch is that 5.
        let ws = [worker(1, 1, 0, &[0.0, 10.0]), worker(1, 2, 0, &[1.0, 9.0])];
        let at_or_below = all_batches(&ws).iter().filter(|b| **b <= 5.0).count();
        assert_eq!(
            at_or_below * 2,
            all_batches(&ws).len(),
            "the case is the one the design names"
        );
        let e = entry_of(&ws, 2, 1).expect("an entry");
        assert_eq!((e.ci_lo_ns, e.median_ns, e.ci_hi_ns), (5.0, 5.0, 5.0));

        let mut d = Draws(0xC0FFEE);
        for _ in 0 .. 400 {
            let n = 2 + d.below(4);
            let ws: Vec<Worker> = (0 .. n)
                .map(|i| {
                    // Odd and even counts of batches, a different count per worker.
                    let per = 1 + d.below(6);
                    let batches: Vec<f64> = (0 .. per).map(|_| d.value()).collect();
                    worker(1, i + 1, 0, &batches)
                })
                .collect();
            let e = entry_of(&ws, 6, 3).expect("an entry");
            assert!(
                e.ci_lo_ns <= e.median_ns && e.median_ns <= e.ci_hi_ns,
                "{n} worker processes: {} <= {} <= {} over {ws:?}",
                e.ci_lo_ns,
                e.median_ns,
                e.ci_hi_ns
            );
        }
    }
}
