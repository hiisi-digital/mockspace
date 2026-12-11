# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 439% faster than the next best (index_part_sources)

lint_open_bare (48.66 us) leads index_part_sources (262.18 us) by 439%, a clear separation rather than a photo finish. CV 17.1%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -117.73 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 18446.2x slower than the field

ref_check (897.65 ms) is 18446.2x the fastest (48.66 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_part_sources shows alternating (throttle bounce) (autocorr -0.67)

index_part_sources's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 18446.2x the fastest

Fastest lint_open_bare (48.66 us) to slowest ref_check (897.65 ms): 18446.2x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_part_sources is inconsistent: worst-20% is 2.3x its best-20%

index_part_sources's best 20% of batches run at 239.58 us but its worst 20% at 540.14 us (2.3x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 48663.2 ns median (-100.0% vs baseline)
- 14 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 18446.15x (fastest 48663.2 ns, slowest 897648762.5 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04fb62d5187c9 |
| Counter frequency | 2300214458 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 36454741ns | 35679981ns | 34874713ns | 36054137ns | 39236581ns | -69.39% |
| cold_part_close | 3655615ns | 3516123ns | 3266328ns | 3500420ns | 4510487ns | -96.93% |
| cold_part_config | 355881ns | 341650ns | 259011ns | 341203ns | 496788ns | -99.70% |
| cold_part_gather | 31752067ns | 31851107ns | 29819130ns | 31559658ns | 34262231ns | -73.34% |
| cold_part_parse | 25054950ns | 25048200ns | 24651494ns | 25038287ns | 25508396ns | -78.96% |
| cold_part_read | 839815ns | 837896ns | 678283ns | 811778ns | 1085459ns | -99.29% |
| cold_part_view | 11968703ns | 11452103ns | 10768181ns | 11717530ns | 13922744ns | -89.95% |
| index_cold | 132914100ns | 128491178ns | 119642666ns | 129568227ns | 156223154ns | +11.61% |
| index_open | 2030592ns | 1936443ns | 1743337ns | 1982673ns | 2461603ns | -98.29% |
| index_part_sources | 335049ns | 262438ns | 239864ns | 296785ns | 545028ns | -99.72% |
| index_warm_churned | 100858699ns | 100823530ns | 91993743ns | 100732597ns | 110101962ns | -15.31% |
| index_warm_open | 92702109ns | 92047382ns | 87685964ns | 92361137ns | 98741168ns | -22.16% |
| index_warm_rollover | 104857436ns | 105735312ns | 96069191ns | 105589054ns | 111450825ns | -11.95% |
| lint_open_bare | 54493ns | 52895ns | 46474ns | 52471ns | 68578ns | -99.95% |
| ref_check | 864698596ns | 897653460ns | 785120926ns | 867537314ns | 935760110ns | +626.09% |
| ref_index_warm | 137849477ns | 141186917ns | 127364763ns | 138659475ns | 145904195ns | +15.75% |
| registry_check | 119090115ns | 117773903ns | 112832543ns | 118605824ns | 126800558ns | base |
| registry_index_warm | 103671463ns | 105096555ns | 94142828ns | 104691188ns | 110140922ns | -12.95% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 36448802ns | 34869532ns | 39227539ns | -69.39% | 0.000 |
| cold_part_close | 3649458ns | 3262977ns | 4497859ns | -96.94% | 0.003 |
| cold_part_config | 352865ns | 258567ns | 488591ns | -99.70% | 0.028 |
| cold_part_gather | 31745931ns | 29811682ns | 34257776ns | -73.34% | 0.000 |
| cold_part_parse | 25049550ns | 24647171ns | 25502037ns | -78.96% | 0.000 |
| cold_part_read | 836626ns | 677055ns | 1080515ns | -99.30% | 0.012 |
| cold_part_view | 11959838ns | 10760918ns | 13913994ns | -89.96% | 0.001 |
| index_cold | 132910614ns | 119639696ns | 156218696ns | +11.61% | 0.000 |
| index_open | 2026568ns | 1739927ns | 2456558ns | -98.30% | 0.005 |
| index_part_sources | 332582ns | 239584ns | 540137ns | -99.72% | 0.030 |
| index_warm_churned | 100854368ns | 91989339ns | 110097210ns | -15.31% | 0.000 |
| index_warm_open | 92698666ns | 87682545ns | 98737127ns | -22.16% | 0.000 |
| index_warm_rollover | 104853702ns | 96065709ns | 111446170ns | -11.95% | 0.000 |
| lint_open_bare | 50878ns | 43027ns | 64582ns | -99.96% | 0.197 |
| ref_check | 864691785ns | 785113788ns | 935755907ns | +626.13% | 0.000 |
| ref_index_warm | 137845587ns | 127360789ns | 145899703ns | +15.76% | 0.000 |
| registry_check | 119081429ns | 112825156ns | 126797108ns | base | 0.000 |
| registry_index_warm | 103666968ns | 94138956ns | 110135630ns | -12.94% | 0.000 |

## Performance model

- Peak throughput: **0.232 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.1% |
| cold_part_close | 0.003 | 1.2% |
| cold_part_config | 0.029 | 12.7% |
| cold_part_gather | 0.000 | 0.1% |
| cold_part_parse | 0.000 | 0.2% |
| cold_part_read | 0.012 | 5.1% |
| cold_part_view | 0.001 | 0.4% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.005 | 2.2% |
| index_part_sources | 0.038 | 16.4% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.205 | 88.4% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 36454741ns | 36454741ns | -69.39% |
| cold_part_close | 3655615ns | 3655615ns | -96.93% |
| cold_part_config | 355881ns | 355881ns | -99.70% |
| cold_part_gather | 31752067ns | 31752067ns | -73.34% |
| cold_part_parse | 25054950ns | 25054950ns | -78.96% |
| cold_part_read | 839815ns | 839815ns | -99.29% |
| cold_part_view | 11968703ns | 11968703ns | -89.95% |
| index_cold | 132914100ns | 132914100ns | +11.61% |
| index_open | 2030592ns | 2030592ns | -98.29% |
| index_part_sources | 335049ns | 335049ns | -99.72% |
| index_warm_churned | 100858699ns | 100858699ns | -15.31% |
| index_warm_open | 92702109ns | 92702109ns | -22.16% |
| index_warm_rollover | 104857436ns | 104857436ns | -11.95% |
| lint_open_bare | 54493ns | 54493ns | -99.95% |
| ref_check | 864698596ns | 864698596ns | +626.09% |
| ref_index_warm | 137849477ns | 137849477ns | +15.75% |
| registry_check | 119090115ns | 119090115ns | base |
| registry_index_warm | 103671463ns | 103671463ns | -12.95% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 117769830ns | base | --- | [113683433, 122193702] | --- | --- | --- | --- |
| cold_part_check | 35666376ns | -81960029.0ns (-69.6%) | [-84133504, -79064458]ns | [35191327, 38309363] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 3513526ns | -114209091.1ns (-97.0%) | [-118540071, -112193822]ns | [3357072, 3579806] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 339597ns | -117430233.4ns (-99.7%) | [-120271175, -115463854]ns | [263051, 398153] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 31846794ns | -87696019.2ns (-74.5%) | [-90171536, -83728752]ns | [30354092, 32822663] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 25036986ns | -92723665.4ns (-78.7%) | [-97005240, -91805161]ns | [24827875, 25188462] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 836764ns | -117072445.9ns (-99.4%) | [-121521089, -115739019]ns | [697384, 1010736] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 11449887ns | -106241113.5ns (-90.2%) | [-108562802, -103952906]ns | [11219127, 13632108] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 128487832ns | no significant difference | [-134811, +26718290]ns | [121029369, 142505354] | no | 0.1185 | 0.1185 | 0 |
| index_open | 1933408ns | -115864854.4ns (-98.4%) | [-118738380, -114399402]ns | [1886908, 2193928] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 262176ns | -117524701.6ns (-99.8%) | [-120392246, -116224692]ns | [245648, 502976] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 100820835ns | -18390166.0ns (-15.6%) | [-22849312, -12450051]ns | [93979345, 108221737] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_open | 92043812ns | -27270617.8ns (-23.2%) | [-28735296, -20738528]ns | [90042629, 94813509] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 105730618ns | -14296917.3ns (-12.1%) | [-17211842, -11582630]ns | [97023108, 108693171] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 48663ns | -117726554.2ns (-100.0%) | [-120619043, -116414003]ns | [44573, 48711] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 897648762ns | +778476435.8ns (+661.0%) | [+674121100, +796694389]ns | [787804533, 910120058] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 141183112ns | +20657483.7ns (+17.5%) | [+12992685, +26000744]ns | [133729666, 144219804] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 105091107ns | -14116596.2ns (-12.0%) | [-20148868, -10722925]ns | [101491604, 108809698] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 122193702ns | -68.6% | -97.1% | -99.7% | -73.9% | -79.4% | -99.4% | -88.8% | -1.0% | -98.4% | -99.8% | -11.4% | -22.4% | -11.0% | -100.0% | +585.1% | +18.0% | -11.0% |
| 1 | 2 | 119799880ns | -70.6% | -97.2% | -99.8% | -74.7% | -79.1% | -99.2% | -90.6% | +6.3% | -98.4% | -99.6% | -21.6% | -24.8% | -11.7% | -100.0% | +659.7% | +11.8% | -15.3% |
| 1 | 3 | 113683433ns | -69.0% | -97.0% | -99.7% | -71.1% | -78.2% | -99.4% | -90.1% | +25.4% | -98.1% | -99.8% | -12.2% | -17.7% | -14.7% | -100.0% | +593.0% | +17.6% | -8.7% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.167 | ok |
| cold_part_close | -0.163 | ok |
| cold_part_config | -0.663 | HIGH- (thermal bounce) |
| cold_part_gather | -0.570 | HIGH- (thermal bounce) |
| cold_part_parse | -0.006 | ok |
| cold_part_read | -0.662 | HIGH- (thermal bounce) |
| cold_part_view | -0.181 | ok |
| index_cold | -0.035 | ok |
| index_open | -0.195 | ok |
| index_part_sources | -0.667 | HIGH- (thermal bounce) |
| index_warm_churned | -0.435 | moderate- |
| index_warm_open | -0.624 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.050 | ok |
| lint_open_bare | -0.161 | ok |
| ref_check | -0.560 | HIGH- (thermal bounce) |
| ref_index_warm | -0.159 | ok |
| registry_check | -0.040 | ok |
| registry_index_warm | -0.368 | moderate- |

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
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 90194246.7ns | 36448802.3ns | 247.5% | HIGH |
| cold_part_close | 68685264.5ns | 3649457.9ns | 1882.1% | HIGH |
| cold_part_config | 425741.1ns | 352865.4ns | 120.7% | HIGH |
| cold_part_gather | 48166968.1ns | 31745930.6ns | 151.7% | HIGH |
| cold_part_parse | 7063938.2ns | 25049549.9ns | 28.2% | HIGH |
| cold_part_read | 346889.9ns | 836626.0ns | 41.5% | HIGH |
| cold_part_view | 74509809.4ns | 11959838.3ns | 623.0% | HIGH |
| index_cold | 104261377.1ns | 132910613.9ns | 78.4% | HIGH |
| index_open | 194088291.9ns | 2026568.0ns | 9577.2% | HIGH |
| index_part_sources | 361150.6ns | 332582.1ns | 108.6% | HIGH |
| index_warm_churned | 1230391076.2ns | 100854367.6ns | 1220.0% | HIGH |
| index_warm_open | 108589858.6ns | 92698665.7ns | 117.1% | HIGH |
| index_warm_rollover | 138242869.1ns | 104853702.0ns | 131.8% | HIGH |
| lint_open_bare | 204074336.7ns | 50878.4ns | 401102.2% | HIGH |
| ref_check | 1741.3ns | 864691784.7ns | 0.0% |  |
| ref_index_warm | 138233059.9ns | 137845586.8ns | 100.3% | HIGH |
| registry_check | 1777.3ns | 119081429.3ns | 0.0% |  |
| registry_index_warm | 106625814.9ns | 103666968.5ns | 102.9% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 34869531.5-39227539.2 ns)
  34869531.5 |
  35087431.9 |########################################
  35305332.3 |##########
  35523232.6 |##############################
  35741133.0 |
  35959033.4 |
  36176933.8 |
  36394834.2 |
  36612734.6 |
  36830634.9 |
  37048535.3 |
  37266435.7 |
  37484336.1 |
  37702236.5 |
  37920136.9 |##########
  38138037.2 |####################
  38355937.6 |
  38573838.0 |
  38791738.4 |
  39009638.8 |##########
  (2 below, 1 above range)

cold_part_close (n=15, range 3262976.6-4497859.4 ns)
  3262976.6 |##########################
  3324720.8 |########################################
  3386464.9 |
  3448209.0 |
  3509953.2 |########################################
  3571697.3 |##########################
  3633441.5 |##########################
  3695185.6 |
  3756929.7 |
  3818673.9 |
  3880418.0 |
  3942162.2 |
  4003906.3 |
  4065650.4 |
  4127394.6 |
  4189138.7 |#############
  4250882.8 |
  4312627.0 |
  4374371.1 |
  4436115.3 |
  (1 below, 1 above range)

cold_part_config (n=15, range 258567.1-488590.8 ns)
  258567.1 |####################
  270068.3 |########################################
  281569.5 |
  293070.7 |####################
  304571.9 |
  316073.0 |####################
  327574.2 |
  339075.4 |####################
  350576.6 |####################
  362077.8 |
  373579.0 |
  385080.1 |########################################
  396581.3 |####################
  408082.5 |
  419583.7 |
  431084.9 |
  442586.0 |
  454087.2 |####################
  465588.4 |
  477089.6 |####################
  (2 below, 1 above range)

cold_part_gather (n=15, range 29811681.6-34257776.3 ns)
  29811681.6 |####################
  30033986.4 |########################################
  30256291.1 |####################
  30478595.8 |
  30700900.6 |####################
  30923205.3 |####################
  31145510.0 |
  31367814.8 |
  31590119.5 |
  31812424.2 |########################################
  32034728.9 |####################
  32257033.7 |
  32479338.4 |
  32701643.1 |########################################
  32923947.9 |
  33146252.6 |
  33368557.3 |####################
  33590862.1 |
  33813166.8 |
  34035471.5 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 24647170.9-25502036.8 ns)
  24647170.9 |####################
  24689914.2 |####################
  24732657.5 |
  24775400.8 |####################
  24818144.1 |####################
  24860887.4 |
  24903630.7 |
  24946374.0 |####################
  24989117.3 |####################
  25031860.6 |########################################
  25074603.8 |
  25117347.1 |
  25160090.4 |########################################
  25202833.7 |
  25245577.0 |####################
  25288320.3 |####################
  25331063.6 |
  25373806.9 |####################
  25416550.2 |
  25459293.5 |
  (1 below, 1 above range)

cold_part_read (n=15, range 677055.3-1080515.2 ns)
  677055.3 |
  697228.3 |########################################
  717401.3 |##########
  737574.3 |
  757747.3 |
  777920.3 |
  798093.3 |
  818266.3 |##########
  838439.3 |##########
  858612.3 |
  878785.2 |##########
  898958.2 |##########
  919131.2 |##########
  939304.2 |
  959477.2 |
  979650.2 |
  999823.2 |##########
  1019996.2 |
  1040169.2 |
  1060342.2 |##########
  (2 below, 1 above range)

cold_part_view (n=15, range 10760918.0-13913993.6 ns)
  10760918.0 |####################
  10918571.8 |####################
  11076225.6 |########################################
  11233879.3 |########################################
  11391533.1 |########################################
  11549186.9 |
  11706840.7 |####################
  11864494.5 |
  12022148.2 |
  12179802.0 |
  12337455.8 |####################
  12495109.6 |
  12652763.4 |
  12810417.1 |
  12968070.9 |
  13125724.7 |
  13283378.5 |####################
  13441032.3 |
  13598686.0 |####################
  13756339.8 |####################
  (1 below, 1 above range)

index_cold (n=15, range 119639696.4-156218696.2 ns)
  119639696.4 |####################
  121468646.4 |
  123297596.4 |##########
  125126546.4 |
  126955496.4 |########################################
  128784446.4 |##########
  130613396.4 |
  132442346.4 |
  134271296.3 |##########
  136100246.3 |
  137929196.3 |
  139758146.3 |
  141587096.3 |##########
  143416046.3 |##########
  145244996.3 |
  147073946.3 |
  148902896.2 |
  150731846.2 |##########
  152560796.2 |
  154389746.2 |
  (2 below, 1 above range)

index_open (n=15, range 1739927.1-2456558.2 ns)
  1739927.1 |#############
  1775758.7 |
  1811590.2 |#############
  1847421.8 |
  1883253.3 |########################################
  1919084.9 |#############
  1954916.4 |#############
  1990748.0 |
  2026579.5 |
  2062411.1 |#############
  2098242.6 |#############
  2134074.2 |
  2169905.8 |##########################
  2205737.3 |#############
  2241568.9 |
  2277400.4 |
  2313232.0 |
  2349063.5 |
  2384895.1 |
  2420726.6 |
  (2 below, 1 above range)

index_part_sources (n=15, range 239584.3-540137.1 ns)
  239584.3 |########################################
  254611.9 |######
  269639.6 |#############
  284667.2 |
  299694.8 |
  314722.5 |
  329750.1 |
  344777.8 |
  359805.4 |
  374833.1 |
  389860.7 |
  404888.3 |
  419916.0 |#############
  434943.6 |
  449971.3 |
  464998.9 |
  480026.6 |
  495054.2 |######
  510081.8 |
  525109.5 |######
  (1 below, 1 above range)

index_warm_churned (n=15, range 91989338.7-110097209.9 ns)
  91989338.7 |####################
  92894732.3 |
  93800125.8 |####################
  94705519.4 |
  95610913.0 |
  96516306.5 |####################
  97421700.1 |
  98327093.6 |
  99232487.2 |########################################
  100137880.8 |####################
  101043274.3 |####################
  101948667.9 |####################
  102854061.4 |
  103759455.0 |####################
  104664848.5 |
  105570242.1 |
  106475635.7 |
  107381029.2 |########################################
  108286422.8 |
  109191816.3 |####################
  (2 below, 1 above range)

index_warm_open (n=15, range 87682545.0-98737127.3 ns)
  87682545.0 |####################
  88235274.1 |####################
  88788003.2 |####################
  89340732.3 |
  89893461.4 |####################
  90446190.6 |####################
  90998919.7 |
  91551648.8 |########################################
  92104377.9 |
  92657107.0 |
  93209836.2 |####################
  93762565.3 |####################
  94315294.4 |####################
  94868023.5 |####################
  95420752.6 |
  95973481.7 |
  96526210.9 |
  97078940.0 |
  97631669.1 |####################
  98184398.2 |####################
  (1 below, 1 above range)

index_warm_rollover (n=15, range 96065709.3-111446169.7 ns)
  96065709.3 |
  96834732.3 |########################################
  97603755.3 |
  98372778.3 |####################
  99141801.4 |
  99910824.4 |
  100679847.4 |
  101448870.4 |
  102217893.4 |
  102986916.5 |
  103755939.5 |####################
  104524962.5 |########################################
  105293985.5 |####################
  106063008.5 |
  106832031.6 |####################
  107601054.6 |########################################
  108370077.6 |####################
  109139100.6 |
  109908123.7 |
  110677146.7 |########################################
  (1 below, 1 above range)

lint_open_bare (n=15, range 43026.6-64582.2 ns)
  43026.6 |####################
  44104.4 |####################
  45182.2 |####################
  46260.0 |####################
  47337.8 |########################################
  48415.5 |########################################
  49493.3 |
  50571.1 |########################################
  51648.9 |####################
  52726.7 |####################
  53804.4 |
  54882.2 |
  55960.0 |
  57037.8 |
  58115.6 |
  59193.3 |
  60271.1 |
  61348.9 |
  62426.7 |
  63504.5 |
  (1 below, 2 above range)

ref_check (n=15, range 785113788.1-935755906.8 ns)
  785113788.1 |########################################
  792645894.0 |
  800177999.9 |
  807710105.9 |#############
  815242211.8 |
  822774317.8 |#############
  830306423.7 |#############
  837838529.6 |
  845370635.6 |
  852902741.5 |
  860434847.5 |
  867966953.4 |
  875499059.3 |
  883031165.3 |
  890563271.2 |#############
  898095377.1 |#############
  905627483.1 |#############
  913159589.0 |########################################
  920691695.0 |
  928223800.9 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 127360789.5-145899702.7 ns)
  127360789.5 |########################################
  128287735.1 |
  129214680.8 |
  130141626.5 |
  131068572.1 |####################
  131995517.8 |
  132922463.4 |####################
  133849409.1 |####################
  134776354.8 |
  135703300.4 |
  136630246.1 |####################
  137557191.7 |
  138484137.4 |
  139411083.1 |
  140338028.7 |####################
  141264974.4 |########################################
  142191920.1 |####################
  143118865.7 |####################
  144045811.4 |########################################
  144972757.0 |
  (1 below, 1 above range)

registry_check (n=15, range 112825155.5-126797107.6 ns)
  112825155.5 |####################
  113523753.1 |####################
  114222350.7 |
  114920948.3 |
  115619545.9 |####################
  116318143.5 |########################################
  117016741.1 |####################
  117715338.7 |####################
  118413936.3 |
  119112533.9 |####################
  119811131.6 |
  120509729.2 |########################################
  121208326.8 |
  121906924.4 |####################
  122605522.0 |####################
  123304119.6 |
  124002717.2 |
  124701314.8 |
  125399912.4 |
  126098510.0 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 94138955.6-110135629.5 ns)
  94138955.6 |
  94938789.3 |
  95738623.0 |
  96538456.7 |
  97338290.4 |
  98138124.1 |####################
  98937957.8 |####################
  99737791.5 |
  100537625.2 |
  101337458.9 |####################
  102137292.6 |
  102937126.2 |
  103736959.9 |########################################
  104536793.6 |####################
  105336627.3 |
  106136461.0 |########################################
  106936294.7 |####################
  107736128.4 |####################
  108535962.1 |####################
  109335795.8 |####################
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=248.7% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=1932.2% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=23.6% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=127.3% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=151.2% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=28.1% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=37.6% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=653.3% of algo (FFI overhead may distort results)
- **index_cold**: bridge=82.9% of algo (FFI overhead may distort results)
- **index_open**: bridge=9858.6% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=36.3% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=116.4% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1221.3% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=119.3% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=132.0% of algo (FFI overhead may distort results)
- **lint_open_bare**: bridge=411675.8% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=96.8% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=102.2% of algo (FFI overhead may distort results)
