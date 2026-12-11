# registry-index-form: what a kept form of the registry index costs, part by part

9 variants, 15 samples per variant.
Baseline: **parse**

## Highlights

Baseline for all deltas below: **parse**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### key_stat dominates: 98% faster than the next best (key_sha256)

key_stat (3.23 us) leads key_sha256 (6.40 us) by 98%, a clear separation rather than a photo finish. CV 59.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### key_stat beats baseline by 98% (significant)

key_stat is -204.14 us (98%) faster than baseline parse, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### key_tree is an outlier: 578.9x slower than the field

key_tree (1.87 ms) is 578.9x the fastest (3.23 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### key_stat is fastest but the noisiest (CV 59.7%)

key_stat wins on median (3.23 us) yet has the highest variance (CV 59.7%), while key_sha256 is the steadiest (CV 0.5%, 6.40 us).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### key_sha256 shows alternating (throttle bounce) (autocorr -0.66)

key_sha256's per-pass series has lag-1 autocorrelation -0.66, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 578.9x the fastest

Fastest key_stat (3.23 us) to slowest key_tree (1.87 ms): 578.9x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### key_stat is inconsistent: worst-20% is 3.4x its best-20%

key_stat's best 20% of batches run at 2.22 us but its worst 20% at 7.47 us (3.4x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: key_stat** at 3230.0 ns median (-98.4% vs baseline)
- 6 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 578.94x (fastest 3230.0 ns, slowest 1869970.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-index-form: what a kept form of the registry index costs, part by part |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f02a5ebb0de8bd |
| Counter frequency | 2300391126 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| decode_json | 83950ns | 73534ns | 69243ns | 78135ns | 116102ns | -67.86% |
| decode_postcard | 51077ns | 44372ns | 40612ns | 49724ns | 65601ns | -80.45% |
| decode_toml | 1195909ns | 1098413ns | 1042814ns | 1137740ns | 1523510ns | +357.85% |
| key_git_blob | 48825ns | 46006ns | 34494ns | 47570ns | 66922ns | -81.31% |
| key_sha256 | 8040ns | 6777ns | 6620ns | 6788ns | 13213ns | -96.92% |
| key_stat | 6059ns | 4599ns | 2650ns | 5682ns | 10599ns | -97.68% |
| key_tree | 1860711ns | 1871738ns | 1593350ns | 1808865ns | 2283609ns | +612.37% |
| parse | 261198ns | 208146ns | 189522ns | 242294ns | 389587ns | base |
| read | 27595ns | 27508ns | 24604ns | 27024ns | 32299ns | -89.44% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| decode_json | 81794ns | 68909ns | 113374ns | -68.42% | 0.001 |
| decode_postcard | 49812ns | 40281ns | 62387ns | -80.77% | 0.002 |
| decode_toml | 1193511ns | 1041731ns | 1518380ns | +360.83% | 0.000 |
| key_git_blob | 45183ns | 32360ns | 61055ns | -82.55% | 0.002 |
| key_sha256 | 6418ns | 6380ns | 6472ns | -97.52% | 0.016 |
| key_stat | 4061ns | 2217ns | 7470ns | -98.43% | 0.025 |
| key_tree | 1856913ns | 1588545ns | 2281108ns | +616.98% | 0.000 |
| parse | 258991ns | 188937ns | 387964ns | base | 0.000 |
| read | 26035ns | 24301ns | 28322ns | -89.95% | 0.004 |

## Performance model

- Peak throughput: **0.045 Gops/s** (key_stat; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| decode_json | 0.001 | 3.1% |
| decode_postcard | 0.002 | 5.1% |
| decode_toml | 0.000 | 0.2% |
| key_git_blob | 0.002 | 5.1% |
| key_sha256 | 0.016 | 34.6% |
| key_stat | 0.031 | 68.6% |
| key_tree | 0.000 | 0.1% |
| parse | 0.000 | 1.1% |
| read | 0.004 | 8.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| decode_json | 83950ns | 83950ns | -67.86% |
| decode_postcard | 51077ns | 51077ns | -80.45% |
| decode_toml | 1195909ns | 1195909ns | +357.85% |
| key_git_blob | 48825ns | 48825ns | -81.31% |
| key_sha256 | 8040ns | 8040ns | -96.92% |
| key_stat | 6059ns | 6059ns | -97.68% |
| key_tree | 1860711ns | 1860711ns | +612.37% |
| parse | 261198ns | 261198ns | base |
| read | 27595ns | 27595ns | -89.44% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| parse | 207380ns | base | --- | [197652, 338444] | --- | --- | --- | --- |
| decode_json | 72220ns | -133152.2ns (-64.2%) | [-253797, -120286]ns | [69972, 74227] | YES | 0.0001 | 0.0001 | 0 |
| decode_postcard | 43225ns | -155191.4ns (-74.8%) | [-291119, -145327]ns | [41862, 61916] | YES | 0.0001 | 0.0001 | 0 |
| decode_toml | 1094978ns | +880128.6ns (+424.4%) | [+847254, +1079352]ns | [1082198, 1101574] | YES | 0.0001 | 0.0001 | 0 |
| key_git_blob | 43327ns | -169761.9ns (-81.9%) | [-275560, -148848]ns | [37618, 49384] | YES | 0.0001 | 0.0001 | 0 |
| key_sha256 | 6404ns | -200975.0ns (-96.9%) | [-327172, -191254]ns | [6398, 6416] | YES | 0.0001 | 0.0001 | 0 |
| key_stat | 3230ns | -204140.8ns (-98.4%) | [-329442, -190013]ns | [2545, 6991] | YES | 0.0001 | 0.0001 | 0 |
| key_tree | 1869971ns | +1531526.6ns (+738.5%) | [+1438425, +1766707]ns | [1711326, 1870827] | YES | 0.0001 | 0.0001 | 0 |
| read | 25852ns | -180224.0ns (-86.9%) | [-299210, -173063]ns | [25228, 26325] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | parse | decode_json | decode_postcard | decode_toml | key_git_blob | key_sha256 | key_stat | key_tree | read |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 338444ns | -79.3% | -87.6% | +223.5% | -87.2% | -98.1% | -99.2% | +452.5% | -92.2% |
| 1 | 2 | 197652ns | -64.1% | -78.5% | +457.3% | -75.0% | -96.8% | -96.5% | +846.5% | -87.2% |
| 1 | 3 | 205441ns | -63.9% | -69.9% | +426.8% | -81.7% | -96.9% | -98.4% | +733.0% | -87.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| decode_json | -0.056 | ok |
| decode_postcard | -0.152 | ok |
| decode_toml | -0.386 | moderate- |
| key_git_blob | -0.510 | HIGH- (thermal bounce) |
| key_sha256 | -0.659 | HIGH- (thermal bounce) |
| key_stat | -0.654 | HIGH- (thermal bounce) |
| key_tree | -0.169 | ok |
| parse | -0.196 | ok |
| read | -0.655 | HIGH- (thermal bounce) |

**Consistency summary:**

- **decode_json**: won 3/3, lost 0/3
- **decode_postcard**: won 3/3, lost 0/3
- **decode_toml**: won 0/3, lost 3/3
- **key_git_blob**: won 3/3, lost 0/3
- **key_sha256**: won 3/3, lost 0/3
- **key_stat**: won 3/3, lost 0/3
- **key_tree**: won 0/3, lost 3/3
- **read**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| decode_json | 729042.2ns | 81794.1ns | 891.3% | HIGH |
| decode_postcard | 702376.6ns | 49811.8ns | 1410.1% | HIGH |
| decode_toml | 1591448.2ns | 1193511.4ns | 133.3% | HIGH |
| key_git_blob | 2757850.9ns | 45183.4ns | 6103.7% | HIGH |
| key_sha256 | 551563.0ns | 6417.6ns | 8594.6% | HIGH |
| key_stat | 785859.3ns | 4061.0ns | 19351.5% | HIGH |
| key_tree | 4768056.7ns | 1856913.0ns | 256.8% | HIGH |
| parse | 931721.4ns | 258991.1ns | 359.8% | HIGH |
| read | 544442.3ns | 26035.4ns | 2091.2% | HIGH |

## Distribution (algo ns)

```
decode_json (n=15, range 68908.7-113374.3 ns)
  68908.7 |########################################
  71132.0 |######
  73355.3 |#############
  75578.5 |
  77801.8 |######
  80025.1 |
  82248.4 |
  84471.7 |
  86694.9 |
  88918.2 |
  91141.5 |
  93364.8 |
  95588.1 |
  97811.3 |######
  100034.6 |
  102257.9 |
  104481.2 |
  106704.5 |######
  108927.7 |
  111151.0 |######
  (1 below, 1 above range)

decode_postcard (n=15, range 40281.0-62386.7 ns)
  40281.0 |########################################
  41386.3 |########################################
  42491.5 |#############
  43596.8 |#############
  44702.1 |
  45807.4 |
  46912.7 |
  48018.0 |
  49123.3 |
  50228.6 |
  51333.9 |
  52439.1 |
  53544.4 |
  54649.7 |
  55755.0 |
  56860.3 |
  57965.6 |
  59070.9 |
  60176.2 |##########################
  61281.4 |########################################
  (1 below, 1 above range)

decode_toml (n=15, range 1041730.8-1518379.6 ns)
  1041730.8 |########################################
  1065563.2 |##########################
  1089395.7 |##########################
  1113228.1 |
  1137060.6 |
  1160893.0 |
  1184725.4 |#############
  1208557.9 |
  1232390.3 |
  1256222.8 |#############
  1280055.2 |#############
  1303887.6 |
  1327720.1 |
  1351552.5 |
  1375385.0 |
  1399217.4 |
  1423049.8 |#############
  1446882.3 |
  1470714.7 |
  1494547.2 |
  (2 below, 2 above range)

key_git_blob (n=15, range 32359.7-61055.2 ns)
  32359.7 |########################################
  33794.4 |
  35229.2 |####################
  36664.0 |####################
  38098.8 |
  39533.5 |####################
  40968.3 |
  42403.1 |########################################
  43837.9 |
  45272.6 |
  46707.4 |####################
  48142.2 |########################################
  49577.0 |####################
  51011.7 |
  52446.5 |####################
  53881.3 |
  55316.1 |
  56750.8 |####################
  58185.6 |
  59620.4 |
  (1 below, 1 above range)

key_sha256 (n=15, range 6380.1-6471.9 ns)
   6380.1 |#############
   6384.7 |
   6389.3 |#############
   6393.9 |########################################
   6398.5 |#############
   6403.0 |#############
   6407.6 |
   6412.2 |##########################
   6416.8 |
   6421.4 |#############
   6426.0 |
   6430.6 |
   6435.2 |
   6439.7 |
   6444.3 |
   6448.9 |
   6453.5 |
   6458.1 |#############
   6462.7 |#############
   6467.3 |
  (1 below, 2 above range)

key_stat (n=15, range 2216.8-7469.8 ns)
   2216.8 |
   2479.5 |#############
   2742.1 |########################################
   3004.8 |########################################
   3267.4 |
   3530.1 |#############
   3792.7 |
   4055.4 |#############
   4318.0 |
   4580.7 |
   4843.3 |
   5105.9 |
   5368.6 |
   5631.2 |
   5893.9 |#############
   6156.5 |
   6419.2 |
   6681.8 |
   6944.5 |#############
   7207.1 |
  (2 below, 2 above range)

key_tree (n=15, range 1588545.1-2281107.9 ns)
  1588545.1 |
  1623173.2 |########################################
  1657801.4 |#############
  1692429.5 |#############
  1727057.6 |
  1761685.8 |
  1796313.9 |
  1830942.1 |
  1865570.2 |##########################
  1900198.3 |#############
  1934826.5 |#############
  1969454.6 |#############
  2004082.8 |
  2038710.9 |
  2073339.0 |
  2107967.2 |
  2142595.3 |
  2177223.5 |#############
  2211851.6 |
  2246479.8 |
  (2 below, 2 above range)

parse (n=15, range 188936.7-387964.2 ns)
  188936.7 |########################################
  198888.0 |########################################
  208839.4 |
  218790.8 |
  228742.2 |
  238693.6 |
  248644.9 |
  258596.3 |
  268547.7 |
  278499.1 |##########
  288450.5 |
  298401.8 |
  308353.2 |
  318304.6 |##########
  328256.0 |##########
  338207.3 |##########
  348158.7 |
  358110.1 |
  368061.5 |
  378012.9 |
  (1 below, 2 above range)

read (n=15, range 24300.9-28322.4 ns)
  24300.9 |####################
  24502.0 |########################################
  24703.1 |
  24904.2 |
  25105.2 |########################################
  25306.3 |
  25507.4 |
  25708.4 |####################
  25909.5 |
  26110.6 |####################
  26311.7 |####################
  26512.7 |
  26713.8 |
  26914.9 |
  27116.0 |########################################
  27317.0 |
  27518.1 |####################
  27719.2 |
  27920.3 |####################
  28121.3 |
  (2 below, 1 above range)

```

## Diagnostics

- **decode_json**: CV=21.3% (high variance, measurements may be unstable)
- **decode_json**: bridge=929.6% of algo (FFI overhead may distort results)
- **decode_postcard**: bridge=1418.8% of algo (FFI overhead may distort results)
- **decode_toml**: bridge=133.4% of algo (FFI overhead may distort results)
- **key_git_blob**: CV=23.4% (high variance, measurements may be unstable)
- **key_git_blob**: bridge=6514.1% of algo (FFI overhead may distort results)
- **key_sha256**: bridge=8500.7% of algo (FFI overhead may distort results)
- **key_stat**: CV=47.5% (high variance, measurements may be unstable)
- **key_stat**: worst_20/best_20 = 3.4x (possible bimodal distribution)
- **key_stat**: bridge=24320.1% of algo (FFI overhead may distort results)
- **key_tree**: bridge=230.0% of algo (FFI overhead may distort results)
- **parse**: CV=31.5% (high variance, measurements may be unstable)
- **parse**: bridge=392.4% of algo (FFI overhead may distort results)
- **read**: bridge=2060.1% of algo (FFI overhead may distort results)
