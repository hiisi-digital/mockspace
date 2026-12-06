# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 73% faster than the next best (registry_index_warm)

registry_check (45.40 ms) leads registry_index_warm (78.33 ms) by 73%, a clear separation rather than a photo finish. CV 19.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_index_warm shows alternating (throttle bounce) (autocorr -0.66)

registry_index_warm's per-pass series has lag-1 autocorrelation -0.66, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (45.40 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### registry_check is inconsistent: worst-20% is 1.7x its best-20%

registry_check's best 20% of batches run at 32.02 ms but its worst 20% at 55.27 ms (1.7x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 45399422.1 ns median
- 1 variant significantly slower than baseline
- Spread: 1.73x (fastest 45399422.1 ns, slowest 78329544.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18eea05e46b81bdd |
| Counter frequency | 2300230294 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 43601176ns | 45404147ns | 32021552ns | 43568511ns | 55278795ns | base |
| registry_index_warm | 86886766ns | 78333631ns | 73066393ns | 82198772ns | 114771124ns | +99.28% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 43595678ns | 32018236ns | 55271221ns | base | 0.000 |
| registry_index_warm | 86883038ns | 73062904ns | 114766633ns | +99.29% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 70.5% |
| registry_index_warm | 0.000 | 40.9% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 43601176ns | 43601176ns | base |
| registry_index_warm | 86886766ns | 86886766ns | +99.28% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 45399422ns | base | --- | [35606449, 48295970] | --- | --- | --- | --- |
| registry_index_warm | 78329544ns | +33355225.8ns (+73.5%) | [+30033575, +59907877]ns | [77425714, 92946460] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 48295970ns | +62.2% |
| 1 | 2 | 35606449ns | +175.3% |
| 1 | 3 | 45399422ns | +69.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.635 | HIGH- (thermal bounce) |
| registry_index_warm | -0.664 | HIGH- (thermal bounce) |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 1756.8ns | 43595677.6ns | 0.0% |  |
| registry_index_warm | 120728653.7ns | 86883037.7ns | 139.0% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 32018236.1-55271221.2 ns)
  32018236.1 |########################################
  33180885.3 |
  34343534.6 |####################
  35506183.8 |####################
  36668833.1 |
  37831482.4 |
  38994131.6 |####################
  40156780.9 |
  41319430.1 |
  42482079.4 |
  43644728.6 |####################
  44807377.9 |####################
  45970027.2 |
  47132676.4 |########################################
  48295325.7 |########################################
  49457974.9 |####################
  50620624.2 |
  51783273.5 |
  52945922.7 |
  54108572.0 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 73062904.1-114766633.2 ns)
  73062904.1 |##########
  75148090.5 |####################
  77233277.0 |########################################
  79318463.4 |##########
  81403649.9 |##########
  83488836.3 |
  85574022.8 |
  87659209.3 |
  89744395.7 |
  91829582.2 |##########
  93914768.6 |
  95999955.1 |##########
  98085141.5 |
  100170328.0 |
  102255514.4 |##########
  104340700.9 |
  106425887.3 |
  108511073.8 |
  110596260.3 |
  112681446.7 |
  (1 below, 2 above range)

```

## Diagnostics

- **registry_index_warm**: bridge=110.7% of algo (FFI overhead may distort results)
