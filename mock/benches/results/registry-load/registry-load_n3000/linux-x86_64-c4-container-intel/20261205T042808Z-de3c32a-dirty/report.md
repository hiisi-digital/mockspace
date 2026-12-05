# registry-load: today's loader against the table carrier and the gather

4 variants, 30 samples per variant.
Baseline: **today_all**

## Highlights

Baseline for all deltas below: **today_all**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### today_one dominates: 31% faster than the next best (table_one)

today_one (2.20 ms) leads table_one (2.87 ms) by 31%, a clear separation rather than a photo finish. CV 60.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### today_one beats baseline by 89% (significant)

today_one is -14.81 ms (89%) faster than baseline today_all, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### table_all is an outlier: 7.7x slower than the field

table_all (16.97 ms) is 7.7x the fastest (2.20 ms), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### today_one is fastest but the noisiest (CV 60.7%)

today_one wins on median (2.20 ms) yet has the highest variance (CV 60.7%), while table_one is the steadiest (CV 16.3%, 2.87 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### table_all shows alternating (throttle bounce) (autocorr -0.67)

table_all's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {today_one, table_one} vs {today_all, table_all} (481% apart)

The field splits into a fast tier {today_one, table_one} and a slow tier {today_all, table_all} with a 481% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 7.7x the fastest

Fastest today_one (2.20 ms) to slowest table_all (16.97 ms): 7.7x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### today_one is inconsistent: worst-20% is 2.9x its best-20%

today_one's best 20% of batches run at 1.47 ms but its worst 20% at 4.30 ms (2.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: today_one** at 2196445.5 ns median (-86.8% vs baseline)
- 2 variants significantly faster than baseline
- Spread: 7.73x (fastest 2196445.5 ns, slowest 16974296.0 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-load: today's loader against the table carrier and the gather |
| Passes | 3 |
| Runs per pass | 10 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee4142d4924a83 |
| Counter frequency | 2300322548 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| table_all | 22566523ns | 16976553ns | 16613048ns | 20363616ns | 35128719ns | +15.82% |
| table_one | 2571211ns | 2869285ns | 1907072ns | 2636026ns | 3040904ns | -86.80% |
| today_all | 19483597ns | 16664937ns | 15874608ns | 17393131ns | 29363986ns | base |
| today_one | 2385835ns | 2197840ns | 1470376ns | 2052293ns | 4301920ns | -87.75% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| table_all | 22558841ns | 16610786ns | 35104073ns | +15.81% | 0.000 |
| table_one | 2569211ns | 1906357ns | 3039373ns | -86.81% | 0.001 |
| today_all | 19479691ns | 15871797ns | 29357053ns | base | 0.000 |
| today_one | 2383808ns | 1469545ns | 4297814ns | -87.76% | 0.001 |

## Performance model

- Peak throughput: **0.002 Gops/s** (today_one; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| table_all | 0.000 | 8.7% |
| table_one | 0.001 | 51.2% |
| today_all | 0.000 | 8.8% |
| today_one | 0.001 | 66.9% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| table_all | 22566523ns | 22566523ns | +15.82% |
| table_one | 2571211ns | 2571211ns | -86.80% |
| today_all | 19483597ns | 19483597ns | base |
| today_one | 2385835ns | 2385835ns | -87.75% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| today_all | 16659329ns | base | --- | [16281814, 18308529] | --- | --- | --- | --- |
| table_all | 16974296ns | no significant difference | [-257758, +4002383]ns | [16820149, 23849759] | no | 0.0987 | 0.0987 | 0 |
| table_one | 2868050ns | -14475280.9ns (-86.9%) | [-15826420, -13982196]ns | [2221384, 2914697] | YES | 0.0000 | 0.0000 | 0 |
| today_one | 2196446ns | -14811499.5ns (-88.9%) | [-16367283, -14135614]ns | [1665227, 2260783] | YES | 0.0000 | 0.0000 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | today_all | table_all | table_one | today_one |
|---|---|---|---|---|---|
| 1 | 1 | 16386320ns | +3.6% | -88.2% | -86.2% |
| 1 | 2 | 17018208ns | +89.7% | -83.1% | -86.7% |
| 1 | 3 | 17285487ns | -3.4% | -82.8% | -91.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| table_all | -0.667 | HIGH- (thermal bounce) |
| table_one | -0.116 | ok |
| today_all | -0.035 | ok |
| today_one | -0.169 | ok |

**Consistency summary:**

- **table_all**: won 1/3, lost 2/3
- **table_one**: won 3/3, lost 0/3
- **today_one**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| table_all | 1138.6ns | 22558841.0ns | 0.0% |  |
| table_one | 421.6ns | 2569211.3ns | 0.0% |  |
| today_all | 1500.8ns | 19479691.3ns | 0.0% |  |
| today_one | 519.5ns | 2383808.4ns | 0.0% |  |

## Distribution (algo ns)

```
table_all (n=30, range 16610786.5-35104073.1 ns)
  16610786.5 |########################################
  17535450.8 |
  18460115.1 |
  19384779.5 |
  20309443.8 |
  21234108.1 |########
  22158772.5 |
  23083436.8 |##
  24008101.1 |##
  24932765.5 |
  25857429.8 |
  26782094.1 |##
  27706758.4 |##
  28631422.8 |
  29556087.1 |
  30480751.4 |##
  31405415.8 |#####
  32330080.1 |
  33254744.4 |
  34179408.8 |#####
  (2 below, 2 above range)

table_one (n=30, range 1906357.1-3039373.2 ns)
  1906357.1 |########################################
  1963007.9 |
  2019658.7 |
  2076309.5 |########
  2132960.3 |########
  2189611.1 |
  2246261.9 |################
  2302912.7 |
  2359563.5 |
  2416214.3 |
  2472865.1 |
  2529515.9 |
  2586166.7 |
  2642817.5 |########
  2699468.3 |
  2756119.1 |
  2812769.9 |################
  2869420.7 |########################################
  2926071.5 |################################
  2982722.3 |########################
  (3 below, 3 above range)

today_all (n=30, range 15871796.7-29357052.9 ns)
  15871796.7 |########################################
  16546059.5 |###
  17220322.3 |######
  17894585.1 |##########
  18568847.9 |###
  19243110.8 |
  19917373.6 |######
  20591636.4 |
  21265899.2 |###
  21940162.0 |
  22614424.8 |
  23288687.6 |
  23962950.4 |
  24637213.3 |
  25311476.1 |
  25985738.9 |
  26660001.7 |
  27334264.5 |
  28008527.3 |
  28682790.1 |
  (3 below, 5 above range)

today_one (n=30, range 1469544.6-4297813.6 ns)
  1469544.6 |########################
  1610958.0 |############
  1752371.5 |
  1893784.9 |
  2035198.4 |############
  2176611.8 |########################################
  2318025.3 |############
  2459438.7 |
  2600852.2 |
  2742265.6 |
  2883679.1 |
  3025092.5 |
  3166506.0 |
  3307919.4 |
  3449332.9 |
  3590746.3 |
  3732159.8 |
  3873573.2 |
  4014986.7 |
  4156400.1 |
  (2 below, 3 above range)

```

## Diagnostics

- **table_all**: CV=32.9% (high variance, measurements may be unstable)
- **today_all**: CV=27.6% (high variance, measurements may be unstable)
- **today_one**: CV=56.0% (high variance, measurements may be unstable)
