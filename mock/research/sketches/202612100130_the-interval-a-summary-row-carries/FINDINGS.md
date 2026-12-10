# Sketch findings: the interval a summary row carries is the median in its lower column, and a batch is the wrong unit where passes have levels

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** the design text on the summary interval, the worker count and the schema; the part of the source half on the interval.

## Hypothesis
The lower bound a summary row carries equals the median because the driver binds the second element of `bootstrap_ci_median`'s `(lower, median, upper)` as `lo`. Separately: a 95% interval over every batch is narrower than what a rerun would show where passes have a level of their own, and a bootstrap interval at few values does not hold 95%. A coverage count over seeded draws settles each; nothing is timed.

## What was tried, in order
1. Part 1 calls the real function from the harness crate (path dependency) over 400 seeded lognormal values. It destructures as the driver does, `let (_, lo, hi)`, and in order, `(lower, median, upper)`. Output:
```
median of the samples          100.0
driver's `lo`                  100.0   equals the median: true
driver's `hi`                  101.7   equals the upper bound: true
lower bound the function gave  97.6   below the median: true
two samples, (lower, median, upper) = (1.0, 5.0, 9.0)
one sample,  (lower, median, upper) = (5.0, 5.0, 5.0)
no sample,   (lower, median, upper) = (0.0, 0.0, 0.0)
```
2. Part 2 measures coverage of the true median (1.0) for lognormal sigma 0.5 draws at n from 2 to 50, for the harness bootstrap and for the order-statistic interval between two order statistics. The exact coverage of the latter is in the last column, the check that the simulation is sound:
```
   n   reps |  boot cov  boot wid | order cov order wid | order exact
   2    600 |     0.538     0.675 |     0.538     0.675 |     0.5000
   3    600 |     0.762     0.942 |     0.762     0.942 |     0.7500
   4    600 |     0.870     1.140 |     0.870     1.140 |     0.8750
   5    600 |     0.943     1.292 |     0.943     1.292 |     0.9375
   6    600 |     0.940     1.031 |     0.973     1.396 |     0.9688
   8    600 |     0.938     0.900 |     0.993     1.593 |     0.9922
  10    600 |     0.937     0.797 |     0.967     1.088 |     0.9785
  20    200 |     0.955     0.544 |     0.980     0.617 |     0.9586
  50    200 |     0.955     0.351 |     0.975     0.394 |     0.9672
```
3. Part 3 uses ten passes of twenty batches, pass level sigma 0.10 and batch noise sigma 0.10, true median 1.0, 150 draws:
```
every batch a unit (200 values), percentile bootstrap : coverage 0.480, mean width 0.0489
every pass median a unit (10 values), percentile bootstrap: coverage 0.947, mean width 0.1584
every pass median a unit (10 values), order statistics : coverage 0.967, mean width 0.2155
```
4. Part 4 resamples whole passes and pools their batches (2000 resamples), and also sets the pass medians' half-widths around the median of every batch:
```
 passes   reps | clust cov clust wid | pass-med cov    pm wid | shifted cov
      3    150 |     0.733    0.1875 |        0.733    0.1875 |       0.673
      5    150 |     0.867    0.1616 |        0.927    0.2384 |       0.913
     10    150 |     0.900    0.1231 |        0.927    0.1497 |       0.920
     30    150 |     0.927    0.0766 |        0.947    0.0904 |       0.960
```

## The result
- Destructured as the driver does, the lower bound is the median to the digit, and the upper bound is as computed. The same call read in order gives a lower bound below the median. So every row written by that destructure has no lower bound.
- At two to five values the percentile bootstrap interval has the coverage and the width of the range of the values, so it is the range and not a 95% interval. From six values it holds about 0.94.
- Where passes have a level of their own, equal to the batch noise, an interval over every batch holds the true median in 0.48 of the draws. The pass median as the unit holds 0.947 at ten passes. The count of draws is small: the same configuration gave 0.947 in part 3 and 0.927 in part 4, so read each figure to within about 0.02.
- Half-widths of the pass medians set around the median of every batch hold 0.92 at ten passes and 0.96 at thirty, close to the pass-median interval, with the headline median kept as the median of every batch. At three passes every form holds 0.67 to 0.73, which is the range's coverage.
- Able to fail: the simulated coverages of the range at n of 2 to 5 sit within 0.04 of the exact values in the last column of part 2, so the draws, the intervals and the counting are right; part 1 prints `false` where the destructure order is the function's own.

## What is NOT established
- Whether the harness's passes have a level of their own on real arms, and how large. The sketch assumed 0.10 against a batch noise of 0.10.
- Coverage for a skew other than the lognormal sigma 0.5 and 0.1 used, for samples with ties or a quantised clock, and for paired differences.
- That the shifted half-widths hold their level at a pass level much larger than the batch noise.
- Draw counts are 150 to 600, so a coverage is known to about 0.02 to 0.04.

