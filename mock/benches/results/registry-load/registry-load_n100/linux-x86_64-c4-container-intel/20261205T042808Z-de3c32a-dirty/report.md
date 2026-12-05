# registry-load: today's loader against the table carrier and the gather

4 variants, 30 samples per variant.
Baseline: **today_all**

## Highlights

Baseline for all deltas below: **today_all**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### today_one dominates: 149% faster than the next best (today_all)

today_one (227.54 us) leads today_all (565.49 us) by 149%, a clear separation rather than a photo finish. CV 30.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### today_one beats baseline by 54% (significant)

today_one is -308.05 us (54%) faster than baseline today_all, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### table_all is an outlier: 4.6x slower than the field

table_all (1.04 ms) is 4.6x the fastest (227.54 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### Wide spread: slowest is 4.6x the fastest

Fastest today_one (227.54 us) to slowest table_all (1.04 ms): 4.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### table_one is inconsistent: worst-20% is 7.3x its best-20%

table_one's best 20% of batches run at 368.85 us but its worst 20% at 2.68 ms (7.3x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: today_one** at 227536.2 ns median (-59.8% vs baseline)
- 1 variant significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 4.58x (fastest 227536.2 ns, slowest 1043035.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-load: today's loader against the table carrier and the gather |
| Passes | 3 |
| Runs per pass | 10 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee411bc4108593 |
| Counter frequency | 2300322548 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| table_all | 1041535ns | 1048825ns | 707813ns | 998057ns | 1505692ns | +63.12% |
| table_one | 950056ns | 590421ns | 369806ns | 564425ns | 2687197ns | +48.79% |
| today_all | 638523ns | 565642ns | 515471ns | 613487ns | 836681ns | base |
| today_one | 265185ns | 227815ns | 205962ns | 246586ns | 380205ns | -58.47% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| table_all | 1039366ns | 705952ns | 1503793ns | +63.14% | 0.000 |
| table_one | 948623ns | 368849ns | 2683129ns | +48.90% | 0.000 |
| today_all | 637095ns | 515201ns | 834913ns | base | 0.000 |
| today_one | 264083ns | 205830ns | 379584ns | -58.55% | 0.000 |

## Performance model

- Peak throughput: **0.000 Gops/s** (today_one; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| table_all | 0.000 | 19.7% |
| table_one | 0.000 | 34.9% |
| today_all | 0.000 | 36.4% |
| today_one | 0.000 | 90.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| table_all | 1041535ns | 1041535ns | +63.12% |
| table_one | 950056ns | 950056ns | +48.79% |
| today_all | 638523ns | 638523ns | base |
| today_one | 265185ns | 265185ns | -58.47% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| today_all | 565488ns | base | --- | [542456, 707054] | --- | --- | --- | --- |
| table_all | 1043035ns | +490718.0ns (+86.8%) | [+202190, +551343]ns | [856783, 1088984] | YES | 0.0000 | 0.0000 | 0 |
| table_one | 589594ns | no significant difference | [-25452, +61222]ns | [527010, 612470] | no | 0.2005 | 0.2005 | 0 |
| today_one | 227536ns | -308051.6ns (-54.5%) | [-456509, -276206]ns | [212756, 278073] | YES | 0.0000 | 0.0000 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | today_all | table_all | table_one | today_one |
|---|---|---|---|---|---|
| 1 | 1 | 817363ns | +73.5% | -53.6% | -74.3% |
| 1 | 2 | 533329ns | +102.4% | +13.1% | -58.9% |
| 1 | 3 | 544304ns | +33.8% | +12.5% | -36.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| table_all | -0.000 | ok |
| table_one | -0.147 | ok |
| today_all | -0.187 | ok |
| today_one | -0.133 | ok |

**Consistency summary:**

- **table_all**: won 0/3, lost 3/3
- **table_one**: won 1/3, lost 2/3
- **today_one**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| table_all | 501.9ns | 1039366.2ns | 0.0% |  |
| table_one | 199.6ns | 948623.1ns | 0.0% |  |
| today_all | 274.1ns | 637094.9ns | 0.0% |  |
| today_one | 138.4ns | 264083.5ns | 0.1% |  |

## Distribution (algo ns)

```
table_all (n=30, range 705952.1-1503793.4 ns)
  705952.1 |########################################
  745844.1 |################
  785736.2 |
  825628.3 |
  865520.3 |
  905412.4 |########
  945304.5 |########
  985196.5 |################
  1025088.6 |################################
  1064980.7 |########################
  1104872.7 |
  1144764.8 |################
  1184656.9 |########
  1224548.9 |
  1264441.0 |
  1304333.1 |
  1344225.1 |
  1384117.2 |################
  1424009.3 |
  1463901.3 |
  (3 below, 4 above range)

table_one (n=30, range 368848.8-2683129.4 ns)
  368848.8 |#####################
  484562.8 |####################################
  600276.8 |########################################
  715990.8 |
  831704.9 |
  947418.9 |
  1063132.9 |
  1178847.0 |
  1294561.0 |
  1410275.0 |
  1525989.1 |
  1641703.1 |
  1757417.1 |
  1873131.1 |
  1988845.2 |
  2104559.2 |
  2220273.2 |
  2335987.3 |
  2451701.3 |
  2567415.3 |
  (2 below, 1 above range)

today_all (n=30, range 515201.3-834913.5 ns)
  515201.3 |#################################
  531186.9 |########################################
  547172.5 |######
  563158.2 |##########################
  579143.8 |
  595129.4 |
  611115.0 |
  627100.6 |######
  643086.2 |
  659071.8 |
  675057.4 |
  691043.0 |
  707028.6 |
  723014.2 |
  738999.8 |
  754985.4 |
  770971.0 |######
  786956.6 |######
  802942.3 |##########################
  818927.9 |#############
  (3 below, 2 above range)

today_one (n=30, range 205830.2-379584.0 ns)
  205830.2 |########################################
  214517.9 |###############
  223205.6 |###############
  231893.3 |
  240581.0 |###############
  249268.6 |
  257956.3 |
  266644.0 |
  275331.7 |
  284019.4 |
  292707.1 |
  301394.8 |#####
  310082.5 |##########
  318770.2 |
  327457.9 |
  336145.6 |###############
  344833.3 |
  353521.0 |#####
  362208.7 |
  370896.4 |#####
  (3 below, 2 above range)

```

## Diagnostics

- **table_all**: CV=27.2% (high variance, measurements may be unstable)
- **table_one**: CV=232.9% (high variance, measurements may be unstable)
- **table_one**: worst_20/best_20 = 7.3x (possible bimodal distribution)
- **today_all**: CV=20.9% (high variance, measurements may be unstable)
- **today_one**: CV=26.4% (high variance, measurements may be unstable)
