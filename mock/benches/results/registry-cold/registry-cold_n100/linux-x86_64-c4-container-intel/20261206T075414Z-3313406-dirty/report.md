# registry-cold: today's registry check and muisti's repository index, built cold

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 1287% faster than the next best (muisti_repo_index)

registry_check (2.92 ms) leads muisti_repo_index (40.55 ms) by 1287%, a clear separation rather than a photo finish. CV 13.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### muisti_repo_index shows alternating (throttle bounce) (autocorr -0.67)

muisti_repo_index's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (2.92 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 13.9x the fastest

Fastest registry_check (2.92 ms) to slowest muisti_repo_index (40.55 ms): 13.9x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

## Key findings

- **Baseline (registry_check) is the fastest** at 2922718.4 ns median
- 1 variant significantly slower than baseline
- Spread: 13.87x (fastest 2922718.4 ns, slowest 40548349.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: today's registry check and muisti's repository index, built cold |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9aef60f0d4df |
| Counter frequency | 2300303110 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| muisti_repo_index | 42971195ns | 40552365ns | 37307542ns | 41237641ns | 53835507ns | +1276.62% |
| registry_check | 3121489ns | 2924276ns | 2669873ns | 3082232ns | 3690874ns | base |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| muisti_repo_index | 42968145ns | 37304696ns | 53831795ns | +1277.39% | 0.000 |
| registry_check | 3119534ns | 2668757ns | 3688150ns | base | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| muisti_repo_index | 0.000 | 6.6% |
| registry_check | 0.000 | 91.3% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| muisti_repo_index | 42971195ns | 42971195ns | +1276.62% |
| registry_check | 3121489ns | 3121489ns | base |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 2922718ns | base | --- | [2774304, 3460653] | --- | --- | --- | --- |
| muisti_repo_index | 40548349ns | +37449062.2ns (+1281.3%) | [+36909133, +41242009]ns | [40156260, 42866407] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | muisti_repo_index |
|---|---|---|---|
| 1 | 1 | 3573384ns | +1029.7% |
| 1 | 2 | 2769605ns | +1644.9% |
| 1 | 3 | 2820602ns | +1326.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| muisti_repo_index | -0.667 | HIGH- (thermal bounce) |
| registry_check | -0.200 | moderate- |

**Consistency summary:**

- **muisti_repo_index**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| muisti_repo_index | 1379.5ns | 42968145.0ns | 0.0% |  |
| registry_check | 561.4ns | 3119534.2ns | 0.0% |  |

## Distribution (algo ns)

```
muisti_repo_index (n=15, range 37304696.0-53831794.6 ns)
  37304696.0 |
  38131050.9 |########
  38957405.9 |
  39783760.8 |########################################
  40610115.7 |########
  41436470.6 |########
  42262825.6 |########
  43089180.5 |
  43915535.4 |########
  44741890.4 |
  45568245.3 |
  46394600.2 |
  47220955.2 |
  48047310.1 |########
  48873665.0 |
  49700020.0 |
  50526374.9 |
  51352729.8 |
  52179084.7 |
  53005439.7 |########
  (2 below, 1 above range)

registry_check (n=15, range 2668756.9-3688150.1 ns)
  2668756.9 |########################################
  2719726.5 |####################
  2770696.2 |########################################
  2821665.9 |
  2872635.5 |########################################
  2923605.2 |
  2974574.8 |
  3025544.5 |
  3076514.2 |
  3127483.8 |####################
  3178453.5 |
  3229423.2 |
  3280392.8 |
  3331362.5 |
  3382332.2 |
  3433301.8 |########################################
  3484271.5 |####################
  3535241.1 |########################################
  3586210.8 |
  3637180.5 |
  (1 below, 1 above range)

```
