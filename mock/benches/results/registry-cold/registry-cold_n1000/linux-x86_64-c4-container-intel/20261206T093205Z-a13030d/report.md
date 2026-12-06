# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 270% faster than the next best (registry_index_warm)

registry_check (10.24 ms) leads registry_index_warm (37.88 ms) by 270%, a clear separation rather than a photo finish. CV 16.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_check shows alternating (throttle bounce) (autocorr -0.61)

registry_check's per-pass series has lag-1 autocorrelation -0.61, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (10.24 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 3.7x the fastest

Fastest registry_check (10.24 ms) to slowest registry_index_warm (37.88 ms): 3.7x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_index_warm is inconsistent: worst-20% is 1.7x its best-20%

registry_index_warm's best 20% of batches run at 29.93 ms but its worst 20% at 51.68 ms (1.7x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 10239196.5 ns median
- 1 variant significantly slower than baseline
- Spread: 3.70x (fastest 10239196.5 ns, slowest 37877015.6 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18eea05253a22459 |
| Counter frequency | 2300230294 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 11074311ns | 10242591ns | 9523461ns | 10647430ns | 13905804ns | base |
| registry_index_warm | 38979002ns | 37879016ns | 29928588ns | 37759714ns | 51687280ns | +251.98% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 11071022ns | 9522030ns | 13900622ns | base | 0.000 |
| registry_index_warm | 38975278ns | 29925018ns | 51682948ns | +252.05% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 93.0% |
| registry_index_warm | 0.000 | 25.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 11074311ns | 11074311ns | base |
| registry_index_warm | 38979002ns | 38979002ns | +251.98% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 10239196ns | base | --- | [9586848, 12332173] | --- | --- | --- | --- |
| registry_index_warm | 37877016ns | +27340943.5ns (+267.0%) | [+20416394, +32350618]ns | [34000814, 41289190] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 9586848ns | +390.2% |
| 1 | 2 | 11085893ns | +228.2% |
| 1 | 3 | 10019170ns | +280.7% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.614 | HIGH- (thermal bounce) |
| registry_index_warm | -0.263 | moderate- |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 1108.9ns | 11071021.7ns | 0.0% |  |
| registry_index_warm | 40211499.5ns | 38975278.4ns | 103.2% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 9522030.1-13900621.9 ns)
  9522030.1 |########################################
  9740959.7 |
  9959889.3 |########
  10178818.9 |########
  10397748.5 |########
  10616678.1 |
  10835607.7 |
  11054537.2 |########
  11273466.8 |
  11492396.4 |
  11711326.0 |
  11930255.6 |
  12149185.2 |########
  12368114.8 |
  12587044.3 |########
  12805973.9 |
  13024903.5 |
  13243833.1 |
  13462762.7 |########
  13681692.3 |########
  (1 below, 1 above range)

registry_index_warm (n=15, range 29925018.5-51682948.5 ns)
  29925018.5 |
  31012915.0 |#############
  32100811.5 |
  33188708.0 |########################################
  34276604.5 |
  35364501.0 |#############
  36452397.5 |
  37540294.0 |##########################
  38628190.5 |
  39716087.0 |#############
  40803983.5 |#############
  41891880.0 |
  42979776.5 |#############
  44067673.0 |
  45155569.5 |
  46243466.0 |#############
  47331362.5 |#############
  48419259.0 |
  49507155.5 |
  50595052.0 |
  (2 below, 1 above range)

```

## Diagnostics

- **registry_index_warm**: CV=20.3% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=95.7% of algo (FFI overhead may distort results)
