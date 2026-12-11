# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### index_part_sources dominates: 89% faster than the next best (cold_part_read)

index_part_sources (144.86 us) leads cold_part_read (273.45 us) by 89%, a clear separation rather than a photo finish. CV 7.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### index_part_sources beats baseline by 99% (significant)

index_part_sources is -31.74 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 3092.6x slower than the field

ref_check (447.98 ms) is 3092.6x the fastest (144.86 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_view shows alternating (throttle bounce) (autocorr -0.67)

cold_part_view's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {index_part_sources, cold_part_read, lint_open_bare, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_open, index_warm_churned, index_warm_rollover, registry_check, index_cold} vs {ref_index_warm, ref_check} (596% apart)

The field splits into a fast tier {index_part_sources, cold_part_read, lint_open_bare, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_open, index_warm_churned, index_warm_rollover, registry_check, index_cold} and a slow tier {ref_index_warm, ref_check} with a 596% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3092.6x the fastest

Fastest index_part_sources (144.86 us) to slowest ref_check (447.98 ms): 3092.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 13.0x its best-20%

lint_open_bare's best 20% of batches run at 59.68 us but its worst 20% at 775.55 us (13.0x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: index_part_sources** at 144856.9 ns median (-99.5% vs baseline)
- 13 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 3092.57x (fastest 144856.9 ns, slowest 447980465.6 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04f4db643242b |
| Counter frequency | 2300214458 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 9804346ns | 10151307ns | 8623560ns | 9738943ns | 11181343ns | -73.76% |
| cold_part_close | 1286569ns | 1215738ns | 983624ns | 1247564ns | 1706528ns | -96.56% |
| cold_part_config | 670495ns | 672423ns | 630648ns | 670079ns | 711586ns | -98.21% |
| cold_part_gather | 8186394ns | 8061720ns | 7589993ns | 8068231ns | 9137281ns | -78.09% |
| cold_part_parse | 8217363ns | 7712270ns | 7417640ns | 8050474ns | 9517752ns | -78.01% |
| cold_part_read | 285107ns | 278878ns | 241621ns | 283136ns | 334506ns | -99.24% |
| cold_part_view | 3163953ns | 3169314ns | 2710054ns | 3167291ns | 3607841ns | -91.53% |
| index_cold | 38135276ns | 36919458ns | 31671804ns | 37589302ns | 46236672ns | +2.05% |
| index_open | 2417248ns | 2378850ns | 580508ns | 2530162ns | 3915243ns | -93.53% |
| index_part_sources | 152007ns | 147551ns | 139479ns | 150238ns | 169841ns | -99.59% |
| index_warm_churned | 26522644ns | 26109990ns | 22754481ns | 25686856ns | 32798171ns | -29.03% |
| index_warm_open | 25433774ns | 25366490ns | 23630141ns | 25347064ns | 27497536ns | -31.94% |
| index_warm_rollover | 28792336ns | 28687580ns | 25611119ns | 28382518ns | 33203007ns | -22.96% |
| lint_open_bare | 379115ns | 350804ns | 63713ns | 350660ns | 779882ns | -98.99% |
| ref_check | 485484657ns | 447984070ns | 407829245ns | 445617107ns | 682742716ns | +1199.10% |
| ref_index_warm | 309200831ns | 257119857ns | 210152893ns | 258217926ns | 561197482ns | +727.38% |
| registry_check | 37370896ns | 31902043ns | 28075847ns | 35349540ns | 52730016ns | base |
| registry_index_warm | 25275631ns | 23914677ns | 21866225ns | 24756564ns | 30242238ns | -32.37% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 9799621ns | 8620399ns | 11175722ns | -73.77% | 0.000 |
| cold_part_close | 1278117ns | 977690ns | 1698483ns | -96.58% | 0.002 |
| cold_part_config | 668638ns | 630239ns | 711049ns | -98.21% | 0.004 |
| cold_part_gather | 8179789ns | 7586090ns | 9130072ns | -78.11% | 0.000 |
| cold_part_parse | 8213466ns | 7414418ns | 9513145ns | -78.02% | 0.000 |
| cold_part_read | 282781ns | 240910ns | 328671ns | -99.24% | 0.011 |
| cold_part_view | 3158347ns | 2706515ns | 3604265ns | -91.55% | 0.001 |
| index_cold | 38131990ns | 31668724ns | 46233836ns | +2.05% | 0.000 |
| index_open | 2413405ns | 577465ns | 3911445ns | -93.54% | 0.001 |
| index_part_sources | 150130ns | 139152ns | 167550ns | -99.60% | 0.020 |
| index_warm_churned | 26519103ns | 22751722ns | 32793644ns | -29.03% | 0.000 |
| index_warm_open | 25429912ns | 23626433ns | 27494504ns | -31.94% | 0.000 |
| index_warm_rollover | 28788342ns | 25607289ns | 33198589ns | -22.96% | 0.000 |
| lint_open_bare | 375216ns | 59680ns | 775552ns | -99.00% | 0.008 |
| ref_check | 485479899ns | 407824781ns | 682738669ns | +1199.25% | 0.000 |
| ref_index_warm | 309196519ns | 210149856ns | 561193953ns | +727.48% | 0.000 |
| registry_check | 37366022ns | 28072803ns | 52725911ns | base | 0.000 |
| registry_index_warm | 25272219ns | 21863363ns | 30237943ns | -32.37% | 0.000 |

## Performance model

- Peak throughput: **0.050 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.6% |
| cold_part_close | 0.002 | 4.9% |
| cold_part_config | 0.004 | 8.9% |
| cold_part_gather | 0.000 | 0.7% |
| cold_part_parse | 0.000 | 0.8% |
| cold_part_read | 0.011 | 21.8% |
| cold_part_view | 0.001 | 1.9% |
| index_cold | 0.000 | 0.2% |
| index_open | 0.001 | 2.5% |
| index_part_sources | 0.021 | 41.2% |
| index_warm_churned | 0.000 | 0.2% |
| index_warm_open | 0.000 | 0.2% |
| index_warm_rollover | 0.000 | 0.2% |
| lint_open_bare | 0.009 | 17.3% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.2% |
| registry_index_warm | 0.000 | 0.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 9804346ns | 9804346ns | -73.76% |
| cold_part_close | 1286569ns | 1286569ns | -96.56% |
| cold_part_config | 670495ns | 670495ns | -98.21% |
| cold_part_gather | 8186394ns | 8186394ns | -78.09% |
| cold_part_parse | 8217363ns | 8217363ns | -78.01% |
| cold_part_read | 285107ns | 285107ns | -99.24% |
| cold_part_view | 3163953ns | 3163953ns | -91.53% |
| index_cold | 38135276ns | 38135276ns | +2.05% |
| index_open | 2417248ns | 2417248ns | -93.53% |
| index_part_sources | 152007ns | 152007ns | -99.59% |
| index_warm_churned | 26522644ns | 26522644ns | -29.03% |
| index_warm_open | 25433774ns | 25433774ns | -31.94% |
| index_warm_rollover | 28792336ns | 28792336ns | -22.96% |
| lint_open_bare | 379115ns | 379115ns | -98.99% |
| ref_check | 485484657ns | 485484657ns | +1199.10% |
| ref_index_warm | 309200831ns | 309200831ns | +727.38% |
| registry_check | 37370896ns | 37370896ns | base |
| registry_index_warm | 25275631ns | 25275631ns | -32.37% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 31898694ns | base | --- | [30449237, 50370872] | --- | --- | --- | --- |
| cold_part_check | 10149457ns | -22232982.4ns (-69.7%) | [-36193671, -20107195]ns | [8754316, 10527764] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 1212960ns | -30876804.9ns (-96.8%) | [-48127922, -28881939]ns | [998509, 1616267] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 672029ns | -31226664.7ns (-97.9%) | [-46813828, -29567315]ns | [671981, 689491] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 8058154ns | -23711349.0ns (-74.3%) | [-38910531, -21579849]ns | [7722044, 8538938] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 7701149ns | -24026739.5ns (-75.3%) | [-40279312, -22905244]ns | [7580694, 9065288] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 273449ns | -31655857.2ns (-99.2%) | [-49010741, -30190049]ns | [245870, 316793] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 3165683ns | -28492679.5ns (-89.3%) | [-44283786, -26811790]ns | [2885577, 3446587] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 36915948ns | no significant difference | [-8974314, +4632704]ns | [33637987, 43601337] | no | 0.3018 | 0.3018 | 0 |
| index_open | 2374596ns | -29667674.4ns (-93.0%) | [-45602608, -28180440]ns | [2122854, 3468309] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 144857ns | -31737077.5ns (-99.5%) | [-47309927, -30304403]ns | [142319, 155084] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 26107252ns | -8287425.1ns (-26.0%) | [-22922345, -774226]ns | [24527124, 31083276] | YES | 0.0084 | 0.0074 | 0 |
| index_warm_open | 25360404ns | -5890982.1ns (-18.5%) | [-24539728, -4086850]ns | [24198659, 26411674] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 28684030ns | -4082532.0ns (-12.8%) | [-20166642, -902888]ns | [27282827, 29067185] | YES (adj: no) | 0.1259 | 0.1185 | 0 |
| lint_open_bare | 345425ns | -31094686.8ns (-97.5%) | [-47372671, -30399833]ns | [82645, 684394] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 447980466ns | +410208085.6ns (+1286.0%) | [+387872200, +427639349]ns | [432529291, 615931216] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 257116166ns | +226277875.2ns (+709.4%) | [+196925846, +270541931]ns | [216741615, 335601355] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 23911940ns | -7171917.0ns (-22.5%) | [-25203663, -3396108]ns | [22245805, 28927349] | YES | 0.0012 | 0.0010 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 50370872ns | -82.3% | -97.6% | -98.6% | -83.0% | -82.0% | -99.4% | -94.3% | -13.4% | -95.8% | -99.7% | -51.3% | -50.8% | -45.8% | -99.8% | +1122.8% | +566.3% | -55.8% |
| 1 | 2 | 31083857ns | -71.8% | -96.8% | -97.8% | -74.1% | -75.6% | -99.2% | -88.9% | +18.8% | -92.4% | -99.5% | -14.5% | -22.2% | -7.6% | -97.8% | +1297.3% | +597.3% | -24.2% |
| 1 | 3 | 30449237ns | -65.4% | -94.7% | -97.8% | -74.6% | -75.1% | -99.1% | -90.5% | +10.5% | -88.6% | -99.5% | +2.1% | -13.3% | -4.5% | -98.9% | +1320.5% | +772.6% | -5.0% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.210 | moderate- |
| cold_part_close | -0.391 | moderate- |
| cold_part_config | -0.165 | ok |
| cold_part_gather | -0.007 | ok |
| cold_part_parse | -0.165 | ok |
| cold_part_read | -0.422 | moderate- |
| cold_part_view | -0.666 | HIGH- (thermal bounce) |
| index_cold | -0.025 | ok |
| index_open | -0.077 | ok |
| index_part_sources | -0.064 | ok |
| index_warm_churned | -0.029 | ok |
| index_warm_open | -0.338 | moderate- |
| index_warm_rollover | -0.073 | ok |
| lint_open_bare | -0.540 | HIGH- (thermal bounce) |
| ref_check | -0.162 | ok |
| ref_index_warm | -0.438 | moderate- |
| registry_check | -0.151 | ok |
| registry_index_warm | -0.072 | ok |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 1/3, lost 2/3
- **index_open**: won 3/3, lost 0/3
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_churned**: won 2/3, lost 1/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 26589200.8ns | 9799620.6ns | 271.3% | HIGH |
| cold_part_close | 20070876.0ns | 1278116.7ns | 1570.3% | HIGH |
| cold_part_config | 150339.9ns | 668638.1ns | 22.5% | HIGH |
| cold_part_gather | 13340521.8ns | 8179788.8ns | 163.1% | HIGH |
| cold_part_parse | 2227472.3ns | 8213466.3ns | 27.1% | HIGH |
| cold_part_read | 742391.1ns | 282780.9ns | 262.5% | HIGH |
| cold_part_view | 21432403.6ns | 3158346.9ns | 678.6% | HIGH |
| index_cold | 34316931.1ns | 38131989.8ns | 90.0% | HIGH |
| index_open | 52057256.8ns | 2413404.8ns | 2157.0% | HIGH |
| index_part_sources | 696739.8ns | 150129.7ns | 464.1% | HIGH |
| index_warm_churned | 356217898.8ns | 26519103.3ns | 1343.3% | HIGH |
| index_warm_open | 32922357.8ns | 25429912.0ns | 129.5% | HIGH |
| index_warm_rollover | 44062574.4ns | 28788341.9ns | 153.1% | HIGH |
| lint_open_bare | 102844653.5ns | 375216.1ns | 27409.4% | HIGH |
| ref_check | 3672.3ns | 485479898.6ns | 0.0% |  |
| ref_index_warm | 340572702.2ns | 309196519.2ns | 110.1% | HIGH |
| registry_check | 1574.0ns | 37366021.9ns | 0.0% |  |
| registry_index_warm | 26207234.7ns | 25272219.1ns | 103.7% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 8620399.0-11175722.2 ns)
  8620399.0 |########################################
  8748165.2 |#############
  8875931.4 |#############
  9003697.5 |
  9131463.7 |
  9259229.8 |
  9386996.0 |#############
  9514762.2 |
  9642528.3 |
  9770294.5 |
  9898060.6 |
  10025826.8 |#############
  10153593.0 |#############
  10281359.1 |#############
  10409125.3 |#############
  10536891.4 |#############
  10664657.6 |#############
  10792423.8 |
  10920189.9 |
  11047956.1 |
  (1 below, 2 above range)

cold_part_close (n=15, range 977690.1-1698482.6 ns)
  977690.1 |####################
  1013729.7 |########################################
  1049769.3 |
  1085809.0 |
  1121848.6 |########################################
  1157888.2 |
  1193927.8 |########################################
  1229967.5 |
  1266007.1 |####################
  1302046.7 |
  1338086.4 |
  1374126.0 |
  1410165.6 |
  1446205.2 |
  1482244.9 |####################
  1518284.5 |
  1554324.1 |####################
  1590363.7 |####################
  1626403.4 |####################
  1662443.0 |
  (2 below, 1 above range)

cold_part_config (n=15, range 630238.8-711048.9 ns)
  630238.8 |#############
  634279.3 |#############
  638319.8 |#############
  642360.3 |#############
  646400.8 |
  650441.3 |
  654481.8 |
  658522.3 |#############
  662562.8 |
  666603.3 |
  670643.8 |########################################
  674684.4 |##########################
  678724.9 |
  682765.4 |
  686805.9 |#############
  690846.4 |
  694886.9 |
  698927.4 |
  702967.9 |#############
  707008.4 |#############
  (1 below, 1 above range)

cold_part_gather (n=15, range 7586089.8-9130071.9 ns)
  7586089.8 |
  7663288.9 |####################
  7740488.0 |########################################
  7817687.1 |####################
  7894886.2 |
  7972085.3 |####################
  8049284.4 |########################################
  8126483.5 |####################
  8203682.6 |####################
  8280881.7 |
  8358080.8 |
  8435279.9 |
  8512479.0 |########################################
  8589678.1 |
  8666877.2 |####################
  8744076.3 |
  8821275.4 |
  8898474.6 |
  8975673.7 |
  9052872.8 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 7414418.2-9513145.3 ns)
  7414418.2 |########
  7519354.6 |########################################
  7624290.9 |########
  7729227.3 |
  7834163.6 |
  7939100.0 |########
  8044036.3 |
  8148972.7 |
  8253909.0 |
  8358845.4 |
  8463781.8 |########
  8568718.1 |
  8673654.5 |
  8778590.8 |########
  8883527.2 |
  8988463.5 |########
  9093399.9 |
  9198336.2 |########
  9303272.6 |
  9408208.9 |########
  (1 below, 1 above range)

cold_part_read (n=15, range 240910.2-328671.4 ns)
  240910.2 |####################
  245298.3 |########################################
  249686.3 |
  254074.4 |####################
  258462.5 |####################
  262850.5 |
  267238.6 |
  271626.6 |########################################
  276014.7 |
  280402.8 |
  284790.8 |####################
  289178.9 |
  293566.9 |
  297955.0 |
  302343.0 |
  306731.1 |########################################
  311119.2 |
  315507.2 |########################################
  319895.3 |
  324283.3 |
  (1 below, 2 above range)

cold_part_view (n=15, range 2706514.7-3604265.1 ns)
  2706514.7 |#############
  2751402.3 |##########################
  2796289.8 |
  2841177.3 |#############
  2886064.8 |#############
  2930952.3 |
  2975839.9 |#############
  3020727.4 |
  3065614.9 |
  3110502.4 |
  3155389.9 |#############
  3200277.5 |
  3245165.0 |
  3290052.5 |
  3334940.0 |
  3379827.5 |##########################
  3424715.1 |#############
  3469602.6 |########################################
  3514490.1 |
  3559377.6 |
  (1 below, 1 above range)

index_cold (n=15, range 31668724.1-46233836.4 ns)
  31668724.1 |####################
  32396979.7 |
  33125235.4 |####################
  33853491.0 |####################
  34581746.6 |####################
  35310002.2 |####################
  36038257.8 |
  36766513.4 |####################
  37494769.0 |
  38223024.7 |####################
  38951280.3 |
  39679535.9 |####################
  40407791.5 |####################
  41136047.1 |
  41864302.7 |
  42592558.3 |
  43320813.9 |########################################
  44049069.6 |
  44777325.2 |
  45505580.8 |####################
  (2 below, 1 above range)

index_open (n=15, range 577464.6-3911444.9 ns)
  577464.6 |#############
  744163.6 |
  910862.6 |
  1077561.6 |
  1244260.6 |
  1410959.6 |
  1577658.7 |
  1744357.7 |#############
  1911056.7 |
  2077755.7 |#############
  2244454.7 |########################################
  2411153.8 |#############
  2577852.8 |#############
  2744551.8 |
  2911250.8 |#############
  3077949.8 |
  3244648.8 |
  3411347.9 |##########################
  3578046.9 |#############
  3744745.9 |
  (2 below, 1 above range)

index_part_sources (n=15, range 139152.5-167550.2 ns)
  139152.5 |##########################
  140572.4 |#############
  141992.3 |#############
  143412.2 |
  144832.0 |########################################
  146251.9 |
  147671.8 |
  149091.7 |
  150511.6 |
  151931.5 |
  153351.3 |
  154771.2 |#############
  156191.1 |#############
  157611.0 |
  159030.9 |
  160450.8 |#############
  161870.7 |#############
  163290.5 |#############
  164710.4 |
  166130.3 |
  (2 below, 1 above range)

index_warm_churned (n=15, range 22751721.9-32793644.0 ns)
  22751721.9 |#############
  23253818.0 |
  23755914.1 |##########################
  24258010.2 |########################################
  24760106.3 |
  25262202.4 |
  25764298.5 |#############
  26266394.6 |##########################
  26768490.7 |#############
  27270586.8 |#############
  27772682.9 |
  28274779.0 |
  28776875.1 |
  29278971.2 |
  29781067.3 |
  30283163.4 |
  30785259.5 |#############
  31287355.7 |
  31789451.8 |#############
  32291547.9 |
  (1 below, 1 above range)

index_warm_open (n=15, range 23626432.6-27494504.3 ns)
  23626432.6 |
  23819836.2 |
  24013239.7 |########################################
  24206643.3 |#############
  24400046.9 |
  24593450.5 |
  24786854.1 |#############
  24980257.7 |
  25173661.2 |#############
  25367064.8 |#############
  25560468.4 |
  25753872.0 |
  25947275.6 |#############
  26140679.2 |
  26334082.8 |#############
  26527486.3 |
  26720889.9 |
  26914293.5 |
  27107697.1 |
  27301100.7 |########################################
  (2 below, 1 above range)

index_warm_rollover (n=15, range 25607289.2-33198589.0 ns)
  25607289.2 |#############
  25986854.2 |########################################
  26366419.2 |
  26745984.2 |
  27125549.2 |#############
  27505114.1 |
  27884679.1 |
  28264244.1 |#############
  28643809.1 |##########################
  29023374.1 |#############
  29402939.1 |
  29782504.1 |
  30162069.1 |##########################
  30541634.0 |
  30921199.0 |
  31300764.0 |
  31680329.0 |##########################
  32059894.0 |
  32439459.0 |
  32819024.0 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 59679.5-775551.9 ns)
  59679.5 |########################################
  95473.2 |#############
  131266.8 |
  167060.4 |
  202854.0 |
  238647.6 |
  274441.2 |
  310234.9 |##########################
  346028.5 |
  381822.1 |#############
  417615.7 |#############
  453409.3 |
  489203.0 |
  524996.6 |
  560790.2 |
  596583.8 |
  632377.4 |##########################
  668171.0 |#############
  703964.7 |
  739758.3 |
  (2 below, 2 above range)

ref_check (n=15, range 407824780.8-682738668.5 ns)
  407824780.8 |########################################
  421570475.2 |##########################
  435316169.6 |##########################
  449061864.0 |########################################
  462807558.4 |#############
  476553252.8 |
  490298947.1 |
  504044641.5 |
  517790335.9 |
  531536030.3 |
  545281724.7 |
  559027419.1 |
  572773113.5 |
  586518807.8 |
  600264502.2 |
  614010196.6 |#############
  627755891.0 |#############
  641501585.4 |
  655247279.8 |
  668992974.1 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 210149856.0-561193952.8 ns)
  210149856.0 |##########################
  227702060.8 |#############
  245254265.7 |########################################
  262806470.5 |########################################
  280358675.4 |
  297910880.2 |#############
  315463085.0 |
  333015289.9 |#############
  350567494.7 |
  368119699.5 |
  385671904.4 |
  403224109.2 |#############
  420776314.1 |
  438328518.9 |
  455880723.7 |
  473432928.6 |
  490985133.4 |
  508537338.3 |
  526089543.1 |
  543641747.9 |
  (2 below, 1 above range)

registry_check (n=15, range 28072803.4-52725911.0 ns)
  28072803.4 |########################################
  29305458.7 |########################################
  30538114.1 |########################################
  31770769.5 |########################################
  33003424.9 |####################
  34236080.3 |
  35468735.7 |
  36701391.0 |
  37934046.4 |
  39166701.8 |
  40399357.2 |
  41632012.6 |
  42864667.9 |
  44097323.3 |
  45329978.7 |
  46562634.1 |####################
  47795289.5 |
  49027944.9 |####################
  50260600.2 |####################
  51493255.6 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 21863363.2-30237942.8 ns)
  21863363.2 |####################
  22282092.2 |####################
  22700821.2 |
  23119550.2 |########################################
  23538279.2 |########################################
  23957008.1 |
  24375737.1 |####################
  24794466.1 |####################
  25213195.1 |
  25631924.1 |
  26050653.0 |
  26469382.0 |
  26888111.0 |
  27306840.0 |
  27725569.0 |####################
  28144297.9 |####################
  28563026.9 |####################
  28981755.9 |
  29400484.9 |
  29819213.9 |
  (2 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=263.0% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=21.5% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1651.5% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=22.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=167.0% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=26.7% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=262.1% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=667.6% of algo (FFI overhead may distort results)
- **index_cold**: bridge=84.2% of algo (FFI overhead may distort results)
- **index_open**: CV=47.2% (high variance, measurements may be unstable)
- **index_open**: worst_20/best_20 = 6.8x (possible bimodal distribution)
- **index_open**: bridge=2171.2% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=470.5% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1270.0% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=128.0% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=139.3% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=74.1% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 13.0x (possible bimodal distribution)
- **lint_open_bare**: bridge=17133.2% of algo (FFI overhead may distort results)
- **ref_check**: CV=22.1% (high variance, measurements may be unstable)
- **ref_index_warm**: CV=56.9% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=102.7% of algo (FFI overhead may distort results)
- **registry_check**: CV=26.4% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=105.5% of algo (FFI overhead may distort results)
