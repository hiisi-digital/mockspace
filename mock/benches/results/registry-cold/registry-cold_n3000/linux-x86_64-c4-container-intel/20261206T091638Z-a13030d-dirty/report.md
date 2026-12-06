# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 138% faster than the next best (registry_index_warm)

registry_check (32.64 ms) leads registry_index_warm (77.73 ms) by 138%, a clear separation rather than a photo finish. CV 19.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (32.64 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### registry_index_warm is inconsistent: worst-20% is 1.6x its best-20%

registry_index_warm's best 20% of batches run at 72.97 ms but its worst 20% at 119.32 ms (1.6x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 32642842.2 ns median
- 1 variant significantly slower than baseline
- Spread: 2.38x (fastest 32642842.2 ns, slowest 77732000.6 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9f863c53ef57 |
| Counter frequency | 2300379368 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 34703806ns | 32647406ns | 29988449ns | 32504993ns | 46015599ns | base |
| registry_index_warm | 85531079ns | 77735006ns | 72970045ns | 78454438ns | 119322038ns | +146.46% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 34698155ns | 29981914ns | 46007304ns | base | 0.000 |
| registry_index_warm | 85527059ns | 72966684ns | 119317865ns | +146.49% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 91.8% |
| registry_index_warm | 0.000 | 38.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 34703806ns | 34703806ns | base |
| registry_index_warm | 85531079ns | 85531079ns | +146.46% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 32642842ns | base | --- | [31234567, 33412423] | --- | --- | --- | --- |
| registry_index_warm | 77732001ns | +44526667.7ns (+136.4%) | [+41682551, +47117252]ns | [76321464, 80048232] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 33247521ns | +129.8% |
| 1 | 2 | 30487785ns | +156.4% |
| 1 | 3 | 39489935ns | +98.6% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.361 | moderate- |
| registry_index_warm | -0.106 | ok |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 1616.1ns | 34698154.8ns | 0.0% |  |
| registry_index_warm | 90198443.8ns | 85527059.1ns | 105.5% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 29981914.2-46007304.4 ns)
  29981914.2 |########################################
  30783183.7 |########################################
  31584453.2 |
  32385722.7 |##########################
  33186992.2 |##########################
  33988261.7 |
  34789531.2 |#############
  35590800.8 |
  36392070.3 |
  37193339.8 |
  37994609.3 |
  38795878.8 |#############
  39597148.3 |
  40398417.8 |
  41199687.4 |
  42000956.9 |
  42802226.4 |
  43603495.9 |
  44404765.4 |
  45206034.9 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 72966684.0-119317865.4 ns)
  72966684.0 |
  75284243.1 |########################################
  77601802.1 |########################
  79919361.2 |########
  82236920.3 |
  84554479.3 |########
  86872038.4 |
  89189597.5 |
  91507156.5 |
  93824715.6 |
  96142274.7 |########
  98459833.8 |
  100777392.8 |
  103094951.9 |
  105412511.0 |
  107730070.0 |
  110047629.1 |
  112365188.2 |
  114682747.2 |
  117000306.3 |
  (2 below, 2 above range)

```

## Diagnostics

- **registry_index_warm**: CV=21.8% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=101.7% of algo (FFI overhead may distort results)
