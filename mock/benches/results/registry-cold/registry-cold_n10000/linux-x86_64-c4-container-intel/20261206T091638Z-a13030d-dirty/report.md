# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 106% faster than the next best (registry_index_warm)

registry_check (121.53 ms) leads registry_index_warm (250.40 ms) by 106%, a clear separation rather than a photo finish. CV 75.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_check is fastest but the noisiest (CV 75.8%)

registry_check wins on median (121.53 ms) yet has the highest variance (CV 75.8%), while registry_index_warm is the steadiest (CV 6.9%, 250.40 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (121.53 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### registry_check is inconsistent: worst-20% is 2.7x its best-20%

registry_check's best 20% of batches run at 117.82 ms but its worst 20% at 318.07 ms (2.7x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 121529743.0 ns median
- 1 variant significantly slower than baseline
- Spread: 2.06x (fastest 121529743.0 ns, slowest 250403343.1 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9f936c2a8371 |
| Counter frequency | 2300379368 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 163528909ns | 121533645ns | 117823620ns | 127248473ns | 318075507ns | base |
| registry_index_warm | 249957107ns | 250406499ns | 230072878ns | 247938540ns | 275897037ns | +52.85% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 163522473ns | 117820099ns | 318066262ns | base | 0.000 |
| registry_index_warm | 249953248ns | 230069761ns | 275892276ns | +52.86% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 96.9% |
| registry_index_warm | 0.000 | 47.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 163528909ns | 163528909ns | base |
| registry_index_warm | 249957107ns | 249957107ns | +52.85% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 121529743ns | base | --- | [120624087, 142106752] | --- | --- | --- | --- |
| registry_index_warm | 250403343ns | +128873600.1ns (+106.0%) | [+88191030, +136361216]ns | [241835164, 252199242] | YES | 0.0074 | 0.0074 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 170799982ns | +35.5% |
| 1 | 2 | 120624087ns | +109.1% |
| 1 | 3 | 120807148ns | +107.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.168 | ok |
| registry_index_warm | -0.214 | moderate- |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 1741.6ns | 163522473.2ns | 0.0% |  |
| registry_index_warm | 250142562.6ns | 249953248.1ns | 100.1% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 117820098.6-318066261.9 ns)
  117820098.6 |########################################
  127832406.7 |
  137844714.9 |#####
  147857023.1 |#####
  157869331.2 |
  167881639.4 |#####
  177893947.6 |
  187906255.7 |
  197918563.9 |
  207930872.1 |
  217943180.2 |
  227955488.4 |
  237967796.6 |
  247980104.7 |
  257992412.9 |
  268004721.1 |
  278017029.2 |
  288029337.4 |
  298041645.6 |
  308053953.7 |
  (2 below, 2 above range)

registry_index_warm (n=15, range 230069760.8-275892276.2 ns)
  230069760.8 |##########################
  232360886.5 |#############
  234652012.3 |
  236943138.1 |
  239234263.9 |
  241525389.6 |#############
  243816515.4 |#############
  246107641.2 |
  248398767.0 |##########################
  250689892.7 |########################################
  252981018.5 |
  255272144.3 |##########################
  257563270.0 |
  259854395.8 |
  262145521.6 |
  264436647.4 |
  266727773.1 |
  269018898.9 |
  271310024.7 |#############
  273601150.5 |
  (1 below, 1 above range)

```

## Diagnostics

- **registry_check**: CV=56.3% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=98.6% of algo (FFI overhead may distort results)
