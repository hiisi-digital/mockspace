# registry-cold: today's registry check and muisti's repository index, built cold

2 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### registry_check dominates: 208% faster than the next best (muisti_repo_index)

registry_check (120.95 ms) leads muisti_repo_index (372.15 ms) by 208%, a clear separation rather than a photo finish. CV 17.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### registry_check is fastest but the noisiest (CV 17.8%)

registry_check wins on median (120.95 ms) yet has the highest variance (CV 17.8%), while muisti_repo_index is the steadiest (CV 6.9%, 372.15 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### registry_check shows alternating (throttle bounce) (autocorr -0.64)

registry_check's per-pass series has lag-1 autocorrelation -0.64, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### No variant beats the baseline (registry_check)

The baseline registry_check is the fastest (120.95 ms median); no rival improves on it (all deltas are >= 0).

_Why it matters:_ When nothing beats the baseline, the current choice stands; the contenders cost speed for whatever else they buy.

### Wide spread: slowest is 3.1x the fastest

Fastest registry_check (120.95 ms) to slowest muisti_repo_index (372.15 ms): 3.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

## Key findings

- **Baseline (registry_check) is the fastest** at 120954622.5 ns median
- 1 variant significantly slower than baseline
- Spread: 3.08x (fastest 120954622.5 ns, slowest 372149472.7 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: today's registry check and muisti's repository index, built cold |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee9b1502fa9f57 |
| Counter frequency | 2300303110 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| muisti_repo_index | 371080609ns | 372152833ns | 337640129ns | 368521565ns | 412198220ns | +181.66% |
| registry_check | 131747334ns | 120958858ns | 116310914ns | 124598758ns | 168629485ns | base |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| muisti_repo_index | 371077208ns | 337636106ns | 412195296ns | +181.68% | 0.000 |
| registry_check | 131738513ns | 116302164ns | 168625835ns | base | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (registry_check; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| muisti_repo_index | 0.000 | 31.3% |
| registry_check | 0.000 | 96.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| muisti_repo_index | 371080609ns | 371080609ns | +181.66% |
| registry_check | 131747334ns | 131747334ns | base |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 120954622ns | base | --- | [118260593, 136180487] | --- | --- | --- | --- |
| muisti_repo_index | 372149473ns | +235875808.1ns (+195.0%) | [+221379090, +259455043]ns | [353087153, 376085197] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | muisti_repo_index |
|---|---|---|---|
| 1 | 1 | 116500572ns | +201.4% |
| 1 | 2 | 136678315ns | +172.3% |
| 1 | 3 | 120895629ns | +211.1% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| muisti_repo_index | -0.090 | ok |
| registry_check | -0.638 | HIGH- (thermal bounce) |

**Consistency summary:**

- **muisti_repo_index**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| muisti_repo_index | 1563.7ns | 371077208.4ns | 0.0% |  |
| registry_check | 1585.1ns | 131738512.7ns | 0.0% |  |

## Distribution (algo ns)

```
muisti_repo_index (n=15, range 337636106.3-412195295.8 ns)
  337636106.3 |
  341364065.7 |########################################
  345092025.2 |
  348819984.7 |####################
  352547944.2 |####################
  356275903.7 |
  360003863.1 |####################
  363731822.6 |####################
  367459782.1 |
  371187741.6 |########################################
  374915701.0 |########################################
  378643660.5 |
  382371620.0 |
  386099579.5 |####################
  389827539.0 |
  393555498.4 |
  397283457.9 |
  401011417.4 |
  404739376.9 |####################
  408467336.4 |####################
  (1 below, 1 above range)

registry_check (n=15, range 116302164.1-168625835.2 ns)
  116302164.1 |########################################
  118918347.6 |########################################
  121534531.2 |
  124150714.7 |
  126766898.3 |
  129383081.8 |##########
  131999265.4 |
  134615449.0 |####################
  137231632.5 |
  139847816.1 |
  142463999.6 |
  145080183.2 |
  147696366.7 |##########
  150312550.3 |
  152928733.8 |
  155544917.4 |
  158161100.9 |
  160777284.5 |##########
  163393468.1 |
  166009651.6 |
  (1 below, 1 above range)

```
