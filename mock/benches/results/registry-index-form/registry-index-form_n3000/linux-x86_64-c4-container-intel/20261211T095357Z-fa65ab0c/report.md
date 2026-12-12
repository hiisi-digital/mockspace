# registry-index-form: what a kept form of the registry index costs, part by part

9 variants, 15 samples per variant.
Baseline: **parse**

## Highlights

Baseline for all deltas below: **parse**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### key_stat dominates: 399% faster than the next best (key_sha256)

key_stat (44.36 us) leads key_sha256 (221.24 us) by 399%, a clear separation rather than a photo finish. CV 55.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### key_stat beats baseline by 99% (significant)

key_stat is -7.66 ms (99%) faster than baseline parse, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### decode_toml is an outlier: 695.6x slower than the field

decode_toml (30.86 ms) is 695.6x the fastest (44.36 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### key_stat is fastest but the noisiest (CV 55.0%)

key_stat wins on median (44.36 us) yet has the highest variance (CV 55.0%), while decode_json is the steadiest (CV 6.0%, 3.04 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### decode_toml shows alternating (throttle bounce) (autocorr -0.63)

decode_toml's per-pass series has lag-1 autocorrelation -0.63, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 695.6x the fastest

Fastest key_stat (44.36 us) to slowest decode_toml (30.86 ms): 695.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### key_stat is inconsistent: worst-20% is 2.4x its best-20%

key_stat's best 20% of batches run at 40.52 us but its worst 20% at 95.27 us (2.4x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: key_stat** at 44357.9 ns median (-99.4% vs baseline)
- 7 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 695.60x (fastest 44357.9 ns, slowest 30855562.6 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-index-form: what a kept form of the registry index costs, part by part |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f02ab393c21a55 |
| Counter frequency | 2300391126 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| decode_json | 3081976ns | 3041012ns | 2921977ns | 3044238ns | 3355189ns | -63.73% |
| decode_postcard | 1767501ns | 1758597ns | 1628217ns | 1748177ns | 1964755ns | -79.20% |
| decode_toml | 32832227ns | 30858699ns | 30079613ns | 31215233ns | 40435824ns | +286.43% |
| key_git_blob | 890380ns | 777495ns | 750234ns | 780753ns | 1359410ns | -89.52% |
| key_sha256 | 226765ns | 223350ns | 207936ns | 224267ns | 253087ns | -97.33% |
| key_stat | 57261ns | 47741ns | 42028ns | 49047ns | 97133ns | -99.33% |
| key_tree | 1918499ns | 1756793ns | 1517906ns | 1776433ns | 2745288ns | -77.42% |
| parse | 8496386ns | 7716869ns | 7409760ns | 7691136ns | 11998762ns | base |
| read | 447190ns | 429740ns | 409439ns | 445359ns | 490434ns | -94.74% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| decode_json | 3076360ns | 2916412ns | 3347814ns | -63.77% | 0.001 |
| decode_postcard | 1762565ns | 1626422ns | 1961676ns | -79.24% | 0.002 |
| decode_toml | 32824942ns | 30076144ns | 40430201ns | +286.58% | 0.000 |
| key_git_blob | 886186ns | 748007ns | 1353820ns | -89.56% | 0.003 |
| key_sha256 | 222886ns | 205512ns | 250679ns | -97.38% | 0.013 |
| key_stat | 54492ns | 40524ns | 95266ns | -99.36% | 0.055 |
| key_tree | 1914829ns | 1513952ns | 2739595ns | -77.45% | 0.002 |
| parse | 8491123ns | 7407160ns | 11994073ns | base | 0.000 |
| read | 439380ns | 404490ns | 474945ns | -94.83% | 0.007 |

## Performance model

- Peak throughput: **0.074 Gops/s** (key_stat; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| decode_json | 0.001 | 1.3% |
| decode_postcard | 0.002 | 2.3% |
| decode_toml | 0.000 | 0.1% |
| key_git_blob | 0.004 | 5.3% |
| key_sha256 | 0.014 | 18.3% |
| key_stat | 0.068 | 91.4% |
| key_tree | 0.002 | 2.3% |
| parse | 0.000 | 0.5% |
| read | 0.007 | 9.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| decode_json | 3081976ns | 3081976ns | -63.73% |
| decode_postcard | 1767501ns | 1767501ns | -79.20% |
| decode_toml | 32832227ns | 32832227ns | +286.43% |
| key_git_blob | 890380ns | 890380ns | -89.52% |
| key_sha256 | 226765ns | 226765ns | -97.33% |
| key_stat | 57261ns | 57261ns | -99.33% |
| key_tree | 1918499ns | 1918499ns | -77.42% |
| parse | 8496386ns | 8496386ns | base |
| read | 447190ns | 447190ns | -94.74% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| parse | 7709404ns | base | --- | [7459076, 7882755] | --- | --- | --- | --- |
| decode_json | 3036229ns | -4599687.6ns (-59.7%) | [-4801064, -4398960]ns | [2969287, 3128369] | YES | 0.0001 | 0.0001 | 0 |
| decode_postcard | 1743946ns | -5976735.9ns (-77.5%) | [-6060575, -5805565]ns | [1634806, 1771071] | YES | 0.0001 | 0.0001 | 0 |
| decode_toml | 30855563ns | +23272676.9ns (+301.9%) | [+22976417, +24445442]ns | [30237031, 32328197] | YES | 0.0001 | 0.0001 | 0 |
| key_git_blob | 771424ns | -6863667.9ns (-89.0%) | [-7017950, -6713562]ns | [759400, 850905] | YES | 0.0001 | 0.0001 | 0 |
| key_sha256 | 221241ns | -7501065.0ns (-97.3%) | [-7654406, -7374910]ns | [208339, 228350] | YES | 0.0001 | 0.0001 | 0 |
| key_stat | 44358ns | -7659803.9ns (-99.4%) | [-7830361, -7540549]ns | [41584, 46043] | YES | 0.0001 | 0.0001 | 0 |
| key_tree | 1754568ns | -5912916.3ns (-76.7%) | [-6195632, -5231656]ns | [1539665, 1991152] | YES | 0.0001 | 0.0001 | 0 |
| read | 426239ns | -7250858.7ns (-94.1%) | [-7346719, -7162020]ns | [417060, 460889] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | parse | decode_json | decode_postcard | decode_toml | key_git_blob | key_sha256 | key_stat | key_tree | read |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 7459076ns | -59.8% | -78.1% | +305.4% | -89.8% | -97.0% | -99.4% | -73.3% | -93.8% |
| 1 | 2 | 7882755ns | -62.3% | -77.5% | +310.1% | -90.4% | -97.1% | -99.4% | -80.5% | -94.2% |
| 1 | 3 | 7635916ns | -59.0% | -77.0% | +303.0% | -88.9% | -97.3% | -99.4% | -76.5% | -94.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| decode_json | -0.282 | moderate- |
| decode_postcard | -0.229 | moderate- |
| decode_toml | -0.626 | HIGH- (thermal bounce) |
| key_git_blob | -0.166 | ok |
| key_sha256 | -0.363 | moderate- |
| key_stat | -0.013 | ok |
| key_tree | -0.541 | HIGH- (thermal bounce) |
| parse | -0.552 | HIGH- (thermal bounce) |
| read | -0.172 | ok |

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
| decode_json | 14671553.7ns | 3076360.1ns | 476.9% | HIGH |
| decode_postcard | 12886910.6ns | 1762565.3ns | 731.1% | HIGH |
| decode_toml | 38873908.2ns | 32824941.7ns | 118.4% | HIGH |
| key_git_blob | 12032693.5ns | 886185.8ns | 1357.8% | HIGH |
| key_sha256 | 9620346.6ns | 222885.9ns | 4316.3% | HIGH |
| key_stat | 9652516.0ns | 54492.4ns | 17713.5% | HIGH |
| key_tree | 13266900.0ns | 1914829.2ns | 692.9% | HIGH |
| parse | 12056347.8ns | 8491122.6ns | 142.0% | HIGH |
| read | 10190007.3ns | 439380.2ns | 2319.2% | HIGH |

## Distribution (algo ns)

```
decode_json (n=15, range 2916412.5-3347814.3 ns)
  2916412.5 |#############
  2937982.6 |
  2959552.7 |##########################
  2981122.7 |#############
  3002692.8 |#############
  3024262.9 |#############
  3045833.0 |##########################
  3067403.1 |
  3088973.2 |
  3110543.3 |########################################
  3132113.4 |
  3153683.5 |
  3175253.6 |
  3196823.7 |
  3218393.8 |
  3239963.8 |#############
  3261533.9 |
  3283104.0 |
  3304674.1 |
  3326244.2 |
  (2 below, 1 above range)

decode_postcard (n=15, range 1626422.1-1961676.3 ns)
  1626422.1 |####################
  1643184.8 |
  1659947.5 |####################
  1676710.2 |
  1693472.9 |
  1710235.7 |####################
  1726998.4 |########################################
  1743761.1 |########################################
  1760523.8 |########################################
  1777286.5 |
  1794049.2 |####################
  1810811.9 |
  1827574.6 |####################
  1844337.4 |
  1861100.1 |
  1877862.8 |
  1894625.5 |
  1911388.2 |
  1928150.9 |
  1944913.6 |
  (2 below, 2 above range)

decode_toml (n=15, range 30076143.6-40430200.5 ns)
  30076143.6 |######
  30593846.4 |########################################
  31111549.3 |
  31629252.1 |#############
  32146955.0 |######
  32664657.8 |######
  33182360.7 |
  33700063.5 |
  34217766.4 |
  34735469.2 |
  35253172.0 |######
  35770874.9 |
  36288577.7 |
  36806280.6 |
  37323983.4 |
  37841686.3 |
  38359389.1 |
  38877092.0 |
  39394794.8 |
  39912497.7 |
  (2 below, 1 above range)

key_git_blob (n=15, range 748007.1-1353819.9 ns)
  748007.1 |########################################
  778297.8 |#####
  808588.4 |
  838879.1 |##########
  869169.7 |
  899460.3 |
  929751.0 |
  960041.6 |
  990332.3 |
  1020622.9 |#####
  1050913.5 |
  1081204.2 |
  1111494.8 |
  1141785.5 |
  1172076.1 |
  1202366.7 |
  1232657.4 |
  1262948.0 |
  1293238.7 |
  1323529.3 |
  (2 below, 1 above range)

key_sha256 (n=15, range 205511.6-250679.3 ns)
  205511.6 |########################################
  207770.0 |########################################
  210028.4 |
  212286.8 |
  214545.2 |
  216803.5 |
  219061.9 |########################################
  221320.3 |########################################
  223578.7 |
  225837.1 |
  228095.5 |####################
  230353.8 |
  232612.2 |
  234870.6 |####################
  237129.0 |
  239387.4 |####################
  241645.7 |
  243904.1 |####################
  246162.5 |
  248420.9 |
  (2 below, 1 above range)

key_stat (n=15, range 40524.1-95265.6 ns)
  40524.1 |########################################
  43261.2 |################
  45998.3 |################
  48735.4 |########
  51472.4 |########
  54209.5 |########
  56946.6 |
  59683.7 |
  62420.7 |
  65157.8 |
  67894.9 |
  70632.0 |
  73369.0 |
  76106.1 |
  78843.2 |
  81580.3 |
  84317.3 |
  87054.4 |
  89791.5 |
  92528.6 |
  (1 below, 2 above range)

key_tree (n=15, range 1513952.4-2739594.6 ns)
  1513952.4 |##########
  1575234.5 |########################################
  1636516.6 |
  1697798.8 |##########
  1759080.9 |##########
  1820363.0 |
  1881645.1 |##########
  1942927.2 |##########
  2004209.3 |
  2065491.4 |
  2126773.5 |##########
  2188055.6 |
  2249337.7 |
  2310619.8 |
  2371901.9 |
  2433184.0 |##########
  2494466.1 |##########
  2555748.2 |
  2617030.4 |
  2678312.5 |
  (2 below, 1 above range)

parse (n=15, range 7407159.7-11994073.0 ns)
  7407159.7 |########################################
  7636505.3 |##########################
  7865851.0 |####################
  8095196.7 |
  8324542.3 |
  8553888.0 |
  8783233.7 |
  9012579.3 |
  9241925.0 |
  9471270.7 |
  9700616.3 |
  9929962.0 |
  10159307.7 |
  10388653.3 |
  10617999.0 |
  10847344.7 |
  11076690.3 |
  11306036.0 |
  11535381.7 |
  11764727.3 |
  (1 below, 1 above range)

read (n=15, range 404490.4-474944.6 ns)
  404490.4 |
  408013.1 |
  411535.8 |########################################
  415058.5 |########################################
  418581.2 |########################################
  422103.9 |
  425626.6 |####################
  429149.3 |
  432672.1 |
  436194.8 |
  439717.5 |
  443240.2 |
  446762.9 |
  450285.6 |
  453808.3 |
  457331.0 |########################################
  460853.8 |####################
  464376.5 |
  467899.2 |########################################
  471421.9 |####################
  (1 below, 1 above range)

```

## Diagnostics

- **decode_json**: bridge=469.1% of algo (FFI overhead may distort results)
- **decode_postcard**: bridge=738.0% of algo (FFI overhead may distort results)
- **decode_toml**: bridge=116.7% of algo (FFI overhead may distort results)
- **key_git_blob**: CV=39.8% (high variance, measurements may be unstable)
- **key_git_blob**: bridge=1469.0% of algo (FFI overhead may distort results)
- **key_sha256**: bridge=4370.3% of algo (FFI overhead may distort results)
- **key_stat**: CV=44.8% (high variance, measurements may be unstable)
- **key_stat**: bridge=21770.8% of algo (FFI overhead may distort results)
- **key_tree**: CV=25.0% (high variance, measurements may be unstable)
- **key_tree**: bridge=733.6% of algo (FFI overhead may distort results)
- **parse**: CV=36.5% (high variance, measurements may be unstable)
- **parse**: bridge=148.7% of algo (FFI overhead may distort results)
- **read**: bridge=2385.0% of algo (FFI overhead may distort results)
