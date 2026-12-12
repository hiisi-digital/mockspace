# registry-cold: the registry check from nothing and through a warm index

16 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_close dominates: 116% faster than the next best (cold_part_read)

cold_part_close (14.80 us) leads cold_part_read (31.95 us) by 116%, a clear separation rather than a photo finish. CV 27.6%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_close beats baseline by 99% (significant)

cold_part_close is -1.39 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 3849.5x slower than the field

ref_check (56.97 ms) is 3849.5x the fastest (14.80 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_warm_open shows alternating (throttle bounce) (autocorr -0.67)

index_warm_open's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_close, cold_part_read, cold_part_view, index_open, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, index_warm_rollover, index_warm_churned, registry_check, registry_index_warm, index_cold} vs {ref_index_warm, ref_check} (2238% apart)

The field splits into a fast tier {cold_part_close, cold_part_read, cold_part_view, index_open, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, index_warm_rollover, index_warm_churned, registry_check, registry_index_warm, index_cold} and a slow tier {ref_index_warm, ref_check} with a 2238% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3849.5x the fastest

Fastest cold_part_close (14.80 us) to slowest ref_check (56.97 ms): 3849.5x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_warm_churned is inconsistent: worst-20% is 9.3x its best-20%

index_warm_churned's best 20% of batches run at 1.26 ms but its worst 20% at 11.69 ms (9.3x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_close** at 14799.6 ns median (-98.9% vs baseline)
- 9 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 3849.53x (fastest 14799.6 ns, slowest 56971559.2 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f03772fc73003b |
| Counter frequency | 2300215174 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 480137ns | 443904ns | 427929ns | 458954ns | 595892ns | -73.98% |
| cold_part_close | 19404ns | 15263ns | 14377ns | 18593ns | 26862ns | -98.95% |
| cold_part_config | 311408ns | 269706ns | 246140ns | 298913ns | 414161ns | -83.13% |
| cold_part_gather | 258238ns | 252628ns | 231071ns | 252055ns | 303953ns | -86.01% |
| cold_part_parse | 213818ns | 217019ns | 197707ns | 213156ns | 231915ns | -88.41% |
| cold_part_read | 35248ns | 33791ns | 26752ns | 33510ns | 48954ns | -98.09% |
| cold_part_view | 85787ns | 81906ns | 78099ns | 83705ns | 99723ns | -95.35% |
| index_cold | 2110774ns | 2071471ns | 1406934ns | 1958762ns | 3270654ns | +14.38% |
| index_open | 89288ns | 84924ns | 74740ns | 86696ns | 111611ns | -95.16% |
| index_warm_churned | 3434198ns | 1337185ns | 1266720ns | 1405043ns | 11689140ns | +86.10% |
| index_warm_open | 1239599ns | 1139634ns | 1094380ns | 1144717ns | 1669461ns | -32.83% |
| index_warm_rollover | 1896910ns | 1284885ns | 1236305ns | 1464789ns | 3853876ns | +2.79% |
| ref_check | 107598311ns | 56975178ns | 51248254ns | 58760534ns | 310461699ns | +5730.65% |
| ref_index_warm | 48145061ns | 48412185ns | 39761714ns | 47944173ns | 57131070ns | +2508.94% |
| registry_check | 1845390ns | 1418054ns | 1294984ns | 1656059ns | 2963791ns | base |
| registry_index_warm | 2438341ns | 1878232ns | 1217635ns | 1697022ns | 5883006ns | +32.13% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 477564ns | 424656ns | 592728ns | -74.09% | 0.000 |
| cold_part_close | 17421ns | 14060ns | 23511ns | -99.05% | 0.006 |
| cold_part_config | 309835ns | 245918ns | 410751ns | -83.19% | 0.000 |
| cold_part_gather | 256202ns | 230361ns | 301235ns | -86.10% | 0.000 |
| cold_part_parse | 212362ns | 196708ns | 231517ns | -88.48% | 0.000 |
| cold_part_read | 33805ns | 26581ns | 46548ns | -98.17% | 0.003 |
| cold_part_view | 83091ns | 76587ns | 95755ns | -95.49% | 0.001 |
| index_cold | 2108997ns | 1406092ns | 3268310ns | +14.42% | 0.000 |
| index_open | 87863ns | 74032ns | 109374ns | -95.23% | 0.001 |
| index_warm_churned | 3429356ns | 1262481ns | 11685528ns | +86.06% | 0.000 |
| index_warm_open | 1238162ns | 1093637ns | 1668176ns | -32.82% | 0.000 |
| index_warm_rollover | 1894993ns | 1235384ns | 3850472ns | +2.81% | 0.000 |
| ref_check | 107593766ns | 51243068ns | 310457385ns | +5737.50% | 0.000 |
| ref_index_warm | 48141290ns | 39757740ns | 57127728ns | +2511.91% | 0.000 |
| registry_check | 1843147ns | 1292863ns | 2962193ns | base | 0.000 |
| registry_index_warm | 2436259ns | 1215853ns | 5880376ns | +32.18% | 0.000 |

## Performance model

- Peak throughput: **0.007 Gops/s** (cold_part_close; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 3.2% |
| cold_part_close | 0.007 | 95.0% |
| cold_part_config | 0.000 | 5.2% |
| cold_part_gather | 0.000 | 5.6% |
| cold_part_parse | 0.000 | 6.5% |
| cold_part_read | 0.003 | 44.0% |
| cold_part_view | 0.001 | 17.6% |
| index_cold | 0.000 | 0.7% |
| index_open | 0.001 | 16.9% |
| index_warm_churned | 0.000 | 1.1% |
| index_warm_open | 0.000 | 1.2% |
| index_warm_rollover | 0.000 | 1.1% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 1.0% |
| registry_index_warm | 0.000 | 0.7% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 480137ns | 480137ns | -73.98% |
| cold_part_close | 19404ns | 19404ns | -98.95% |
| cold_part_config | 311408ns | 311408ns | -83.13% |
| cold_part_gather | 258238ns | 258238ns | -86.01% |
| cold_part_parse | 213818ns | 213818ns | -88.41% |
| cold_part_read | 35248ns | 35248ns | -98.09% |
| cold_part_view | 85787ns | 85787ns | -95.35% |
| index_cold | 2110774ns | 2110774ns | +14.38% |
| index_open | 89288ns | 89288ns | -95.16% |
| index_warm_churned | 3434198ns | 3434198ns | +86.10% |
| index_warm_open | 1239599ns | 1239599ns | -32.83% |
| index_warm_rollover | 1896910ns | 1896910ns | +2.79% |
| ref_check | 107598311ns | 107598311ns | +5730.65% |
| ref_index_warm | 48145061ns | 48145061ns | +2508.94% |
| registry_check | 1845390ns | 1845390ns | base |
| registry_index_warm | 2438341ns | 2438341ns | +32.13% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1409190ns | base | --- | [1348128, 2021687] | --- | --- | --- | --- |
| cold_part_check | 443269ns | -951328.4ns (-67.5%) | [-1534061, -910611]ns | [435386, 517478] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 14800ns | -1394849.4ns (-99.0%) | [-2011441, -1334367]ns | [14340, 22829] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 269417ns | -1122325.8ns (-79.6%) | [-1761737, -963373]ns | [252900, 396886] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 250383ns | -1172000.0ns (-83.2%) | [-1752423, -1090294]ns | [244063, 263897] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 214814ns | -1210658.0ns (-85.9%) | [-1820962, -1147437]ns | [200725, 216781] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 31946ns | -1377243.4ns (-97.7%) | [-1995077, -1326111]ns | [26950, 39192] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 80048ns | -1332477.2ns (-94.6%) | [-1941639, -1259975]ns | [79319, 83597] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 2070140ns | no significant difference | [-46224, +788363]ns | [1421270, 2197552] | no | 0.1481 | 0.1185 | 0 |
| index_open | 82969ns | -1299583.6ns (-92.2%) | [-1920045, -1275907]ns | [76678, 98851] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 1333808ns | no significant difference | [-296312, +107174]ns | [1297121, 1701648] | no | 1.0000 | 1.0000 | 0 |
| index_warm_open | 1136203ns | -238108.5ns (-16.9%) | [-834564, -185845]ns | [1117376, 1225321] | YES | 0.0013 | 0.0010 | 0 |
| index_warm_rollover | 1283693ns | no significant difference | [-125006, +64740]ns | [1256545, 2099009] | no | 0.3482 | 0.3018 | 0 |
| ref_check | 56971559ns | +55616074.9ns (+3946.7%) | [+53258625, +59098231]ns | [53309975, 112422428] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 48408161ns | +46386474.1ns (+3291.7%) | [+40221933, +51658014]ns | [42233637, 53655974] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 1876656ns | no significant difference | [-180996, +739604]ns | [1320344, 1899590] | no | 1.0000 | 1.0000 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_warm_churned | index_warm_open | index_warm_rollover | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 1409190ns | -68.4% | -99.0% | -82.1% | -82.7% | -85.7% | -98.1% | -94.4% | +55.9% | -93.0% | -6.7% | -20.7% | -9.2% | +3942.9% | +3098.0% | +33.2% |
| 1 | 2 | 2021687ns | -74.4% | -98.9% | -87.1% | -87.6% | -90.1% | -98.1% | -96.0% | +6.5% | -95.3% | -15.8% | -39.4% | +3.8% | +5460.8% | +2554.0% | -6.0% |
| 1 | 3 | 1348128ns | -67.7% | -98.9% | -70.6% | -80.4% | -83.9% | -97.9% | -93.8% | +5.4% | -94.3% | -3.8% | -17.0% | -6.8% | +3854.4% | +3032.8% | -2.1% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.659 | HIGH- (thermal bounce) |
| cold_part_close | -0.665 | HIGH- (thermal bounce) |
| cold_part_config | -0.142 | ok |
| cold_part_gather | -0.028 | ok |
| cold_part_parse | -0.207 | moderate- |
| cold_part_read | -0.653 | HIGH- (thermal bounce) |
| cold_part_view | -0.084 | ok |
| index_cold | -0.138 | ok |
| index_open | -0.069 | ok |
| index_warm_churned | -0.666 | HIGH- (thermal bounce) |
| index_warm_open | -0.667 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.666 | HIGH- (thermal bounce) |
| ref_check | -0.665 | HIGH- (thermal bounce) |
| ref_index_warm | -0.629 | HIGH- (thermal bounce) |
| registry_check | -0.662 | HIGH- (thermal bounce) |
| registry_index_warm | -0.187 | ok |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 0/3, lost 3/3
- **index_open**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 1584733.8ns | 477563.5ns | 331.8% | HIGH |
| cold_part_close | 987185.7ns | 17421.4ns | 5666.5% | HIGH |
| cold_part_config | 32107.5ns | 309834.7ns | 10.4% | HIGH |
| cold_part_gather | 652644.4ns | 256201.9ns | 254.7% | HIGH |
| cold_part_parse | 438180.3ns | 212361.6ns | 206.3% | HIGH |
| cold_part_read | 304976.3ns | 33805.1ns | 902.2% | HIGH |
| cold_part_view | 5109288.7ns | 83091.1ns | 6149.0% | HIGH |
| index_cold | 3641626.2ns | 2108997.0ns | 172.7% | HIGH |
| index_open | 2716124.4ns | 87863.0ns | 3091.3% | HIGH |
| index_warm_churned | 64271587.2ns | 3429356.5ns | 1874.2% | HIGH |
| index_warm_open | 1923192.7ns | 1238162.4ns | 155.3% | HIGH |
| index_warm_rollover | 4861201.5ns | 1894992.9ns | 256.5% | HIGH |
| ref_check | 1378.2ns | 107593766.0ns | 0.0% |  |
| ref_index_warm | 46575939.7ns | 48141289.9ns | 96.7% | HIGH |
| registry_check | 613.8ns | 1843146.7ns | 0.0% |  |
| registry_index_warm | 2274705.5ns | 2436259.2ns | 93.4% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 424656.0-592728.1 ns)
  424656.0 |####################
  433059.6 |########################################
  441463.2 |####################
  449866.8 |##########
  458270.4 |
  466674.0 |
  475077.6 |
  483481.2 |
  491884.8 |##########
  500288.4 |
  508692.0 |
  517095.6 |##########
  525499.2 |
  533902.8 |##########
  542306.4 |
  550710.1 |
  559113.7 |
  567517.3 |
  575920.9 |
  584324.5 |
  (1 below, 2 above range)

cold_part_close (n=15, range 14060.2-23511.4 ns)
  14060.2 |########################################
  14532.7 |########################################
  15005.3 |
  15477.9 |##########
  15950.4 |
  16423.0 |
  16895.5 |
  17368.1 |
  17840.7 |
  18313.2 |
  18785.8 |
  19258.4 |
  19730.9 |
  20203.5 |
  20676.1 |
  21148.6 |
  21621.2 |
  22093.7 |##########
  22566.3 |####################
  23038.9 |##########
  (1 below, 1 above range)

cold_part_config (n=15, range 245917.6-410751.5 ns)
  245917.6 |########################################
  254159.3 |#############
  262401.0 |##########################
  270642.7 |
  278884.3 |#############
  287126.0 |
  295367.7 |
  303609.4 |
  311851.1 |
  320092.8 |
  328334.5 |
  336576.2 |#############
  344817.9 |
  353059.6 |#############
  361301.3 |
  369543.0 |
  377784.7 |
  386026.4 |#############
  394268.1 |#############
  402509.8 |
  (2 below, 2 above range)

cold_part_gather (n=15, range 230361.0-301235.3 ns)
  230361.0 |########################################
  233904.7 |##########
  237448.4 |
  240992.1 |##########
  244535.8 |
  248079.5 |##########
  251623.3 |##########
  255167.0 |
  258710.7 |
  262254.4 |####################
  265798.1 |##########
  269341.8 |
  272885.5 |
  276429.3 |
  279973.0 |
  283516.7 |
  287060.4 |
  290604.1 |##########
  294147.8 |
  297691.6 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 196707.8-231517.0 ns)
  196707.8 |
  198448.3 |########################################
  200188.7 |########################################
  201929.2 |####################
  203669.6 |
  205410.1 |
  207150.6 |
  208891.0 |
  210631.5 |
  212371.9 |
  214112.4 |####################
  215852.8 |####################
  217593.3 |
  219333.8 |####################
  221074.2 |####################
  222814.7 |####################
  224555.1 |####################
  226295.6 |####################
  228036.1 |
  229776.5 |
  (2 below, 1 above range)

cold_part_read (n=15, range 26580.6-46547.7 ns)
  26580.6 |########################################
  27579.0 |########################################
  28577.3 |####################
  29575.7 |
  30574.0 |
  31572.4 |####################
  32570.8 |
  33569.1 |########################################
  34567.5 |
  35565.8 |
  36564.2 |
  37562.5 |########################################
  38560.9 |####################
  39559.2 |
  40557.6 |
  41555.9 |
  42554.3 |
  43552.6 |
  44551.0 |####################
  45549.3 |
  (2 below, 1 above range)

cold_part_view (n=15, range 76587.2-95754.7 ns)
  76587.2 |####################
  77545.5 |
  78503.9 |########################################
  79462.3 |##########
  80420.7 |##########
  81379.1 |
  82337.4 |##########
  83295.8 |##########
  84254.2 |
  85212.6 |##########
  86170.9 |
  87129.3 |
  88087.7 |##########
  89046.1 |
  90004.4 |
  90962.8 |
  91921.2 |
  92879.6 |
  93837.9 |
  94796.3 |
  (1 below, 2 above range)

index_cold (n=15, range 1406091.8-3268310.2 ns)
  1406091.8 |########################################
  1499202.7 |#############
  1592313.6 |
  1685424.5 |
  1778535.5 |
  1871646.4 |#############
  1964757.3 |#############
  2057868.2 |##########################
  2150979.1 |########################################
  2244090.1 |#############
  2337201.0 |
  2430311.9 |
  2523422.8 |
  2616533.7 |
  2709644.7 |
  2802755.6 |
  2895866.5 |
  2988977.4 |
  3082088.4 |#############
  3175199.3 |
  (1 below, 1 above range)

index_open (n=15, range 74032.2-109373.7 ns)
  74032.2 |##########################
  75799.2 |########################################
  77566.3 |
  79333.4 |#############
  81100.5 |
  82867.6 |#############
  84634.6 |#############
  86401.7 |
  88168.8 |
  89935.9 |
  91703.0 |
  93470.0 |#############
  95237.1 |#############
  97004.2 |
  98771.3 |#############
  100538.3 |#############
  102305.4 |
  104072.5 |
  105839.6 |
  107606.7 |
  (1 below, 2 above range)

index_warm_churned (n=15, range 1262481.3-11685528.1 ns)
  1262481.3 |########################################
  1783633.6 |
  2304785.9 |
  2825938.3 |###
  3347090.6 |
  3868243.0 |
  4389395.3 |
  4910547.6 |
  5431700.0 |
  5952852.3 |
  6474004.7 |
  6995157.0 |
  7516309.3 |
  8037461.7 |
  8558614.0 |
  9079766.4 |
  9600918.7 |
  10122071.0 |
  10643223.4 |
  11164375.7 |
  (1 below, 2 above range)

index_warm_open (n=15, range 1093636.9-1668176.0 ns)
  1093636.9 |########################################
  1122363.8 |########
  1151090.8 |########################
  1179817.7 |########
  1208544.7 |########
  1237271.6 |########
  1265998.6 |
  1294725.6 |
  1323452.5 |
  1352179.5 |
  1380906.4 |
  1409633.4 |
  1438360.3 |
  1467087.3 |
  1495814.3 |
  1524541.2 |
  1553268.2 |
  1581995.1 |
  1610722.1 |
  1639449.0 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 1235383.9-3850471.8 ns)
  1235383.9 |########################################
  1366138.3 |###########
  1496892.7 |
  1627647.1 |
  1758401.5 |
  1889155.9 |#####
  2019910.3 |###########
  2150664.7 |
  2281419.1 |
  2412173.5 |
  2542927.9 |
  2673682.3 |
  2804436.7 |
  2935191.1 |
  3065945.5 |
  3196699.9 |
  3327454.3 |
  3458208.6 |
  3588963.0 |
  3719717.4 |
  (1 below, 2 above range)

ref_check (n=15, range 51243068.3-310457384.6 ns)
  51243068.3 |########################################
  64203784.1 |####
  77164499.9 |
  90125215.7 |
  103085931.6 |####
  116046647.4 |
  129007363.2 |
  141968079.0 |
  154928794.8 |
  167889510.6 |
  180850226.4 |
  193810942.3 |
  206771658.1 |
  219732373.9 |
  232693089.7 |####
  245653805.5 |
  258614521.3 |
  271575237.2 |
  284535953.0 |
  297496668.8 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 39757740.4-57127727.6 ns)
  39757740.4 |##########################
  40626239.8 |
  41494739.1 |##########################
  42363238.5 |
  43231737.8 |#############
  44100237.2 |
  44968736.6 |#############
  45837235.9 |
  46705735.3 |
  47574234.7 |#############
  48442734.0 |
  49311233.4 |
  50179732.7 |#############
  51048232.1 |#############
  51916731.5 |
  52785230.8 |
  53653730.2 |#############
  54522229.5 |########################################
  55390728.9 |
  56259228.3 |
  (1 below, 1 above range)

registry_check (n=15, range 1292863.1-2962193.4 ns)
  1292863.1 |########################################
  1376329.6 |########
  1459796.2 |
  1543262.7 |
  1626729.2 |
  1710195.7 |
  1793662.2 |
  1877128.7 |
  1960595.3 |################################
  2044061.8 |########
  2127528.3 |
  2210994.8 |
  2294461.3 |
  2377927.8 |
  2461394.3 |
  2544860.9 |
  2628327.4 |
  2711793.9 |
  2795260.4 |########
  2878726.9 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 1215853.3-5880375.5 ns)
  1215853.3 |########################################
  1449079.4 |
  1682305.5 |########################################
  1915531.6 |########
  2148757.7 |
  2381983.9 |
  2615210.0 |
  2848436.1 |
  3081662.2 |
  3314888.3 |
  3548114.4 |
  3781340.5 |
  4014566.6 |
  4247792.8 |
  4481018.9 |
  4714245.0 |
  4947471.1 |
  5180697.2 |
  5413923.3 |################
  5647149.4 |
  (1 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=342.6% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=23.4% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=5568.5% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=21.5% (high variance, measurements may be unstable)
- **cold_part_gather**: bridge=246.6% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=156.1% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=23.8% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=878.6% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=1238.1% of algo (FFI overhead may distort results)
- **index_cold**: CV=35.9% (high variance, measurements may be unstable)
- **index_cold**: bridge=152.5% of algo (FFI overhead may distort results)
- **index_open**: bridge=2896.9% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=151.2% (high variance, measurements may be unstable)
- **index_warm_churned**: worst_20/best_20 = 9.3x (possible bimodal distribution)
- **index_warm_churned**: bridge=1944.1% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=28.1% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=166.7% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=60.8% (high variance, measurements may be unstable)
- **index_warm_rollover**: worst_20/best_20 = 3.1x (possible bimodal distribution)
- **index_warm_rollover**: bridge=161.9% of algo (FFI overhead may distort results)
- **ref_check**: CV=124.9% (high variance, measurements may be unstable)
- **ref_check**: worst_20/best_20 = 6.1x (possible bimodal distribution)
- **ref_index_warm**: bridge=94.0% of algo (FFI overhead may distort results)
- **registry_check**: CV=39.1% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=72.0% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 4.8x (possible bimodal distribution)
- **registry_index_warm**: bridge=98.3% of algo (FFI overhead may distort results)
