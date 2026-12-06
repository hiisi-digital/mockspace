# registry-cold: the registry check from nothing and through a warm index

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 124% faster than the next best (registry_index_warm)

registry_check (124.80 ms) leads registry_index_warm (279.24 ms) by 124%, a clear separation rather than a photo finish. CV 7.6%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_index_warm shows alternating (throttle bounce) (autocorr -0.61)

registry_index_warm's per-pass series has lag-1 autocorrelation -0.61, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (124.80 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### registry_index_warm is inconsistent: worst-20% is 2.2x its best-20%

registry_index_warm's best 20% of batches run at 251.32 ms but its worst 20% at 548.11 ms (2.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Baseline (registry_check) is the fastest** at 124799290.0 ns median
- 1 variant significantly slower than baseline
- Spread: 2.24x (fastest 124799290.0 ns, slowest 279244771.7 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18eea06bd6f85ee9 |
| Counter frequency | 2300230294 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| registry_check | 129208436ns | 124803339ns | 121067064ns | 126482889ns | 145526447ns | base |
| registry_index_warm | 328335899ns | 279248747ns | 251327775ns | 280745584ns | 548114968ns | +154.11% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| registry_check | 129202532ns | 121058805ns | 145519306ns | base | 0.000 |
| registry_index_warm | 328331745ns | 251324008ns | 548110954ns | +154.12% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| registry_check | 0.000 | 97.0% |
| registry_index_warm | 0.000 | 43.4% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| registry_check | 129208436ns | 129208436ns | base |
| registry_index_warm | 328335899ns | 328335899ns | +154.11% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 124799290ns | base | --- | [122167266, 130627769] | --- | --- | --- | --- |
| registry_index_warm | 279244772ns | +153007456.3ns (+122.6%) | [+129996929, +174976866]ns | [258930180, 299033578] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | registry_index_warm |
|---|---|---|---|
| 1 | 1 | 121997486ns | +126.4% |
| 1 | 2 | 128302470ns | +101.8% |
| 1 | 3 | 130627769ns | +117.1% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| registry_check | -0.044 | ok |
| registry_index_warm | -0.610 | HIGH- (thermal bounce) |

**Consistency summary:**

- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| registry_check | 1609.0ns | 129202531.6ns | 0.0% |  |
| registry_index_warm | 336148569.3ns | 328331744.9ns | 102.4% | HIGH |

## Distribution (algo ns)

```
registry_check (n=15, range 121058804.9-145519305.6 ns)
  121058804.9 |########################################
  122281829.9 |####################
  123504854.9 |
  124727880.0 |##########
  125950905.0 |##########
  127173930.0 |##########
  128396955.1 |
  129619980.1 |##########
  130843005.1 |
  132066030.2 |
  133289055.2 |
  134512080.3 |
  135735105.3 |
  136958130.3 |##########
  138181155.4 |
  139404180.4 |
  140627205.4 |##########
  141850230.5 |
  143073255.5 |##########
  144296280.5 |
  (1 below, 1 above range)

registry_index_warm (n=15, range 251324007.6-548110953.7 ns)
  251324007.6 |########################################
  266163354.9 |##############################
  281002702.2 |##########
  295842049.5 |##############################
  310681396.9 |
  325520744.2 |
  340360091.5 |
  355199438.8 |
  370038786.1 |##########
  384878133.4 |
  399717480.7 |
  414556828.0 |
  429396175.3 |##########
  444235522.6 |
  459074869.9 |
  473914217.2 |
  488753564.5 |
  503592911.8 |
  518432259.1 |
  533271606.4 |
  (1 below, 1 above range)

```

## Diagnostics

- **registry_index_warm**: CV=44.1% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=102.1% of algo (FFI overhead may distort results)
