# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 1015% faster than the next best (registry_index_warm)

registry_check (1.41 ms) leads registry_index_warm (15.71 ms) by 1015%, a clear separation rather than a photo finish. CV 27.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (1.41 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 11.1x the fastest

Fastest registry_check (1.41 ms) to slowest registry_index_warm (15.71 ms): 11.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_index_warm is inconsistent: worst-20% is 5.0x its best-20%

registry_index_warm's best 20% of batches run at 8.53 ms but its worst 20% at 42.76 ms (5.0x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 1409599.0 ns median
- 1 variant significantly slower than baseline
- Spread: 11.15x (fastest 1409599.0 ns, slowest 15711635.8 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18eea04646f4016f |
| Counter frequency | 2300230294 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 1664601ns | 1415131ns | 1357306ns | 1575855ns | 2238135ns | base |
| registry_index_warm | 19280228ns | 15715033ns | 8531288ns | 15035161ns | 42764369ns | +1058.25% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 1662479ns | 1356908ns | 2234071ns | base | 0.000 |
| registry_index_warm | 19277151ns | 8528537ns | 42761543ns | +1059.54% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 96.3% |
| registry_index_warm | 0.000 | 8.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 1664601ns | 1664601ns | base |
| registry_index_warm | 19280228ns | 19280228ns | +1058.25% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1409599ns | base | --- | [1374379, 2136468] | --- | --- | --- | --- |
| registry_index_warm | 15711636ns | +14347674.0ns (+1017.9%) | [+8560730, +16986007]ns | [11861804, 18164772] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 2189948ns | +498.6% |
| 1 | 2 | 1388155ns | +520.7% |
| 1 | 3 | 1363962ns | +1244.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.152 | ok |
| registry_index_warm | -0.474 | moderate- |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 388.4ns | 1662479.3ns | 0.0% |  |
| registry_index_warm | 12442509.0ns | 19277151.2ns | 64.5% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 1356907.6-2234071.4 ns)
  1356907.6 |########################################
  1400765.8 |################
  1444624.0 |
  1488482.1 |########
  1532340.3 |
  1576198.5 |
  1620056.7 |
  1663914.9 |
  1707773.1 |
  1751631.3 |
  1795489.5 |
  1839347.7 |
  1883205.9 |
  1927064.1 |
  1970922.3 |
  2014780.5 |
  2058638.7 |
  2102496.9 |################
  2146355.0 |########
  2190213.2 |########
  (2 below, 1 above range)

registry_index_warm (n=15, range 8528537.5-42761542.7 ns)
  8528537.5 |####################
  10240187.8 |##########
  11951838.0 |####################
  13663488.3 |
  15375138.5 |##########
  17086788.8 |########################################
  18798439.1 |
  20510089.3 |####################
  22221739.6 |
  23933389.8 |
  25645040.1 |
  27356690.4 |
  29068340.6 |
  30779990.9 |
  32491641.1 |
  34203291.4 |
  35914941.7 |
  37626591.9 |
  39338242.2 |
  41049892.4 |
  (2 below, 1 above range)

```

## Diagnostics

- **registry_check**: CV=22.9% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=93.4% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 5.0x (possible bimodal distribution)
- **registry_index_warm**: bridge=72.3% of algo (FFI overhead may distort results)
