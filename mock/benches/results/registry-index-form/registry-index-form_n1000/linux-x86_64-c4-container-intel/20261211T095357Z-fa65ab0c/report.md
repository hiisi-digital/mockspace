# registry-index-form: what a kept form of the registry index costs, part by part

9 variants, 15 samples per variant.
Baseline: **parse**

## Highlights

Baseline for all deltas below: **parse**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### key_stat dominates: 263% faster than the next best (key_sha256)

key_stat (18.95 us) leads key_sha256 (68.70 us) by 263%, a clear separation rather than a photo finish. CV 25.3%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### key_stat beats baseline by 99% (significant)

key_stat is -2.47 ms (99%) faster than baseline parse, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### decode_toml is an outlier: 576.8x slower than the field

decode_toml (10.93 ms) is 576.8x the fastest (18.95 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### key_stat is fastest but the noisiest (CV 25.3%)

key_stat wins on median (18.95 us) yet has the highest variance (CV 25.3%), while key_git_blob is the steadiest (CV 5.9%, 262.17 us).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### decode_json shows alternating (throttle bounce) (autocorr -0.67)

decode_json's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 576.8x the fastest

Fastest key_stat (18.95 us) to slowest decode_toml (10.93 ms): 576.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### read is inconsistent: worst-20% is 1.8x its best-20%

read's best 20% of batches run at 115.72 us but its worst 20% at 203.47 us (1.8x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: key_stat** at 18950.9 ns median (-99.2% vs baseline)
- 7 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 576.80x (fastest 18950.9 ns, slowest 10930874.5 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-index-form: what a kept form of the registry index costs, part by part |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f02a8932ec07b5 |
| Counter frequency | 2300391126 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| decode_json | 1157336ns | 1024819ns | 937156ns | 1115922ns | 1501757ns | -59.60% |
| decode_postcard | 574504ns | 554444ns | 509365ns | 560422ns | 681891ns | -79.95% |
| decode_toml | 12371024ns | 10943823ns | 10182217ns | 11976842ns | 15742377ns | +331.84% |
| key_git_blob | 266636ns | 264292ns | 248376ns | 263435ns | 294501ns | -90.69% |
| key_sha256 | 74697ns | 75898ns | 67963ns | 74059ns | 83347ns | -97.39% |
| key_stat | 24992ns | 25757ns | 18754ns | 24377ns | 33074ns | -99.13% |
| key_tree | 1949551ns | 1878426ns | 1551390ns | 1929658ns | 2407392ns | -31.95% |
| parse | 2864711ns | 2502045ns | 2292303ns | 2755769ns | 3763949ns | base |
| read | 158086ns | 141862ns | 120382ns | 152113ns | 213708ns | -94.48% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| decode_json | 1152783ns | 934698ns | 1494696ns | -59.71% | 0.001 |
| decode_postcard | 570832ns | 507974ns | 673141ns | -80.05% | 0.002 |
| decode_toml | 12365140ns | 10179353ns | 15738286ns | +332.19% | 0.000 |
| key_git_blob | 262876ns | 246698ns | 287667ns | -90.81% | 0.004 |
| key_sha256 | 71535ns | 66594ns | 80693ns | -97.50% | 0.014 |
| key_stat | 21596ns | 16652ns | 29011ns | -99.25% | 0.046 |
| key_tree | 1944958ns | 1549174ns | 2402026ns | -32.02% | 0.001 |
| parse | 2861040ns | 2291050ns | 3762089ns | base | 0.000 |
| read | 152622ns | 115718ns | 203470ns | -94.67% | 0.007 |

## Performance model

- Peak throughput: **0.060 Gops/s** (key_stat; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| decode_json | 0.001 | 1.6% |
| decode_postcard | 0.002 | 3.0% |
| decode_toml | 0.000 | 0.2% |
| key_git_blob | 0.004 | 6.4% |
| key_sha256 | 0.015 | 24.2% |
| key_stat | 0.053 | 87.9% |
| key_tree | 0.001 | 0.9% |
| parse | 0.000 | 0.7% |
| read | 0.007 | 11.9% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| decode_json | 1157336ns | 1157336ns | -59.60% |
| decode_postcard | 574504ns | 574504ns | -79.95% |
| decode_toml | 12371024ns | 12371024ns | +331.84% |
| key_git_blob | 266636ns | 266636ns | -90.69% |
| key_sha256 | 74697ns | 74697ns | -97.39% |
| key_stat | 24992ns | 24992ns | -99.13% |
| key_tree | 1949551ns | 1949551ns | -31.95% |
| parse | 2864711ns | 2864711ns | base |
| read | 158086ns | 158086ns | -94.48% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| parse | 2490983ns | base | --- | [2306152, 3578470] | --- | --- | --- | --- |
| decode_json | 1015453ns | -1502035.6ns (-60.3%) | [-2324088, -906262]ns | [952532, 1413636] | YES | 0.0001 | 0.0001 | 0 |
| decode_postcard | 551065ns | -1927527.2ns (-77.4%) | [-2855231, -1755086]ns | [522143, 610214] | YES | 0.0001 | 0.0001 | 0 |
| decode_toml | 10930874ns | +8439891.4ns (+338.8%) | [+7144912, +13162396]ns | [10259090, 15570517] | YES | 0.0001 | 0.0001 | 0 |
| key_git_blob | 262170ns | -2222573.6ns (-89.2%) | [-3126875, -2080957]ns | [247848, 268027] | YES | 0.0001 | 0.0001 | 0 |
| key_sha256 | 68704ns | -2423587.4ns (-97.3%) | [-3450397, -2310032]ns | [66647, 76168] | YES | 0.0001 | 0.0001 | 0 |
| key_stat | 18951ns | -2472867.7ns (-99.3%) | [-3500691, -2357806]ns | [17658, 27461] | YES | 0.0001 | 0.0001 | 0 |
| key_tree | 1868233ns | -840231.9ns (-33.7%) | [-1093447, -494490]ns | [1601672, 2177704] | YES | 0.0001 | 0.0001 | 0 |
| read | 139736ns | -2296291.4ns (-92.2%) | [-3277921, -2194756]ns | [121224, 181050] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | parse | decode_json | decode_postcard | decode_toml | key_git_blob | key_sha256 | key_stat | key_tree | read |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 3578470ns | -73.3% | -84.9% | +186.7% | -92.5% | -97.9% | -99.2% | -39.1% | -96.6% |
| 1 | 2 | 2306152ns | -38.7% | -73.5% | +575.2% | -89.3% | -97.0% | -99.2% | -20.0% | -92.1% |
| 1 | 3 | 2414650ns | -60.6% | -78.4% | +352.7% | -89.1% | -97.2% | -99.2% | -33.7% | -94.2% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| decode_json | -0.667 | HIGH- (thermal bounce) |
| decode_postcard | -0.636 | HIGH- (thermal bounce) |
| decode_toml | -0.658 | HIGH- (thermal bounce) |
| key_git_blob | -0.614 | HIGH- (thermal bounce) |
| key_sha256 | -0.065 | ok |
| key_stat | -0.241 | moderate- |
| key_tree | -0.005 | ok |
| parse | -0.213 | moderate- |
| read | -0.606 | HIGH- (thermal bounce) |

**Consistency summary:**

- **decode_json**: won 3/3, lost 0/3
- **decode_postcard**: won 3/3, lost 0/3
- **decode_toml**: won 0/3, lost 3/3
- **key_git_blob**: won 3/3, lost 0/3
- **key_sha256**: won 3/3, lost 0/3
- **key_stat**: won 3/3, lost 0/3
- **key_tree**: won 3/3, lost 0/3
- **read**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| decode_json | 5415355.5ns | 1152783.3ns | 469.8% | HIGH |
| decode_postcard | 4215574.6ns | 570831.8ns | 738.5% | HIGH |
| decode_toml | 14157686.3ns | 12365139.7ns | 114.5% | HIGH |
| key_git_blob | 5272852.2ns | 262876.4ns | 2005.8% | HIGH |
| key_sha256 | 3627301.4ns | 71535.3ns | 5070.6% | HIGH |
| key_stat | 12965197.6ns | 21595.9ns | 60035.5% | HIGH |
| key_tree | 7541741.5ns | 1944957.6ns | 387.8% | HIGH |
| parse | 3920299.3ns | 2861039.9ns | 137.0% | HIGH |
| read | 3515155.8ns | 152622.3ns | 2303.2% | HIGH |

## Distribution (algo ns)

```
decode_json (n=15, range 934697.8-1494696.1 ns)
  934697.8 |########################################
  962697.7 |########
  990697.6 |########
  1018697.5 |
  1046697.4 |
  1074697.4 |########
  1102697.3 |
  1130697.2 |
  1158697.1 |
  1186697.0 |
  1214697.0 |
  1242696.9 |########
  1270696.8 |
  1298696.7 |
  1326696.6 |
  1354696.5 |
  1382696.5 |########
  1410696.4 |################
  1438696.3 |
  1466696.2 |
  (1 below, 2 above range)

decode_postcard (n=15, range 507973.9-673140.9 ns)
  507973.9 |####################
  516232.3 |########################################
  524490.6 |####################
  532749.0 |####################
  541007.3 |####################
  549265.7 |####################
  557524.0 |####################
  565782.4 |
  574040.7 |########################################
  582299.1 |
  590557.4 |
  598815.8 |
  607074.1 |####################
  615332.5 |
  623590.8 |
  631849.2 |####################
  640107.5 |
  648365.9 |
  656624.2 |####################
  664882.6 |
  (1 below, 1 above range)

decode_toml (n=15, range 10179353.1-15738285.5 ns)
  10179353.1 |##############################
  10457299.8 |####################
  10735246.4 |##########
  11013193.0 |
  11291139.6 |
  11569086.2 |##########
  11847032.8 |##########
  12124979.5 |
  12402926.1 |
  12680872.7 |
  12958819.3 |
  13236765.9 |
  13514712.6 |
  13792659.2 |
  14070605.8 |
  14348552.4 |
  14626499.0 |
  14904445.6 |
  15182392.3 |
  15460338.9 |########################################
  (2 below, 1 above range)

key_git_blob (n=15, range 246697.5-287666.9 ns)
  246697.5 |########################################
  248746.0 |#############
  250794.5 |
  252842.9 |
  254891.4 |#############
  256939.9 |
  258988.4 |#############
  261036.8 |##########################
  263085.3 |#############
  265133.8 |
  267182.2 |##########################
  269230.7 |#############
  271279.2 |
  273327.6 |
  275376.1 |
  277424.6 |
  279473.1 |
  281521.5 |
  283570.0 |
  285618.5 |
  (1 below, 2 above range)

key_sha256 (n=15, range 66594.0-80693.2 ns)
  66594.0 |########################################
  67298.9 |####################
  68003.9 |##########
  68708.9 |
  69413.8 |
  70118.8 |##########
  70823.7 |
  71528.7 |
  72233.7 |
  72938.6 |##########
  73643.6 |##########
  74348.6 |
  75053.5 |
  75758.5 |##########
  76463.5 |##########
  77168.4 |
  77873.4 |
  78578.3 |
  79283.3 |##########
  79988.3 |
  (1 below, 1 above range)

key_stat (n=15, range 16652.1-29010.8 ns)
  16652.1 |########################################
  17270.0 |########################################
  17887.9 |####################
  18505.9 |########################################
  19123.8 |
  19741.8 |
  20359.7 |####################
  20977.6 |
  21595.6 |
  22213.5 |
  22831.4 |####################
  23449.4 |
  24067.3 |####################
  24685.2 |
  25303.2 |
  25921.1 |
  26539.1 |
  27157.0 |########################################
  27774.9 |
  28392.9 |
  (1 below, 2 above range)

key_tree (n=15, range 1549174.3-2402026.2 ns)
  1549174.3 |####################
  1591816.9 |####################
  1634459.5 |
  1677102.1 |
  1719744.7 |
  1762387.3 |########################################
  1805029.9 |########################################
  1847672.5 |########################################
  1890315.1 |
  1932957.7 |
  1975600.2 |
  2018242.8 |####################
  2060885.4 |####################
  2103528.0 |
  2146170.6 |####################
  2188813.2 |####################
  2231455.8 |####################
  2274098.4 |
  2316741.0 |
  2359383.6 |
  (1 below, 1 above range)

parse (n=15, range 2291049.8-3762088.6 ns)
  2291049.8 |########################################
  2364601.7 |########################################
  2438153.6 |#############
  2511705.6 |#############
  2585257.5 |
  2658809.5 |
  2732361.4 |
  2805913.3 |
  2879465.3 |
  2953017.2 |
  3026569.2 |
  3100121.1 |
  3173673.0 |
  3247225.0 |#############
  3320776.9 |
  3394328.9 |#############
  3467880.8 |#############
  3541432.7 |#############
  3614984.7 |
  3688536.6 |
  (1 below, 2 above range)

read (n=15, range 115717.8-203470.2 ns)
  115717.8 |
  120105.5 |########################################
  124493.1 |########################################
  128880.7 |
  133268.3 |####################
  137655.9 |####################
  142043.6 |
  146431.2 |####################
  150818.8 |
  155206.4 |
  159594.0 |
  163981.7 |
  168369.3 |####################
  172756.9 |
  177144.5 |####################
  181532.1 |####################
  185919.8 |
  190307.4 |####################
  194695.0 |####################
  199082.6 |
  (2 below, 1 above range)

```

## Diagnostics

- **decode_json**: CV=20.2% (high variance, measurements may be unstable)
- **decode_json**: bridge=494.0% of algo (FFI overhead may distort results)
- **decode_postcard**: bridge=707.0% of algo (FFI overhead may distort results)
- **decode_toml**: bridge=114.2% of algo (FFI overhead may distort results)
- **key_git_blob**: bridge=1818.6% of algo (FFI overhead may distort results)
- **key_sha256**: bridge=4726.1% of algo (FFI overhead may distort results)
- **key_stat**: CV=22.2% (high variance, measurements may be unstable)
- **key_stat**: bridge=17297.6% of algo (FFI overhead may distort results)
- **key_tree**: bridge=400.0% of algo (FFI overhead may distort results)
- **parse**: CV=21.3% (high variance, measurements may be unstable)
- **parse**: bridge=142.2% of algo (FFI overhead may distort results)
- **read**: CV=22.3% (high variance, measurements may be unstable)
- **read**: bridge=2364.8% of algo (FFI overhead may distort results)
