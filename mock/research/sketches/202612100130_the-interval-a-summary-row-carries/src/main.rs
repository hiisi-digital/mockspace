//! What interval a summary row carries, and what it should.
//!
//! Part 1 calls the harness's own `bootstrap_ci_median`, destructures its
//! answer the way the driver does at the line that writes a summary row, and
//! shows which number lands in the lower-bound column.
//!
//! Part 2 measures, over seeded samples, how often a 95% interval on the median
//! holds the true median at small sample counts, for the harness's percentile
//! bootstrap and for the distribution-free interval between two order
//! statistics.
//!
//! Part 3 does the same for samples that arrive in passes, where each pass has
//! its own level, once with every sample as a unit and once with every pass
//! median as a unit.
//!
//! Nothing here is timed. Every number is a count over seeded draws.

use mockspace_bench_harness::analysis::{bootstrap_ci_median, median};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.unit(), self.unit());
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    /// Lognormal with median 1: the shape a batch time takes, skewed to the right.
    fn lognormal(&mut self, sigma: f64) -> f64 {
        (sigma * self.normal()).exp()
    }
}

/// The distribution-free interval for the median between two order statistics:
/// the widest symmetric pair `[x_(k), x_(n+1-k)]` whose coverage is at least
/// 95%, and the exact coverage it has. Where no pair reaches 95% (fewer than six
/// values) it is the whole range, with the coverage that range has.
fn order_stat_interval(vals: &[f64]) -> (f64, f64, f64) {
    let n = vals.len();
    let mut s = vals.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    // P(Bin(n, 1/2) <= k-1), the chance of falling short of x_(k).
    let tail = |k: usize| -> f64 {
        let mut c = 1.0f64;
        let mut acc = 0.0;
        for i in 0 .. k {
            if i > 0 {
                c = c * (n - i + 1) as f64 / i as f64;
            }
            acc += c;
        }
        acc / 2f64.powi(n as i32)
    };
    let mut best = 1usize;
    for k in 1 ..= n / 2 {
        if 1.0 - 2.0 * tail(k) >= 0.95 {
            best = k;
        } else {
            break;
        }
    }
    let coverage = 1.0 - 2.0 * tail(best);
    (s[best - 1], s[n - best], coverage)
}

fn part1() {
    println!("== part 1: the lower bound the driver writes ==");
    let mut rng = Rng(7);
    let vals: Vec<f64> = (0 .. 400).map(|_| 100.0 * rng.lognormal(0.2)).collect();
    // The destructure of the driver, `let (_, lo, hi) = bootstrap_ci_median(vals, seed)`.
    let (_, lo, hi) = bootstrap_ci_median(&vals, 42);
    // The destructure the function's own doc gives, `(lower, median, upper)`.
    let (lower, med, upper) = bootstrap_ci_median(&vals, 42);
    println!("median of the samples          {:.1}", median(&vals));
    println!(
        "driver's `lo`                  {lo:.1}   equals the median: {}",
        lo == med
    );
    println!(
        "driver's `hi`                  {hi:.1}   equals the upper bound: {}",
        hi == upper
    );
    println!(
        "lower bound the function gave  {lower:.1}   below the median: {}",
        lower < med
    );
    let two = [9.0, 1.0];
    println!(
        "two samples, (lower, median, upper) = {:?}",
        bootstrap_ci_median(&two, 42)
    );
    let one = [5.0];
    println!(
        "one sample,  (lower, median, upper) = {:?}",
        bootstrap_ci_median(&one, 42)
    );
    println!(
        "no sample,   (lower, median, upper) = {:?}",
        bootstrap_ci_median(&[], 42)
    );
}

fn part2() {
    println!("\n== part 2: coverage of the true median at small counts, lognormal sigma 0.5 ==");
    println!(
        "{:>4} {:>6} | {:>9} {:>9} | {:>9} {:>9} | {:>10}",
        "n", "reps", "boot cov", "boot wid", "order cov", "order wid", "order exact"
    );
    for &n in &[2usize, 3, 4, 5, 6, 8, 10, 20, 50] {
        let reps = if n <= 10 { 600 } else { 200 };
        let mut rng = Rng(1000 + n as u64);
        let (mut hit_b, mut hit_o) = (0usize, 0usize);
        let (mut wid_b, mut wid_o, mut exact) = (0.0, 0.0, 0.0);
        for r in 0 .. reps {
            let vals: Vec<f64> = (0 .. n).map(|_| rng.lognormal(0.5)).collect();
            let (lo, _, hi) = bootstrap_ci_median(&vals, r as u64 + 1);
            hit_b += usize::from(lo <= 1.0 && 1.0 <= hi);
            wid_b += hi - lo;
            let (olo, ohi, cov) = order_stat_interval(&vals);
            hit_o += usize::from(olo <= 1.0 && 1.0 <= ohi);
            wid_o += ohi - olo;
            exact = cov;
        }
        let f = reps as f64;
        println!(
            "{n:>4} {reps:>6} | {:>9.3} {:>9.3} | {:>9.3} {:>9.3} | {exact:>10.4}",
            hit_b as f64 / f,
            wid_b / f,
            hit_o as f64 / f,
            wid_o / f
        );
    }
}

fn part3() {
    println!("\n== part 3: passes with a level of their own, 10 passes of 20 batches ==");
    println!("pass level sigma 0.10, batch noise sigma 0.10, true median 1.0");
    let (passes, batches, reps) = (10usize, 20usize, 150usize);
    let mut rng = Rng(555);
    let (mut hit_all, mut hit_pass, mut hit_ord) = (0usize, 0usize, 0usize);
    let (mut w_all, mut w_pass, mut w_ord) = (0.0, 0.0, 0.0);
    for r in 0 .. reps {
        let mut all = Vec::new();
        let mut pass_meds = Vec::new();
        for _ in 0 .. passes {
            let level = rng.lognormal(0.10);
            let v: Vec<f64> = (0 .. batches)
                .map(|_| level * rng.lognormal(0.10))
                .collect();
            pass_meds.push(median(&v));
            all.extend(v);
        }
        let (lo, _, hi) = bootstrap_ci_median(&all, r as u64 + 1);
        hit_all += usize::from(lo <= 1.0 && 1.0 <= hi);
        w_all += hi - lo;
        let (lo, _, hi) = bootstrap_ci_median(&pass_meds, r as u64 + 1);
        hit_pass += usize::from(lo <= 1.0 && 1.0 <= hi);
        w_pass += hi - lo;
        let (lo, hi, _) = order_stat_interval(&pass_meds);
        hit_ord += usize::from(lo <= 1.0 && 1.0 <= hi);
        w_ord += hi - lo;
    }
    let f = reps as f64;
    println!(
        "every batch a unit (200 values), percentile bootstrap : coverage {:.3}, mean width {:.4}",
        hit_all as f64 / f,
        w_all / f
    );
    println!(
        "every pass median a unit (10 values), percentile bootstrap: coverage {:.3}, mean width {:.4}",
        hit_pass as f64 / f,
        w_pass / f
    );
    println!(
        "every pass median a unit (10 values), order statistics : coverage {:.3}, mean width {:.4}",
        hit_ord as f64 / f,
        w_ord / f
    );
}

/// A percentile interval on the median of every value, resampling whole
/// clusters with replacement and pooling their values, so the centre stays the
/// median of every value and the spread follows the clusters.
fn cluster_bootstrap_median(
    clusters: &[Vec<f64>],
    seed: u64,
    iterations: usize,
) -> (f64, f64, f64) {
    let pooled: Vec<f64> = clusters.iter().flatten().copied().collect();
    let centre = median(&pooled);
    let mut rng = Rng(seed);
    let mut meds = Vec::with_capacity(iterations);
    let mut buf: Vec<f64> = Vec::with_capacity(pooled.len());
    for _ in 0 .. iterations {
        buf.clear();
        for _ in 0 .. clusters.len() {
            let i = (rng.next_u64() % clusters.len() as u64) as usize;
            buf.extend_from_slice(&clusters[i]);
        }
        meds.push(median(&buf));
    }
    meds.sort_by(|a, b| a.total_cmp(b));
    let lo = meds[(iterations as f64 * 0.025) as usize];
    let hi = meds[((iterations as f64 * 0.975) as usize).min(iterations - 1)];
    (lo, centre, hi)
}

fn part4() {
    println!("\n== part 4: resampling whole passes, 20 batches a pass, 2000 resamples ==");
    println!("pass level sigma 0.10, batch noise sigma 0.10, true median 1.0");
    println!(
        "{:>7} {:>6} | {:>9} {:>9} | {:>12} {:>9} | {:>11}",
        "passes", "reps", "clust cov", "clust wid", "pass-med cov", "pm wid", "shifted cov"
    );
    for &passes in &[3usize, 5, 10, 30] {
        let reps = 150usize;
        let mut rng = Rng(9000 + passes as u64);
        let (mut hit_c, mut hit_m, mut hit_s) = (0usize, 0usize, 0usize);
        let (mut w_c, mut w_m) = (0.0, 0.0);
        for r in 0 .. reps {
            let mut clusters = Vec::new();
            let mut pass_meds = Vec::new();
            for _ in 0 .. passes {
                let level = rng.lognormal(0.10);
                let v: Vec<f64> = (0 .. 20).map(|_| level * rng.lognormal(0.10)).collect();
                pass_meds.push(median(&v));
                clusters.push(v);
            }
            let (lo, _, hi) = cluster_bootstrap_median(&clusters, r as u64 + 1, 2000);
            hit_c += usize::from(lo <= 1.0 && 1.0 <= hi);
            w_c += hi - lo;
            let (lo, mid, hi) = bootstrap_ci_median(&pass_meds, r as u64 + 1);
            hit_m += usize::from(lo <= 1.0 && 1.0 <= hi);
            w_m += hi - lo;
            // The same half-widths, set around the median of every batch.
            let pooled: Vec<f64> = clusters.iter().flatten().copied().collect();
            let m = median(&pooled);
            let (slo, shi) = (m - (mid - lo), m + (hi - mid));
            hit_s += usize::from(slo <= 1.0 && 1.0 <= shi);
        }
        let f = reps as f64;
        println!(
            "{passes:>7} {reps:>6} | {:>9.3} {:>9.4} | {:>12.3} {:>9.4} | {:>11.3}",
            hit_c as f64 / f,
            w_c / f,
            hit_m as f64 / f,
            w_m / f,
            hit_s as f64 / f
        );
    }
}

fn main() {
    part1();
    part2();
    part3();
    part4();
}
