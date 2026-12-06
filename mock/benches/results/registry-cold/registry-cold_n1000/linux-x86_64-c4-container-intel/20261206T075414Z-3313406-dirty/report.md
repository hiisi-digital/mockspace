# registry-cold: today's registry check and muisti's repository index, built cold

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 407% faster than the next best (muisti_repo_index)

registry_check (17.11 ms) leads muisti_repo_index (86.69 ms) by 407%, a clear separation rather than a photo finish. CV 7.2%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (17.11 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 5.1x the fastest

Fastest registry_check (17.11 ms) to slowest muisti_repo_index (86.69 ms): 5.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

## Key findings

- **Baseline (registry_check) is the fastest** at 17110307.1 ns median
- 1 variant significantly slower than baseline
- Spread: 5.07x (fastest 17110307.1 ns, slowest 86692354.5 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: today's registry check and muisti's repository index, built cold |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9afbc039ed63 |
| Counter frequency | 2300303110 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| muisti_repo_index | 89181225ns | 86696322ns | 73053166ns | 88497337ns | 107360949ns | +422.85% |
| registry_check | 17056817ns | 17114582ns | 15162987ns | 17216101ns | 18472793ns | base |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| muisti_repo_index | 89177612ns | 73049450ns | 107357097ns | +423.01% | 0.000 |
| registry_check | 17050955ns | 15160199ns | 18465514ns | base | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| muisti_repo_index | 0.000 | 17.5% |
| registry_check | 0.000 | 88.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| muisti_repo_index | 89181225ns | 89181225ns | +422.85% |
| registry_check | 17056817ns | 17056817ns | base |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 17110307ns | base | --- | [16594866, 17865086] | --- | --- | --- | --- |
| muisti_repo_index | 86692354ns | +69615462.0ns (+406.9%) | [+63477261, +81750882]ns | [81569127, 94876990] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | muisti_repo_index |
|---|---|---|---|
| 1 | 1 | 16340351ns | +380.4% |
| 1 | 2 | 16844772ns | +425.0% |
| 1 | 3 | 17865086ns | +431.1% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| muisti_repo_index | -0.010 | ok |
| registry_check | -0.025 | ok |

**Consistency summary:**

- **muisti_repo_index**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| muisti_repo_index | 1499.4ns | 89177612.3ns | 0.0% |  |
| registry_check | 1441.3ns | 17050954.7ns | 0.0% |  |

## Distribution (algo ns)

```
muisti_repo_index (n=15, range 73049449.5-107357097.1 ns)
  73049449.5 |####################
  74764831.9 |
  76480214.3 |
  78195596.7 |####################
  79910979.1 |########################################
  81626361.4 |####################
  83341743.8 |
  85057126.2 |########################################
  86772508.6 |####################
  88487891.0 |
  90203273.3 |
  91918655.7 |
  93634038.1 |########################################
  95349420.5 |
  97064802.9 |
  98780185.2 |
  100495567.6 |####################
  102210950.0 |####################
  103926332.4 |
  105641714.8 |####################
  (1 below, 1 above range)

registry_check (n=15, range 15160199.1-18465513.9 ns)
  15160199.1 |
  15325464.9 |
  15490730.6 |
  15655996.3 |
  15821262.1 |
  15986527.8 |
  16151793.6 |
  16317059.3 |########################################
  16482325.0 |####################
  16647590.8 |
  16812856.5 |########################################
  16978122.3 |####################
  17143388.0 |
  17308653.7 |####################
  17473919.5 |
  17639185.2 |
  17804450.9 |########################################
  17969716.7 |########################################
  18134982.4 |
  18300248.2 |####################
  (2 below, 1 above range)

```
