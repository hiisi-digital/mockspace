//! The tests of the interval: the worker processes of an arm, its median, its
//! bounds and its coverage, over fixed batches and over seeded draws.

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
