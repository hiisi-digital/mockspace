# registry-cold: the registry check from nothing and through a warm index

16 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_read dominates: 191% faster than the next best (cold_part_close)

cold_part_read (89.21 us) leads cold_part_close (259.53 us) by 191%, a clear separation rather than a photo finish. CV 260.2%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_read beats baseline by 99% (significant)

cold_part_read is -10.33 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 1387.3x slower than the field

ref_check (123.77 ms) is 1387.3x the fastest (89.21 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_warm_rollover shows alternating (throttle bounce) (autocorr -0.67)

index_warm_rollover's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_read, cold_part_close, cold_part_config, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, registry_index_warm, index_warm_rollover, index_warm_churned, registry_check, index_cold} vs {ref_index_warm, ref_check} (386% apart)

The field splits into a fast tier {cold_part_read, cold_part_close, cold_part_config, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, registry_index_warm, index_warm_rollover, index_warm_churned, registry_check, index_cold} and a slow tier {ref_index_warm, ref_check} with a 386% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 1387.3x the fastest

Fastest cold_part_read (89.21 us) to slowest ref_check (123.77 ms): 1387.3x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_warm_rollover is inconsistent: worst-20% is 13.5x its best-20%

index_warm_rollover's best 20% of batches run at 7.50 ms but its worst 20% at 101.23 ms (13.5x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_read** at 89211.3 ns median (-99.1% vs baseline)
- 10 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 1387.33x (fastest 89211.3 ns, slowest 123765620.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f037c22be7be61 |
| Counter frequency | 2300215174 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 4504680ns | 3052301ns | 2715732ns | 3064489ns | 10614199ns | -60.98% |
| cold_part_close | 283596ns | 261285ns | 226319ns | 276014ns | 363616ns | -97.54% |
| cold_part_config | 325350ns | 294197ns | 252759ns | 313405ns | 433777ns | -97.18% |
| cold_part_gather | 2736997ns | 2675671ns | 2610112ns | 2688257ns | 3010103ns | -76.29% |
| cold_part_parse | 2438821ns | 2419587ns | 2359157ns | 2432840ns | 2536425ns | -78.87% |
| cold_part_read | 161476ns | 99174ns | 73878ns | 96023ns | 445432ns | -98.60% |
| cold_part_view | 1075481ns | 975371ns | 773241ns | 1029892ns | 1514487ns | -90.68% |
| index_cold | 11477807ns | 10499954ns | 9185764ns | 11130820ns | 14810811ns | -0.57% |
| index_open | 600367ns | 534835ns | 462095ns | 540934ns | 916938ns | -94.80% |
| index_warm_churned | 8925180ns | 8271940ns | 7270996ns | 8293622ns | 12474038ns | -22.68% |
| index_warm_open | 7027208ns | 7075666ns | 6675482ns | 7046139ns | 7322142ns | -39.12% |
| index_warm_rollover | 28858307ns | 7954688ns | 7506323ns | 11850766ns | 101232910ns | +149.99% |
| ref_check | 126126874ns | 123776078ns | 114089711ns | 123546071ns | 145906447ns | +992.61% |
| ref_index_warm | 52798571ns | 51001534ns | 46889188ns | 52146971ns | 60662754ns | +357.38% |
| registry_check | 11543593ns | 10436070ns | 9316686ns | 11148053ns | 14957121ns | base |
| registry_index_warm | 8650989ns | 7436811ns | 7236631ns | 8133969ns | 11616404ns | -25.06% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 4499908ns | 2714265ns | 10606269ns | -61.00% | 0.000 |
| cold_part_close | 279194ns | 222253ns | 356088ns | -97.58% | 0.004 |
| cold_part_config | 323465ns | 252556ns | 430501ns | -97.20% | 0.003 |
| cold_part_gather | 2731230ns | 2608518ns | 3008839ns | -76.33% | 0.000 |
| cold_part_parse | 2436683ns | 2357929ns | 2533311ns | -78.88% | 0.000 |
| cold_part_read | 158424ns | 73707ns | 442665ns | -98.63% | 0.006 |
| cold_part_view | 1068345ns | 769898ns | 1505215ns | -90.74% | 0.001 |
| index_cold | 11474857ns | 9183223ns | 14807603ns | -0.56% | 0.000 |
| index_open | 597556ns | 459320ns | 913042ns | -94.82% | 0.002 |
| index_warm_churned | 8921370ns | 7268246ns | 12469837ns | -22.69% | 0.000 |
| index_warm_open | 7024180ns | 6673810ns | 7318936ns | -39.13% | 0.000 |
| index_warm_rollover | 28855717ns | 7504107ns | 101229640ns | +150.06% | 0.000 |
| ref_check | 126122473ns | 114085049ns | 145900874ns | +992.98% | 0.000 |
| ref_index_warm | 52794882ns | 46885255ns | 60659091ns | +357.52% | 0.000 |
| registry_check | 11539320ns | 9314833ns | 14950218ns | base | 0.000 |
| registry_index_warm | 8648033ns | 7233135ns | 11613630ns | -25.06% | 0.000 |

## Performance model

- Peak throughput: **0.014 Gops/s** (cold_part_read; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 2.4% |
| cold_part_close | 0.004 | 28.4% |
| cold_part_config | 0.003 | 25.1% |
| cold_part_gather | 0.000 | 2.8% |
| cold_part_parse | 0.000 | 3.1% |
| cold_part_read | 0.011 | 82.6% |
| cold_part_view | 0.001 | 7.6% |
| index_cold | 0.000 | 0.7% |
| index_open | 0.002 | 13.8% |
| index_warm_churned | 0.000 | 0.9% |
| index_warm_open | 0.000 | 1.0% |
| index_warm_rollover | 0.000 | 0.9% |
| ref_check | 0.000 | 0.1% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.7% |
| registry_index_warm | 0.000 | 1.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 4504680ns | 4504680ns | -60.98% |
| cold_part_close | 283596ns | 283596ns | -97.54% |
| cold_part_config | 325350ns | 325350ns | -97.18% |
| cold_part_gather | 2736997ns | 2736997ns | -76.29% |
| cold_part_parse | 2438821ns | 2438821ns | -78.87% |
| cold_part_read | 161476ns | 161476ns | -98.60% |
| cold_part_view | 1075481ns | 1075481ns | -90.68% |
| index_cold | 11477807ns | 11477807ns | -0.57% |
| index_open | 600367ns | 600367ns | -94.80% |
| index_warm_churned | 8925180ns | 8925180ns | -22.68% |
| index_warm_open | 7027208ns | 7027208ns | -39.12% |
| index_warm_rollover | 28858307ns | 28858307ns | +149.99% |
| ref_check | 126126874ns | 126126874ns | +992.61% |
| ref_index_warm | 52798571ns | 52798571ns | +357.38% |
| registry_check | 11543593ns | 11543593ns | base |
| registry_index_warm | 8650989ns | 8650989ns | -25.06% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 10433540ns | base | --- | [9391598, 14831803] | --- | --- | --- | --- |
| cold_part_check | 3048845ns | -6680006.2ns (-64.0%) | [-11626182, -6534413]ns | [2754560, 7159230] | YES | 0.0092 | 0.0074 | 0 |
| cold_part_close | 259526ns | -10174013.9ns (-97.5%) | [-14546074, -9134904]ns | [243526, 320145] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 293841ns | -10165413.1ns (-97.4%) | [-14443279, -9050632]ns | [268127, 369925] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 2666468ns | -7312117.0ns (-70.1%) | [-11764604, -6703785]ns | [2650066, 2678250] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 2414378ns | -7898704.5ns (-75.7%) | [-12353266, -7015055]ns | [2404668, 2497003] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 89211ns | -10334651.9ns (-99.1%) | [-14661977, -9317679]ns | [75418, 114249] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 971190ns | -9283424.4ns (-89.0%) | [-13445957, -8519915]ns | [889195, 1149201] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 10496292ns | no significant difference | [-5431041, +4142115]ns | [9306079, 14665813] | no | 1.0000 | 1.0000 | 0 |
| index_open | 532909ns | -9802605.0ns (-94.0%) | [-14238015, -8800906]ns | [480459, 630935] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 8268067ns | -2102234.3ns (-20.1%) | [-4237286, -849340]ns | [7962701, 9235670] | YES | 0.0092 | 0.0074 | 0 |
| index_warm_open | 7073235ns | -3057383.7ns (-29.3%) | [-8064648, -2315813]ns | [6724201, 7262325] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 7951947ns | no significant difference | [-6863965, +23034356]ns | [7525887, 39592394] | no | 0.3233 | 0.3018 | 0 |
| ref_check | 123765620ns | +110314860.5ns (+1057.3%) | [+105360750, +117650205]ns | [114580696, 131219009] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 50997777ns | +39638237.7ns (+379.9%) | [+37070564, +44824790]ns | [49530128, 58994255] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 7432628ns | no significant difference | [-7338165, +648884]ns | [7299878, 11365330] | no | 0.1367 | 0.1185 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_warm_churned | index_warm_open | index_warm_rollover | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 9391598ns | -70.7% | -97.3% | -96.1% | -71.5% | -74.4% | -99.2% | -90.5% | +8.9% | -94.3% | -15.2% | -25.0% | -19.9% | +1120.0% | +427.4% | -21.5% |
| 1 | 2 | 10433540ns | -31.4% | -97.7% | -97.4% | -74.4% | -76.1% | -98.9% | -89.0% | +40.6% | -94.0% | -11.5% | -30.4% | +279.5% | +1157.7% | +465.4% | +8.9% |
| 1 | 3 | 14831803ns | -79.4% | -97.8% | -98.0% | -82.1% | -83.8% | -99.4% | -93.7% | -37.3% | -96.8% | -44.6% | -54.7% | -46.4% | +744.1% | +243.1% | -50.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.664 | HIGH- (thermal bounce) |
| cold_part_close | -0.267 | moderate- |
| cold_part_config | -0.292 | moderate- |
| cold_part_gather | -0.006 | ok |
| cold_part_parse | -0.666 | HIGH- (thermal bounce) |
| cold_part_read | -0.585 | HIGH- (thermal bounce) |
| cold_part_view | -0.648 | HIGH- (thermal bounce) |
| index_cold | -0.649 | HIGH- (thermal bounce) |
| index_open | -0.576 | HIGH- (thermal bounce) |
| index_warm_churned | -0.644 | HIGH- (thermal bounce) |
| index_warm_open | -0.431 | moderate- |
| index_warm_rollover | -0.667 | HIGH- (thermal bounce) |
| ref_check | -0.402 | moderate- |
| ref_index_warm | -0.655 | HIGH- (thermal bounce) |
| registry_check | -0.075 | ok |
| registry_index_warm | -0.667 | HIGH- (thermal bounce) |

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
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 13535396.6ns | 4499908.0ns | 300.8% | HIGH |
| cold_part_close | 7354888.8ns | 279193.8ns | 2634.3% | HIGH |
| cold_part_config | 66195.2ns | 323464.9ns | 20.5% | HIGH |
| cold_part_gather | 3864944.1ns | 2731230.0ns | 141.5% | HIGH |
| cold_part_parse | 626048.0ns | 2436683.5ns | 25.7% | HIGH |
| cold_part_read | 318603.7ns | 158424.1ns | 201.1% | HIGH |
| cold_part_view | 8092473.3ns | 1068345.5ns | 757.5% | HIGH |
| index_cold | 11150967.7ns | 11474857.2ns | 97.2% | HIGH |
| index_open | 15532670.0ns | 597556.0ns | 2599.4% | HIGH |
| index_warm_churned | 109538689.9ns | 8921370.5ns | 1227.8% | HIGH |
| index_warm_open | 9313923.7ns | 7024179.7ns | 132.6% | HIGH |
| index_warm_rollover | 40594845.3ns | 28855717.4ns | 140.7% | HIGH |
| ref_check | 1445.2ns | 126122472.6ns | 0.0% |  |
| ref_index_warm | 54953534.0ns | 52794882.3ns | 104.1% | HIGH |
| registry_check | 1342.4ns | 11539320.3ns | 0.0% |  |
| registry_index_warm | 8829984.9ns | 8648032.8ns | 102.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 2714265.3-10606269.1 ns)
  2714265.3 |########################################
  3108865.5 |##########################
  3503465.7 |
  3898065.9 |
  4292666.1 |
  4687266.3 |
  5081866.4 |
  5476466.6 |
  5871066.8 |
  6265667.0 |
  6660267.2 |
  7054867.4 |######
  7449467.6 |
  7844067.8 |
  8238668.0 |
  8633268.2 |
  9027868.4 |
  9422468.6 |
  9817068.7 |
  10211668.9 |
  (2 below, 2 above range)

cold_part_close (n=15, range 222252.9-356087.8 ns)
  222252.9 |##########
  228944.7 |
  235636.4 |
  242328.2 |##########
  249019.9 |####################
  255711.7 |########################################
  262403.4 |
  269095.1 |
  275786.9 |
  282478.6 |##########
  289170.4 |
  295862.1 |
  302553.9 |
  309245.6 |##########
  315937.4 |##########
  322629.1 |
  329320.9 |
  336012.6 |####################
  342704.3 |
  349396.1 |
  (1 below, 1 above range)

cold_part_config (n=15, range 252555.6-430500.6 ns)
  252555.6 |
  261452.9 |##########################
  270350.1 |
  279247.4 |#############
  288144.6 |########################################
  297041.9 |
  305939.1 |#############
  314836.4 |
  323733.6 |
  332630.9 |#############
  341528.1 |
  350425.4 |#############
  359322.6 |
  368219.9 |#############
  377117.1 |
  386014.4 |
  394911.6 |
  403808.9 |
  412706.1 |#############
  421603.4 |#############
  (2 below, 1 above range)

cold_part_gather (n=15, range 2608518.4-3008838.7 ns)
  2608518.4 |
  2628534.4 |########
  2648550.4 |########################################
  2668566.4 |########
  2688582.5 |########
  2708598.5 |########
  2728614.5 |########
  2748630.5 |
  2768646.5 |
  2788662.5 |
  2808678.5 |
  2828694.6 |
  2848710.6 |
  2868726.6 |
  2888742.6 |########
  2908758.6 |
  2928774.6 |
  2948790.7 |
  2968806.7 |########
  2988822.7 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 2357929.5-2533310.7 ns)
  2357929.5 |####################
  2366698.6 |
  2375467.6 |########################################
  2384236.7 |
  2393005.7 |####################
  2401774.8 |########################################
  2410543.9 |####################
  2419312.9 |
  2428082.0 |
  2436851.0 |####################
  2445620.1 |
  2454389.2 |####################
  2463158.2 |
  2471927.3 |####################
  2480696.3 |
  2489465.4 |########################################
  2498234.5 |
  2507003.5 |
  2515772.6 |
  2524541.6 |
  (1 below, 2 above range)

cold_part_read (n=15, range 73707.4-442665.2 ns)
  73707.4 |########################################
  92155.3 |#################
  110603.2 |#####
  129051.1 |#####
  147499.0 |
  165946.9 |#####
  184394.8 |
  202842.6 |
  221290.5 |
  239738.4 |
  258186.3 |
  276634.2 |
  295082.1 |
  313530.0 |
  331977.8 |
  350425.7 |
  368873.6 |
  387321.5 |
  405769.4 |
  424217.3 |
  (1 below, 1 above range)

cold_part_view (n=15, range 769897.9-1505214.6 ns)
  769897.9 |########################################
  806663.8 |####################
  843429.6 |
  880195.4 |########################################
  916961.3 |####################
  953727.1 |####################
  990492.9 |
  1027258.8 |
  1064024.6 |
  1100790.4 |####################
  1137556.3 |####################
  1174322.1 |####################
  1211087.9 |####################
  1247853.8 |####################
  1284619.6 |####################
  1321385.4 |
  1358151.3 |
  1394917.1 |
  1431682.9 |
  1468448.8 |
  (1 below, 1 above range)

index_cold (n=15, range 9183223.3-14807603.3 ns)
  9183223.3 |########################################
  9464442.3 |
  9745661.3 |
  10026880.3 |########
  10308099.3 |########
  10589318.3 |
  10870537.3 |########
  11151756.3 |########
  11432975.3 |
  11714194.3 |
  11995413.3 |
  12276632.3 |
  12557851.3 |
  12839070.3 |
  13120289.3 |
  13401508.3 |
  13682727.3 |
  13963946.3 |
  14245165.3 |
  14526384.3 |########################
  (1 below, 2 above range)

index_open (n=15, range 459320.5-913041.9 ns)
  459320.5 |########################################
  482006.6 |####################
  504692.6 |
  527378.7 |##############################
  550064.8 |
  572750.8 |
  595436.9 |
  618123.0 |##########
  640809.0 |####################
  663495.1 |
  686181.2 |##########
  708867.3 |
  731553.3 |
  754239.4 |
  776925.5 |
  799611.5 |
  822297.6 |
  844983.7 |
  867669.7 |
  890355.8 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 7268246.0-12469836.6 ns)
  7268246.0 |####################
  7528325.5 |
  7788405.1 |##########
  8048484.6 |########################################
  8308564.1 |##########
  8568643.7 |##########
  8828723.2 |
  9088802.7 |##########
  9348882.3 |
  9608961.8 |
  9869041.3 |
  10129120.8 |
  10389200.4 |
  10649279.9 |
  10909359.4 |##########
  11169439.0 |
  11429518.5 |
  11689598.0 |##########
  11949677.6 |
  12209757.1 |
  (2 below, 1 above range)

index_warm_open (n=15, range 6673810.2-7318936.3 ns)
  6673810.2 |
  6706066.5 |########################################
  6738322.8 |
  6770579.1 |
  6802835.5 |
  6835091.8 |
  6867348.1 |
  6899604.4 |
  6931860.7 |####################
  6964117.0 |
  6996373.3 |####################
  7028629.6 |####################
  7060885.9 |########################################
  7093142.2 |########################################
  7125398.5 |
  7157654.8 |
  7189911.1 |
  7222167.4 |
  7254423.7 |########################################
  7286680.0 |####################
  (2 below, 1 above range)

index_warm_rollover (n=15, range 7504106.8-101229640.1 ns)
  7504106.8 |########################################
  12190383.5 |
  16876660.2 |####
  21562936.8 |
  26249213.5 |
  30935490.1 |####
  35621766.8 |####
  40308043.5 |
  44994320.1 |
  49680596.8 |
  54366873.5 |
  59053150.1 |
  63739426.8 |
  68425703.4 |
  73111980.1 |
  77798256.8 |
  82484533.4 |
  87170810.1 |
  91857086.7 |####
  96543363.4 |
  (1 below, 1 above range)

ref_check (n=15, range 114085048.9-145900873.6 ns)
  114085048.9 |########################################
  115675840.1 |
  117266631.4 |#############
  118857422.6 |
  120448213.8 |#############
  122039005.1 |#############
  123629796.3 |##########################
  125220587.6 |
  126811378.8 |##########################
  128402170.0 |
  129992961.3 |#############
  131583752.5 |
  133174543.7 |
  134765335.0 |
  136356126.2 |
  137946917.4 |
  139537708.7 |#############
  141128499.9 |
  142719291.2 |
  144310082.4 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 46885254.6-60659091.1 ns)
  46885254.6 |########################################
  47573946.4 |
  48262638.2 |####################
  48951330.0 |####################
  49640021.9 |####################
  50328713.7 |########################################
  51017405.5 |
  51706097.4 |####################
  52394789.2 |
  53083481.0 |
  53772172.8 |########################################
  54460864.7 |
  55149556.5 |
  55838248.3 |
  56526940.1 |
  57215632.0 |
  57904323.8 |
  58593015.6 |########################################
  59281707.4 |####################
  59970399.3 |
  (1 below, 1 above range)

registry_check (n=15, range 9314832.9-14950217.7 ns)
  9314832.9 |########################################
  9596602.1 |
  9878371.4 |##########
  10160140.6 |##########
  10441909.9 |##########
  10723679.1 |
  11005448.3 |
  11287217.6 |
  11568986.8 |##########
  11850756.0 |
  12132525.3 |
  12414294.5 |
  12696063.8 |
  12977833.0 |
  13259602.2 |
  13541371.5 |
  13823140.7 |
  14104910.0 |
  14386679.2 |
  14668448.4 |########################################
  (2 below, 1 above range)

registry_index_warm (n=15, range 7233134.9-11613629.9 ns)
  7233134.9 |########################################
  7452159.6 |###########
  7671184.4 |
  7890209.1 |
  8109233.9 |
  8328258.6 |
  8547283.4 |
  8766308.1 |
  8985332.9 |
  9204357.6 |
  9423382.4 |
  9642407.1 |
  9861431.9 |
  10080456.6 |#####
  10299481.4 |
  10518506.1 |
  10737530.9 |
  10956555.6 |#####
  11175580.4 |#####
  11394605.1 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: CV=73.3% (high variance, measurements may be unstable)
- **cold_part_check**: worst_20/best_20 = 3.9x (possible bimodal distribution)
- **cold_part_check**: bridge=272.6% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=2722.5% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=18.3% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=138.5% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=25.5% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=146.5% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 6.0x (possible bimodal distribution)
- **cold_part_read**: bridge=353.2% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=28.0% (high variance, measurements may be unstable)
- **cold_part_view**: bridge=795.6% of algo (FFI overhead may distort results)
- **index_cold**: CV=20.8% (high variance, measurements may be unstable)
- **index_cold**: bridge=97.9% of algo (FFI overhead may distort results)
- **index_open**: CV=37.6% (high variance, measurements may be unstable)
- **index_open**: bridge=2838.2% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=21.9% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1322.3% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=124.7% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=152.0% (high variance, measurements may be unstable)
- **index_warm_rollover**: worst_20/best_20 = 13.5x (possible bimodal distribution)
- **index_warm_rollover**: bridge=140.5% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=104.7% of algo (FFI overhead may distort results)
- **registry_check**: CV=21.2% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=21.5% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=103.1% of algo (FFI overhead may distort results)
