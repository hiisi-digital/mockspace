# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 613% faster than the next best (registry_index_warm)

registry_check (1.52 ms) leads registry_index_warm (10.81 ms) by 613%, a clear separation rather than a photo finish. CV 23.5%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_check is fastest but the noisiest (CV 23.5%)

registry_check wins on median (1.52 ms) yet has the highest variance (CV 23.5%), while registry_index_warm is the steadiest (CV 11.6%, 10.81 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (1.52 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 7.1x the fastest

Fastest registry_check (1.52 ms) to slowest registry_index_warm (10.81 ms): 7.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_check is inconsistent: worst-20% is 1.7x its best-20%

registry_check's best 20% of batches run at 1.32 ms but its worst 20% at 2.24 ms (1.7x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 1516200.2 ns median
- 1 variant significantly slower than baseline
- Spread: 7.13x (fastest 1516200.2 ns, slowest 10812483.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9f6ea6c3b681 |
| Counter frequency | 2300379368 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 1671911ns | 1517675ns | 1322115ns | 1597062ns | 2246254ns | base |
| registry_index_warm | 10531035ns | 10816389ns | 8783312ns | 10587457ns | 12109491ns | +529.88% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 1670043ns | 1320343ns | 2242715ns | base | 0.000 |
| registry_index_warm | 10524474ns | 8781257ns | 12087377ns | +530.19% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 87.1% |
| registry_index_warm | 0.000 | 12.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 1671911ns | 1671911ns | base |
| registry_index_warm | 10531035ns | 10531035ns | +529.88% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1516200ns | base | --- | [1361738, 1907291] | --- | --- | --- | --- |
| registry_index_warm | 10812483ns | +8992505.4ns (+593.1%) | [+7681192, +10461113]ns | [9596287, 11422676] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 1907291ns | +466.9% |
| 1 | 2 | 1335597ns | +788.2% |
| 1 | 3 | 1516200ns | +506.2% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.368 | moderate- |
| registry_index_warm | -0.425 | moderate- |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 447.3ns | 1670043.4ns | 0.0% |  |
| registry_index_warm | 10415690.5ns | 10524474.1ns | 99.0% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 1320343.4-2242715.2 ns)
  1320343.4 |########################################
  1366462.0 |#############
  1412580.6 |
  1458699.2 |#############
  1504817.8 |#############
  1550936.4 |
  1597054.9 |#############
  1643173.5 |
  1689292.1 |
  1735410.7 |
  1781529.3 |#############
  1827647.9 |
  1873766.5 |#############
  1919885.1 |#############
  1966003.7 |
  2012122.2 |
  2058240.8 |#############
  2104359.4 |
  2150478.0 |
  2196596.6 |#############
  (2 below, 1 above range)

registry_index_warm (n=15, range 8781256.7-12087376.9 ns)
  8781256.7 |
  8946562.7 |#############
  9111868.8 |##########################
  9277174.8 |
  9442480.8 |#############
  9607786.8 |#############
  9773092.8 |
  9938398.8 |
  10103704.8 |
  10269010.8 |
  10434316.8 |
  10599622.8 |
  10764928.9 |########################################
  10930234.9 |#############
  11095540.9 |
  11260846.9 |#############
  11426152.9 |
  11591458.9 |
  11756764.9 |##########################
  11922070.9 |#############
  (1 below, 1 above range)

```

## Diagnostics

- **registry_check**: CV=21.3% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=96.0% of algo (FFI overhead may distort results)
