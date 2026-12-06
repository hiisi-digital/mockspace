# registry-cold: today's registry check and muisti's repository index, built cold

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 341% faster than the next best (muisti_repo_index)

registry_check (34.04 ms) leads muisti_repo_index (149.98 ms) by 341%, a clear separation rather than a photo finish. CV 36.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_check is fastest but the noisiest (CV 36.7%)

registry_check wins on median (34.04 ms) yet has the highest variance (CV 36.7%), while muisti_repo_index is the steadiest (CV 13.8%, 149.98 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (34.04 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 4.4x the fastest

Fastest registry_check (34.04 ms) to slowest muisti_repo_index (149.98 ms): 4.4x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_check is inconsistent: worst-20% is 2.0x its best-20%

registry_check's best 20% of batches run at 31.50 ms but its worst 20% at 62.38 ms (2.0x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 34036345.5 ns median
- 1 variant significantly slower than baseline
- Spread: 4.41x (fastest 34036345.5 ns, slowest 149981563.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: today's registry check and muisti's repository index, built cold |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9b07eb50d903 |
| Counter frequency | 2300303110 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| muisti_repo_index | 151244851ns | 149985331ns | 125196138ns | 150701857ns | 178922547ns | +252.82% |
| registry_check | 42866866ns | 34049638ns | 31506307ns | 40147761ns | 62384738ns | base |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| muisti_repo_index | 151241570ns | 125192977ns | 178918828ns | +252.87% | 0.000 |
| registry_check | 42860592ns | 31502826ns | 62380279ns | base | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| muisti_repo_index | 0.000 | 21.0% |
| registry_check | 0.000 | 92.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| muisti_repo_index | 151244851ns | 151244851ns | +252.82% |
| registry_check | 42866866ns | 42866866ns | base |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 34036346ns | base | --- | [32269568, 52318156] | --- | --- | --- | --- |
| muisti_repo_index | 149981564ns | +104029813.1ns (+305.6%) | [+93859908, +123918063]ns | [132089778, 170852875] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | muisti_repo_index |
|---|---|---|---|
| 1 | 1 | 60069087ns | +173.2% |
| 1 | 2 | 33047929ns | +417.0% |
| 1 | 3 | 32269568ns | +289.9% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| muisti_repo_index | -0.253 | moderate- |
| registry_check | -0.153 | ok |

**Consistency summary:**

- **muisti_repo_index**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| muisti_repo_index | 1538.0ns | 151241569.8ns | 0.0% |  |
| registry_check | 1823.8ns | 42860591.8ns | 0.0% |  |

## Distribution (algo ns)

```
muisti_repo_index (n=15, range 125192977.5-178918828.2 ns)
  125192977.5 |####################
  127879270.0 |####################
  130565562.5 |####################
  133251855.1 |
  135938147.6 |####################
  138624440.1 |
  141310732.7 |
  143997025.2 |####################
  146683317.7 |
  149369610.3 |####################
  152055902.8 |
  154742195.4 |####################
  157428487.9 |
  160114780.4 |
  162801073.0 |####################
  165487365.5 |
  168173658.0 |####################
  170859950.6 |########################################
  173546243.1 |
  176232535.6 |
  (2 below, 2 above range)

registry_check (n=15, range 31502825.7-62380279.1 ns)
  31502825.7 |########################################
  33046698.3 |########################################
  34590571.0 |
  36134443.7 |
  37678316.4 |
  39222189.0 |
  40766061.7 |#############
  42309934.4 |#############
  43853807.0 |
  45397679.7 |
  46941552.4 |
  48485425.1 |
  50029297.7 |
  51573170.4 |#############
  53117043.1 |
  54660915.7 |
  56204788.4 |
  57748661.1 |#############
  59292533.8 |#############
  60836406.4 |#############
  (2 below, 1 above range)

```

## Diagnostics

- **registry_check**: CV=29.1% (high variance, measurements may be unstable)
