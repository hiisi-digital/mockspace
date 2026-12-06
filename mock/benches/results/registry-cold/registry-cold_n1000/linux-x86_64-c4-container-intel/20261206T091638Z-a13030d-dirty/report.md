# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 199% faster than the next best (registry_index_warm)

registry_check (10.08 ms) leads registry_index_warm (30.08 ms) by 199%, a clear separation rather than a photo finish. CV 9.3%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (10.08 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### registry_index_warm is inconsistent: worst-20% is 2.6x its best-20%

registry_index_warm's best 20% of batches run at 27.98 ms but its worst 20% at 72.33 ms (2.6x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 10075769.3 ns median
- 1 variant significantly slower than baseline
- Spread: 2.99x (fastest 10075769.3 ns, slowest 30081724.1 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9f7a78e09e07 |
| Counter frequency | 2300379368 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 10506525ns | 10079063ns | 9878968ns | 10108850ns | 12327107ns | base |
| registry_index_warm | 39057923ns | 30084388ns | 27984885ns | 31656131ns | 72336340ns | +271.75% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 10502736ns | 9876963ns | 12325082ns | base | 0.000 |
| registry_index_warm | 39054539ns | 27982306ns | 72332243ns | +271.85% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 98.0% |
| registry_index_warm | 0.000 | 32.8% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 10506525ns | 10506525ns | base |
| registry_index_warm | 39057923ns | 39057923ns | +271.75% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 10075769ns | base | --- | [9906238, 10358710] | --- | --- | --- | --- |
| registry_index_warm | 30081724ns | +19912375.3ns (+197.6%) | [+18796668, +31207042]ns | [29618131, 33596080] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 9952692ns | +205.3% |
| 1 | 2 | 10075769ns | +194.1% |
| 1 | 3 | 10358710ns | +224.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.033 | ok |
| registry_index_warm | -0.279 | moderate- |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 924.6ns | 10502736.0ns | 0.0% |  |
| registry_index_warm | 46916179.7ns | 39054539.1ns | 120.1% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 9876963.0-12325082.5 ns)
  9876963.0 |########################################
  9999369.0 |########################
  10121775.0 |########
  10244181.0 |########
  10366586.9 |########
  10488992.9 |
  10611398.9 |
  10733804.8 |
  10856210.8 |
  10978616.8 |
  11101022.8 |
  11223428.7 |
  11345834.7 |
  11468240.7 |
  11590646.7 |
  11713052.6 |
  11835458.6 |
  11957864.6 |########
  12080270.6 |
  12202676.5 |########
  (1 below, 1 above range)

registry_index_warm (n=15, range 27982305.5-72332242.7 ns)
  27982305.5 |########################################
  30199802.4 |###########
  32417299.2 |#####
  34634796.1 |
  36852293.0 |
  39069789.8 |
  41287286.7 |###########
  43504783.5 |#####
  45722280.4 |
  47939777.2 |
  50157274.1 |
  52374771.0 |
  54592267.8 |
  56809764.7 |
  59027261.5 |
  61244758.4 |
  63462255.2 |
  65679752.1 |
  67897249.0 |
  70114745.8 |
  (1 below, 1 above range)

```

## Diagnostics

- **registry_index_warm**: CV=63.9% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=100.7% of algo (FFI overhead may distort results)
