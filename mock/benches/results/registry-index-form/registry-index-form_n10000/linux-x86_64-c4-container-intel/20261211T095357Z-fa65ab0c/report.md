# registry-index-form: what a kept form of the registry index costs, part by part

9 variants, 15 samples per variant.
Baseline: **parse**

## Highlights

Baseline for all deltas below: **parse**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### key_stat dominates: 389% faster than the next best (key_sha256)

key_stat (180.32 us) leads key_sha256 (881.59 us) by 389%, a clear separation rather than a photo finish. CV 30.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### key_stat beats baseline by 99% (significant)

key_stat is -25.65 ms (99%) faster than baseline parse, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### decode_toml is an outlier: 558.3x slower than the field

decode_toml (100.68 ms) is 558.3x the fastest (180.32 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### key_stat is fastest but the noisiest (CV 30.0%)

key_stat wins on median (180.32 us) yet has the highest variance (CV 30.0%), while key_git_blob is the steadiest (CV 2.2%, 2.53 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### key_stat shows alternating (throttle bounce) (autocorr -0.64)

key_stat's per-pass series has lag-1 autocorrelation -0.64, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 558.3x the fastest

Fastest key_stat (180.32 us) to slowest decode_toml (100.68 ms): 558.3x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### key_stat is inconsistent: worst-20% is 1.9x its best-20%

key_stat's best 20% of batches run at 159.10 us but its worst 20% at 299.00 us (1.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: key_stat** at 180324.7 ns median (-99.3% vs baseline)
- 7 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 558.32x (fastest 180324.7 ns, slowest 100678524.5 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-index-form: what a kept form of the registry index costs, part by part |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f02adee7c60be7 |
| Counter frequency | 2300391126 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| decode_json | 10731762ns | 10049200ns | 9719872ns | 10287334ns | 13076938ns | -58.89% |
| decode_postcard | 6296552ns | 6133651ns | 5899087ns | 6226198ns | 6905077ns | -75.88% |
| decode_toml | 101634559ns | 100680855ns | 99811130ns | 100962917ns | 105472914ns | +289.32% |
| key_git_blob | 2557946ns | 2539716ns | 2486008ns | 2553761ns | 2642437ns | -90.20% |
| key_sha256 | 920447ns | 889166ns | 786612ns | 888246ns | 1150888ns | -96.47% |
| key_stat | 206346ns | 184982ns | 164268ns | 187968ns | 303560ns | -99.21% |
| key_tree | 2275364ns | 2170098ns | 1881832ns | 2185392ns | 2938813ns | -91.28% |
| parse | 26105812ns | 25809898ns | 24939154ns | 25954241ns | 27727180ns | base |
| read | 1482364ns | 1423626ns | 1267114ns | 1438535ns | 1829102ns | -94.32% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| decode_json | 10725109ns | 9716791ns | 13070973ns | -58.91% | 0.001 |
| decode_postcard | 6290839ns | 5891979ns | 6896330ns | -75.90% | 0.002 |
| decode_toml | 101628788ns | 99804688ns | 105469028ns | +289.39% | 0.000 |
| key_git_blob | 2552234ns | 2479764ns | 2638907ns | -90.22% | 0.004 |
| key_sha256 | 914069ns | 780036ns | 1146470ns | -96.50% | 0.011 |
| key_stat | 200161ns | 159100ns | 298997ns | -99.23% | 0.050 |
| key_tree | 2270775ns | 1879097ns | 2933769ns | -91.30% | 0.004 |
| parse | 26099360ns | 24935848ns | 27719082ns | base | 0.000 |
| read | 1476801ns | 1263108ns | 1825665ns | -94.34% | 0.007 |

## Performance model

- Peak throughput: **0.063 Gops/s** (key_stat; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| decode_json | 0.001 | 1.6% |
| decode_postcard | 0.002 | 2.6% |
| decode_toml | 0.000 | 0.2% |
| key_git_blob | 0.004 | 6.3% |
| key_sha256 | 0.011 | 18.0% |
| key_stat | 0.055 | 88.2% |
| key_tree | 0.005 | 7.3% |
| parse | 0.000 | 0.6% |
| read | 0.007 | 11.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| decode_json | 10731762ns | 10731762ns | -58.89% |
| decode_postcard | 6296552ns | 6296552ns | -75.88% |
| decode_toml | 101634559ns | 101634559ns | +289.32% |
| key_git_blob | 2557946ns | 2557946ns | -90.20% |
| key_sha256 | 920447ns | 920447ns | -96.47% |
| key_stat | 206346ns | 206346ns | -99.21% |
| key_tree | 2275364ns | 2275364ns | -91.28% |
| parse | 26105812ns | 26105812ns | base |
| read | 1482364ns | 1482364ns | -94.32% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| parse | 25806137ns | base | --- | [25463165, 26353726] | --- | --- | --- | --- |
| decode_json | 10045526ns | -15786257.2ns (-61.2%) | [-16074236, -14856362]ns | [9824659, 10951794] | YES | 0.0001 | 0.0001 | 0 |
| decode_postcard | 6130194ns | -19474079.5ns (-75.5%) | [-20591194, -18894393]ns | [6000696, 6813938] | YES | 0.0001 | 0.0001 | 0 |
| decode_toml | 100678524ns | +75030823.3ns (+290.7%) | [+73947812, +76959372]ns | [99889424, 102175982] | YES | 0.0001 | 0.0001 | 0 |
| key_git_blob | 2534434ns | -23256612.0ns (-90.1%) | [-24027223, -22584946]ns | [2517343, 2588738] | YES | 0.0001 | 0.0001 | 0 |
| key_sha256 | 881593ns | -24911165.1ns (-96.5%) | [-26222646, -24240546]ns | [798746, 911982] | YES | 0.0001 | 0.0001 | 0 |
| key_stat | 180325ns | -25645265.7ns (-99.4%) | [-26855367, -24983421]ns | [160534, 250722] | YES | 0.0001 | 0.0001 | 0 |
| key_tree | 2168162ns | -23537749.5ns (-91.2%) | [-24509590, -23084993]ns | [2008996, 2261575] | YES | 0.0001 | 0.0001 | 0 |
| read | 1420272ns | -24522394.9ns (-95.0%) | [-25033634, -23876038]ns | [1283742, 1541959] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | parse | decode_json | decode_postcard | decode_toml | key_git_blob | key_sha256 | key_stat | key_tree | read |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 26353726ns | -58.4% | -77.2% | +282.0% | -90.4% | -97.0% | -99.3% | -91.4% | -94.9% |
| 1 | 2 | 25463165ns | -61.4% | -76.3% | +301.3% | -89.8% | -96.4% | -99.0% | -92.1% | -93.9% |
| 1 | 3 | 25806137ns | -61.1% | -73.6% | +287.1% | -90.1% | -96.5% | -99.4% | -91.8% | -95.0% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| decode_json | -0.283 | moderate- |
| decode_postcard | -0.146 | ok |
| decode_toml | -0.590 | HIGH- (thermal bounce) |
| key_git_blob | -0.483 | moderate- |
| key_sha256 | -0.253 | moderate- |
| key_stat | -0.638 | HIGH- (thermal bounce) |
| key_tree | -0.455 | moderate- |
| parse | -0.419 | moderate- |
| read | -0.636 | HIGH- (thermal bounce) |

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
| decode_json | 48281910.7ns | 10725109.2ns | 450.2% | HIGH |
| decode_postcard | 43150840.9ns | 6290838.8ns | 685.9% | HIGH |
| decode_toml | 118045202.5ns | 101628788.1ns | 116.2% | HIGH |
| key_git_blob | 35263364.6ns | 2552233.6ns | 1381.7% | HIGH |
| key_sha256 | 36166026.6ns | 914068.8ns | 3956.6% | HIGH |
| key_stat | 34331082.6ns | 200161.1ns | 17151.7% | HIGH |
| key_tree | 38474287.1ns | 2270775.2ns | 1694.3% | HIGH |
| parse | 39024117.0ns | 26099359.7ns | 149.5% | HIGH |
| read | 33423917.4ns | 1476800.9ns | 2263.3% | HIGH |

## Distribution (algo ns)

```
decode_json (n=15, range 9716791.2-13070973.3 ns)
  9716791.2 |########
  9884500.3 |########################################
  10052209.4 |
  10219918.5 |########
  10387627.6 |########
  10555336.7 |########
  10723045.8 |
  10890754.9 |########
  11058464.0 |########
  11226173.1 |
  11393882.2 |
  11561591.3 |########
  11729300.4 |
  11897009.5 |
  12064718.6 |
  12232427.7 |
  12400136.8 |
  12567846.0 |
  12735555.1 |
  12903264.2 |
  (2 below, 1 above range)

decode_postcard (n=15, range 5891978.7-6896330.5 ns)
  5891978.7 |#############
  5942196.3 |#############
  5992413.9 |########################################
  6042631.5 |#############
  6092849.1 |#############
  6143066.6 |##########################
  6193284.2 |
  6243501.8 |
  6293719.4 |
  6343937.0 |
  6394154.6 |
  6444372.2 |
  6494589.8 |
  6544807.3 |
  6595024.9 |#############
  6645242.5 |
  6695460.1 |
  6745677.7 |
  6795895.3 |##########################
  6846112.9 |#############
  (1 below, 1 above range)

decode_toml (n=15, range 99804687.8-105469027.7 ns)
  99804687.8 |########################################
  100087904.8 |##########################
  100371121.8 |#############
  100654338.8 |#############
  100937555.7 |
  101220772.7 |
  101503989.7 |########################################
  101787206.7 |
  102070423.7 |#############
  102353640.7 |#############
  102636857.7 |
  102920074.7 |
  103203291.7 |
  103486508.7 |
  103769725.7 |
  104052942.7 |#############
  104336159.7 |
  104619376.7 |
  104902593.7 |
  105185810.7 |
  (1 below, 1 above range)

key_git_blob (n=15, range 2479764.4-2638907.4 ns)
  2479764.4 |
  2487721.6 |####################
  2495678.7 |
  2503635.9 |
  2511593.0 |####################
  2519550.2 |########################################
  2527507.3 |########################################
  2535464.5 |
  2543421.6 |####################
  2551378.8 |####################
  2559335.9 |
  2567293.1 |
  2575250.2 |
  2583207.4 |####################
  2591164.5 |
  2599121.7 |####################
  2607078.8 |####################
  2615036.0 |
  2622993.1 |
  2630950.3 |
  (2 below, 2 above range)

key_sha256 (n=15, range 780036.5-1146470.3 ns)
  780036.5 |
  798358.2 |########################################
  816679.9 |
  835001.6 |####################
  853323.3 |########################################
  871644.9 |####################
  889966.6 |########################################
  908288.3 |####################
  926610.0 |
  944931.7 |
  963253.4 |####################
  981575.1 |####################
  999896.8 |
  1018218.4 |
  1036540.1 |
  1054861.8 |
  1073183.5 |
  1091505.2 |
  1109826.9 |
  1128148.6 |
  (2 below, 2 above range)

key_stat (n=15, range 159099.5-298997.0 ns)
  159099.5 |########################################
  166094.4 |##########
  173089.3 |##########
  180084.2 |####################
  187079.0 |##########
  194073.9 |
  201068.8 |####################
  208063.6 |
  215058.5 |
  222053.4 |
  229048.3 |
  236043.1 |
  243038.0 |
  250032.9 |##########
  257027.8 |
  264022.6 |
  271017.5 |
  278012.4 |
  285007.3 |
  292002.1 |
  (1 below, 2 above range)

key_tree (n=15, range 1879097.0-2933769.4 ns)
  1879097.0 |########################################
  1931830.7 |
  1984564.3 |########################################
  2037297.9 |
  2090031.5 |########################################
  2142765.1 |########################################
  2195498.8 |
  2248232.4 |####################
  2300966.0 |
  2353699.6 |####################
  2406433.2 |####################
  2459166.9 |
  2511900.5 |
  2564634.1 |
  2617367.7 |
  2670101.3 |
  2722835.0 |####################
  2775568.6 |####################
  2828302.2 |
  2881035.8 |
  (1 below, 1 above range)

parse (n=15, range 24935847.9-27719082.0 ns)
  24935847.9 |########################################
  25075009.6 |####################
  25214171.3 |####################
  25353333.0 |####################
  25492494.7 |####################
  25631656.4 |
  25770818.1 |####################
  25909979.8 |
  26049141.5 |
  26188303.2 |
  26327464.9 |########################################
  26466626.6 |####################
  26605788.3 |
  26744950.1 |
  26884111.8 |
  27023273.5 |####################
  27162435.2 |########################################
  27301596.9 |
  27440758.6 |
  27579920.3 |
  (1 below, 1 above range)

read (n=15, range 1263108.0-1825665.4 ns)
  1263108.0 |##########################
  1291235.8 |
  1319363.7 |########################################
  1347491.6 |
  1375619.5 |#############
  1403747.3 |#############
  1431875.2 |
  1460003.1 |
  1488130.9 |##########################
  1516258.8 |##########################
  1544386.7 |#############
  1572514.6 |#############
  1600642.4 |
  1628770.3 |
  1656898.2 |
  1685026.0 |
  1713153.9 |
  1741281.8 |
  1769409.7 |
  1797537.5 |
  (1 below, 1 above range)

```

## Diagnostics

- **decode_json**: bridge=472.5% of algo (FFI overhead may distort results)
- **decode_postcard**: bridge=690.5% of algo (FFI overhead may distort results)
- **decode_toml**: bridge=115.9% of algo (FFI overhead may distort results)
- **key_git_blob**: bridge=1382.7% of algo (FFI overhead may distort results)
- **key_sha256**: bridge=4014.6% of algo (FFI overhead may distort results)
- **key_stat**: CV=27.0% (high variance, measurements may be unstable)
- **key_stat**: bridge=17235.9% of algo (FFI overhead may distort results)
- **key_tree**: bridge=1653.6% of algo (FFI overhead may distort results)
- **parse**: bridge=149.9% of algo (FFI overhead may distort results)
- **read**: bridge=2280.7% of algo (FFI overhead may distort results)
