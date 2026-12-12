# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_close dominates: 12% faster than the next best (index_part_sources)

cold_part_close (21.23 us) leads index_part_sources (23.80 us) by 12%, a clear separation rather than a photo finish. CV 17.3%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_close beats baseline by 99% (significant)

cold_part_close is -1.69 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 2893.6x slower than the field

ref_check (61.44 ms) is 2893.6x the fastest (21.23 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_part_sources shows alternating (throttle bounce) (autocorr -0.67)

index_part_sources's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_close, index_part_sources, cold_part_read, index_open, cold_part_view, lint_open_bare, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, index_warm_churned, index_warm_rollover, registry_index_warm, index_cold, registry_check} vs {ref_index_warm, ref_check} (2395% apart)

The field splits into a fast tier {cold_part_close, index_part_sources, cold_part_read, index_open, cold_part_view, lint_open_bare, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, index_warm_churned, index_warm_rollover, registry_index_warm, index_cold, registry_check} and a slow tier {ref_index_warm, ref_check} with a 2395% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 2893.6x the fastest

Fastest cold_part_close (21.23 us) to slowest ref_check (61.44 ms): 2893.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 5.2x its best-20%

lint_open_bare's best 20% of batches run at 56.83 us but its worst 20% at 297.55 us (5.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_close** at 21233.1 ns median (-98.8% vs baseline)
- 13 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 2893.59x (fastest 21233.1 ns, slowest 61439945.6 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04bdf8a1ab817 |
| Counter frequency | 2300289928 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 449121ns | 448742ns | 417627ns | 446298ns | 489084ns | -75.35% |
| cold_part_close | 21778ns | 22419ns | 14609ns | 21978ns | 28349ns | -98.80% |
| cold_part_config | 333359ns | 357143ns | 247533ns | 343120ns | 389898ns | -81.70% |
| cold_part_gather | 264614ns | 240214ns | 221950ns | 253180ns | 341582ns | -85.48% |
| cold_part_parse | 225930ns | 214516ns | 197540ns | 220561ns | 270430ns | -87.60% |
| cold_part_read | 45987ns | 41165ns | 35736ns | 41453ns | 69839ns | -97.48% |
| cold_part_view | 94773ns | 81980ns | 78305ns | 91943ns | 119733ns | -94.80% |
| index_cold | 1737084ns | 1620399ns | 1467735ns | 1632738ns | 2319469ns | -4.66% |
| index_open | 87746ns | 78698ns | 73920ns | 79918ns | 125058ns | -95.18% |
| index_part_sources | 40072ns | 29739ns | 20832ns | 33847ns | 77986ns | -97.80% |
| index_warm_churned | 1425722ns | 1319224ns | 1239980ns | 1323169ns | 1919124ns | -21.75% |
| index_warm_open | 1144420ns | 1126305ns | 1095932ns | 1137612ns | 1213331ns | -37.19% |
| index_warm_rollover | 1454939ns | 1361857ns | 1236757ns | 1364074ns | 1945717ns | -20.15% |
| lint_open_bare | 167387ns | 145560ns | 58365ns | 159908ns | 298846ns | -90.81% |
| ref_check | 62235876ns | 61443485ns | 55976610ns | 61486665ns | 70742778ns | +3315.70% |
| ref_index_warm | 42571793ns | 42783967ns | 36601708ns | 42715807ns | 48109835ns | +2236.47% |
| registry_check | 1822054ns | 1723311ns | 1327405ns | 1780239ns | 2442151ns | base |
| registry_index_warm | 1702351ns | 1346276ns | 1186680ns | 1378640ns | 3189156ns | -6.57% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 446623ns | 416510ns | 485266ns | -75.46% | 0.000 |
| cold_part_close | 19445ns | 13994ns | 23195ns | -98.93% | 0.005 |
| cold_part_config | 331528ns | 247324ns | 388886ns | -81.78% | 0.000 |
| cold_part_gather | 263114ns | 221541ns | 339360ns | -85.54% | 0.000 |
| cold_part_parse | 224371ns | 197236ns | 267703ns | -87.67% | 0.000 |
| cold_part_read | 44619ns | 35271ns | 67570ns | -97.55% | 0.002 |
| cold_part_view | 92840ns | 76643ns | 116887ns | -94.90% | 0.001 |
| index_cold | 1735308ns | 1466541ns | 2316511ns | -4.63% | 0.000 |
| index_open | 86520ns | 72512ns | 124110ns | -95.25% | 0.001 |
| index_part_sources | 38223ns | 20655ns | 74165ns | -97.90% | 0.003 |
| index_warm_churned | 1423009ns | 1237467ns | 1915263ns | -21.80% | 0.000 |
| index_warm_open | 1143152ns | 1094536ns | 1212282ns | -37.18% | 0.000 |
| index_warm_rollover | 1451773ns | 1235625ns | 1943466ns | -20.22% | 0.000 |
| lint_open_bare | 165747ns | 56826ns | 297548ns | -90.89% | 0.001 |
| ref_check | 62231566ns | 55972262ns | 70739143ns | +3320.04% | 0.000 |
| ref_index_warm | 42568412ns | 36598494ns | 48106814ns | +2239.42% | 0.000 |
| registry_check | 1819617ns | 1325234ns | 2438953ns | base | 0.000 |
| registry_index_warm | 1701173ns | 1185465ns | 3187745ns | -6.51% | 0.000 |

## Performance model

- Peak throughput: **0.007 Gops/s** (cold_part_close; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 3.1% |
| cold_part_close | 0.005 | 65.9% |
| cold_part_config | 0.000 | 4.0% |
| cold_part_gather | 0.000 | 5.8% |
| cold_part_parse | 0.000 | 6.5% |
| cold_part_read | 0.002 | 34.4% |
| cold_part_view | 0.001 | 17.5% |
| index_cold | 0.000 | 0.9% |
| index_open | 0.001 | 18.2% |
| index_part_sources | 0.004 | 58.8% |
| index_warm_churned | 0.000 | 1.1% |
| index_warm_open | 0.000 | 1.2% |
| index_warm_rollover | 0.000 | 1.0% |
| lint_open_bare | 0.001 | 9.8% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.8% |
| registry_index_warm | 0.000 | 1.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 449121ns | 449121ns | -75.35% |
| cold_part_close | 21778ns | 21778ns | -98.80% |
| cold_part_config | 333359ns | 333359ns | -81.70% |
| cold_part_gather | 264614ns | 264614ns | -85.48% |
| cold_part_parse | 225930ns | 225930ns | -87.60% |
| cold_part_read | 45987ns | 45987ns | -97.48% |
| cold_part_view | 94773ns | 94773ns | -94.80% |
| index_cold | 1737084ns | 1737084ns | -4.66% |
| index_open | 87746ns | 87746ns | -95.18% |
| index_part_sources | 40072ns | 40072ns | -97.80% |
| index_warm_churned | 1425722ns | 1425722ns | -21.75% |
| index_warm_open | 1144420ns | 1144420ns | -37.19% |
| index_warm_rollover | 1454939ns | 1454939ns | -20.15% |
| lint_open_bare | 167387ns | 167387ns | -90.81% |
| ref_check | 62235876ns | 62235876ns | +3315.70% |
| ref_index_warm | 42571793ns | 42571793ns | +2236.47% |
| registry_check | 1822054ns | 1822054ns | base |
| registry_index_warm | 1702351ns | 1702351ns | -6.57% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1714424ns | base | --- | [1375808, 2308547] | --- | --- | --- | --- |
| cold_part_check | 448125ns | -1194796.8ns (-69.7%) | [-1838103, -961294]ns | [418475, 467089] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 21233ns | -1691402.7ns (-98.7%) | [-2281050, -1364212]ns | [14212, 22276] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 350662ns | -1427888.7ns (-83.3%) | [-1878353, -1022792]ns | [253639, 372674] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 239868ns | -1486267.6ns (-86.7%) | [-1966378, -1069810]ns | [226299, 326171] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 214120ns | -1476405.5ns (-86.1%) | [-2080876, -1189421]ns | [208272, 221385] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 40728ns | -1626810.1ns (-94.9%) | [-2246320, -1359341]ns | [37984, 40898] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 79794ns | -1636689.2ns (-95.5%) | [-2140006, -1306459]ns | [78209, 115665] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 1617831ns | no significant difference | [-239408, +162489]ns | [1525237, 2260033] | no | 0.6072 | 0.6072 | 0 |
| index_open | 76923ns | -1638715.3ns (-95.6%) | [-2173556, -1320954]ns | [75027, 82115] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 23800ns | -1657092.8ns (-96.7%) | [-2234576, -1373467]ns | [21890, 58098] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 1316840ns | -323736.8ns (-18.9%) | [-821373, -73697]ns | [1268102, 1412974] | YES | 0.0011 | 0.0010 | 0 |
| index_warm_open | 1125329ns | -547358.5ns (-31.9%) | [-1183218, -225493]ns | [1115925, 1167066] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 1339881ns | -310838.2ns (-18.1%) | [-782380, -117844]ns | [1239987, 1473290] | YES | 0.0011 | 0.0010 | 0 |
| lint_open_bare | 142902ns | -1571522.3ns (-91.7%) | [-2203220, -1112834]ns | [59065, 294923] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 61439946ns | +59204204.9ns (+3453.3%) | [+56750576, +64282187]ns | [59014705, 62411688] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 42780582ns | +40225744.2ns (+2346.3%) | [+38032975, +44424524]ns | [39790856, 45920792] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 1344777ns | no significant difference | [-1070416, +374442]ns | [1215766, 1770156] | no | 0.3206 | 0.3018 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 1375808ns | -69.6% | -98.4% | -72.9% | -76.3% | -83.9% | -97.2% | -94.3% | +10.9% | -94.5% | -98.4% | -6.2% | -16.3% | -9.9% | -78.6% | +4189.5% | +2792.2% | +28.7% |
| 1 | 2 | 1714424ns | -72.8% | -98.7% | -85.2% | -86.8% | -87.9% | -97.6% | -95.4% | -5.3% | -95.5% | -96.6% | -26.0% | -31.9% | -21.8% | -91.7% | +3370.0% | +2578.5% | -29.1% |
| 1 | 3 | 2308547ns | -80.6% | -99.4% | -84.6% | -90.2% | -90.7% | -98.2% | -95.0% | -2.1% | -96.4% | -99.1% | -38.8% | -51.7% | -36.2% | -97.4% | +2603.5% | +1652.6% | -47.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.423 | moderate- |
| cold_part_close | -0.146 | ok |
| cold_part_config | -0.656 | HIGH- (thermal bounce) |
| cold_part_gather | -0.169 | ok |
| cold_part_parse | -0.463 | moderate- |
| cold_part_read | -0.190 | ok |
| cold_part_view | -0.164 | ok |
| index_cold | -0.101 | ok |
| index_open | -0.045 | ok |
| index_part_sources | -0.667 | HIGH- (thermal bounce) |
| index_warm_churned | -0.257 | moderate- |
| index_warm_open | -0.356 | moderate- |
| index_warm_rollover | -0.005 | ok |
| lint_open_bare | -0.018 | ok |
| ref_check | -0.098 | ok |
| ref_index_warm | -0.660 | HIGH- (thermal bounce) |
| registry_check | -0.016 | ok |
| registry_index_warm | -0.168 | ok |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 2/3, lost 1/3
- **index_open**: won 3/3, lost 0/3
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 1580670.2ns | 446623.2ns | 353.9% | HIGH |
| cold_part_close | 1136037.8ns | 19445.0ns | 5842.3% | HIGH |
| cold_part_config | 34263.2ns | 331528.3ns | 10.3% | HIGH |
| cold_part_gather | 662899.8ns | 263113.9ns | 251.9% | HIGH |
| cold_part_parse | 403530.2ns | 224370.7ns | 179.8% | HIGH |
| cold_part_read | 367317.9ns | 44618.6ns | 823.2% | HIGH |
| cold_part_view | 1035345.8ns | 92840.3ns | 1115.2% | HIGH |
| index_cold | 2495551.8ns | 1735308.3ns | 143.8% | HIGH |
| index_open | 2871045.2ns | 86519.6ns | 3318.4% | HIGH |
| index_part_sources | 311082.2ns | 38223.1ns | 813.9% | HIGH |
| index_warm_churned | 20412580.5ns | 1423008.6ns | 1434.5% | HIGH |
| index_warm_open | 1915891.2ns | 1143151.5ns | 167.6% | HIGH |
| index_warm_rollover | 2421142.5ns | 1451773.3ns | 166.8% | HIGH |
| lint_open_bare | 3571704.4ns | 165747.4ns | 2154.9% | HIGH |
| ref_check | 1650.9ns | 62231565.5ns | 0.0% |  |
| ref_index_warm | 40646403.9ns | 42568412.0ns | 95.5% | HIGH |
| registry_check | 521.1ns | 1819617.3ns | 0.0% |  |
| registry_index_warm | 1454182.9ns | 1701172.8ns | 85.5% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 416510.5-485266.0 ns)
  416510.5 |########################################
  419948.2 |
  423386.0 |#############
  426823.8 |
  430261.6 |
  433699.3 |
  437137.1 |#############
  440574.9 |#############
  444012.7 |
  447450.4 |##########################
  450888.2 |#############
  454326.0 |
  457763.8 |##########################
  461201.5 |
  464639.3 |#############
  468077.1 |#############
  471514.9 |
  474952.6 |
  478390.4 |
  481828.2 |
  (1 below, 1 above range)

cold_part_close (n=15, range 13993.8-23194.9 ns)
  13993.8 |#############
  14453.9 |#############
  14913.9 |#############
  15374.0 |
  15834.0 |
  16294.1 |
  16754.1 |
  17214.2 |
  17674.3 |
  18134.3 |
  18594.4 |
  19054.4 |
  19514.5 |
  19974.5 |#############
  20434.6 |#############
  20894.6 |#############
  21354.7 |
  21814.8 |########################################
  22274.8 |##########################
  22734.9 |#############
  (2 below, 1 above range)

cold_part_config (n=15, range 247323.6-388886.4 ns)
  247323.6 |####################
  254401.8 |
  261479.9 |####################
  268558.0 |
  275636.2 |
  282714.3 |####################
  289792.5 |
  296870.6 |
  303948.7 |
  311026.9 |
  318105.0 |
  325183.1 |
  332261.3 |
  339339.4 |####################
  346417.5 |########################################
  353495.7 |####################
  360573.8 |####################
  367652.0 |########################################
  374730.1 |########################################
  381808.2 |
  (2 below, 1 above range)

cold_part_gather (n=15, range 221540.6-339359.7 ns)
  221540.6 |########################################
  227431.6 |########
  233322.5 |
  239213.5 |########
  245104.4 |
  250995.4 |########
  256886.3 |########
  262777.3 |
  268668.2 |
  274559.2 |
  280450.1 |
  286341.1 |########
  292232.1 |
  298123.0 |
  304014.0 |
  309904.9 |
  315795.9 |########
  321686.8 |########
  327577.8 |
  333468.7 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 197236.5-267703.1 ns)
  197236.5 |
  200759.8 |########################################
  204283.2 |####################
  207806.5 |########################################
  211329.8 |####################
  214853.2 |
  218376.5 |####################
  221899.8 |
  225423.2 |
  228946.5 |####################
  232469.8 |####################
  235993.1 |
  239516.5 |########################################
  243039.8 |
  246563.1 |####################
  250086.5 |
  253609.8 |
  257133.1 |
  260656.5 |
  264179.8 |
  (2 below, 1 above range)

cold_part_read (n=15, range 35271.5-67570.2 ns)
  35271.5 |####################
  36886.4 |##############################
  38501.3 |
  40116.3 |########################################
  41731.2 |##########
  43346.1 |##########
  44961.1 |
  46576.0 |
  48190.9 |
  49805.9 |
  51420.8 |##########
  53035.8 |
  54650.7 |
  56265.6 |
  57880.6 |
  59495.5 |
  61110.4 |##########
  62725.4 |
  64340.3 |
  65955.2 |
  (1 below, 1 above range)

cold_part_view (n=15, range 76642.8-116887.4 ns)
  76642.8 |########################################
  78655.0 |################
  80667.3 |
  82679.5 |
  84691.7 |
  86704.0 |
  88716.2 |
  90728.4 |
  92740.7 |
  94752.9 |
  96765.1 |
  98777.3 |
  100789.6 |
  102801.8 |
  104814.0 |
  106826.3 |
  108838.5 |########
  110850.7 |
  112863.0 |################
  114875.2 |########
  (2 below, 2 above range)

index_cold (n=15, range 1466541.0-2316511.2 ns)
  1466541.0 |#############
  1509039.5 |########################################
  1551538.0 |#############
  1594036.6 |########################################
  1636535.1 |
  1679033.6 |
  1721532.1 |
  1764030.6 |#############
  1806529.1 |
  1849027.6 |#############
  1891526.1 |
  1934024.6 |
  1976523.1 |
  2019021.6 |
  2061520.1 |
  2104018.6 |
  2146517.1 |
  2189015.6 |
  2231514.2 |#############
  2274012.7 |#############
  (2 below, 1 above range)

index_open (n=15, range 72512.3-124109.8 ns)
  72512.3 |##############################
  75092.2 |########################################
  77672.1 |
  80251.9 |####################
  82831.8 |
  85411.7 |##########
  87991.6 |##########
  90571.4 |
  93151.3 |
  95731.2 |##########
  98311.1 |
  100890.9 |
  103470.8 |
  106050.7 |
  108630.6 |
  111210.4 |
  113790.3 |
  116370.2 |
  118950.1 |
  121529.9 |
  (2 below, 1 above range)

index_part_sources (n=15, range 20654.9-74165.0 ns)
  20654.9 |########################################
  23330.4 |######
  26005.9 |
  28681.4 |
  31357.0 |
  34032.5 |######
  36708.0 |
  39383.5 |######
  42059.0 |######
  44734.5 |
  47410.0 |
  50085.5 |
  52761.0 |
  55436.5 |#############
  58112.0 |
  60787.5 |
  63463.0 |######
  66138.5 |
  68814.0 |
  71489.5 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 1237466.9-1915263.4 ns)
  1237466.9 |########################################
  1271356.8 |####################
  1305246.6 |####################
  1339136.4 |##########
  1373026.2 |##########
  1406916.1 |####################
  1440805.9 |
  1474695.7 |##########
  1508585.5 |
  1542475.4 |
  1576365.2 |
  1610255.0 |
  1644144.8 |
  1678034.7 |
  1711924.5 |
  1745814.3 |
  1779704.1 |
  1813594.0 |
  1847483.8 |
  1881373.6 |
  (1 below, 1 above range)

index_warm_open (n=15, range 1094536.2-1212282.3 ns)
  1094536.2 |########################################
  1100423.5 |
  1106310.8 |#############
  1112198.1 |#############
  1118085.4 |#############
  1123972.7 |#############
  1129860.0 |
  1135747.3 |
  1141634.6 |
  1147521.9 |#############
  1153409.2 |
  1159296.6 |#############
  1165183.9 |#############
  1171071.2 |
  1176958.5 |########################################
  1182845.8 |
  1188733.1 |
  1194620.4 |
  1200507.7 |
  1206395.0 |
  (1 below, 1 above range)

index_warm_rollover (n=15, range 1235625.0-1943466.5 ns)
  1235625.0 |########################################
  1271017.1 |#############
  1306409.1 |##########################
  1341801.2 |
  1377193.3 |##########################
  1412585.4 |
  1447977.4 |#############
  1483369.5 |##########################
  1518761.6 |
  1554153.7 |
  1589545.8 |
  1624937.8 |
  1660329.9 |
  1695722.0 |
  1731114.0 |
  1766506.1 |
  1801898.2 |
  1837290.3 |#############
  1872682.4 |
  1908074.4 |
  (2 below, 1 above range)

lint_open_bare (n=15, range 56826.0-297547.5 ns)
  56826.0 |########################################
  68862.1 |
  80898.2 |
  92934.3 |
  104970.3 |
  117006.4 |
  129042.5 |####################
  141078.5 |##########
  153114.6 |####################
  165150.7 |
  177186.8 |
  189222.8 |
  201258.9 |
  213295.0 |
  225331.1 |
  237367.1 |
  249403.2 |
  261439.3 |
  273475.4 |####################
  285511.4 |##########
  (1 below, 2 above range)

ref_check (n=15, range 55972261.6-70739143.5 ns)
  55972261.6 |####################
  56710605.7 |
  57448949.8 |
  58187293.9 |########################################
  58925638.0 |########################################
  59663982.1 |####################
  60402326.2 |
  61140670.3 |########################################
  61879014.4 |####################
  62617358.5 |
  63355702.5 |
  64094046.6 |
  64832390.7 |####################
  65570734.8 |####################
  66309078.9 |
  67047423.0 |####################
  67785767.1 |
  68524111.2 |####################
  69262455.3 |
  70000799.4 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 36598493.7-48106814.1 ns)
  36598493.7 |
  37173909.7 |
  37749325.7 |
  38324741.8 |
  38900157.8 |####################
  39475573.8 |########################################
  40050989.8 |########################################
  40626405.8 |
  41201821.9 |
  41777237.9 |
  42352653.9 |####################
  42928069.9 |####################
  43503485.9 |
  44078902.0 |
  44654318.0 |
  45229734.0 |####################
  45805150.0 |########################################
  46380566.0 |####################
  46955982.1 |####################
  47531398.1 |
  (2 below, 1 above range)

registry_check (n=15, range 1325234.1-2438952.6 ns)
  1325234.1 |####################
  1380920.0 |########################################
  1436605.9 |
  1492291.8 |
  1547977.8 |########################################
  1603663.7 |
  1659349.6 |####################
  1715035.6 |
  1770721.5 |####################
  1826407.4 |
  1882093.3 |
  1937779.3 |
  1993465.2 |####################
  2049151.1 |
  2104837.0 |
  2160523.0 |
  2216208.9 |####################
  2271894.8 |########################################
  2327580.7 |
  2383266.7 |
  (2 below, 2 above range)

registry_index_warm (n=15, range 1185464.9-3187744.9 ns)
  1185464.9 |########################################
  1285578.9 |########################
  1385692.9 |
  1485806.9 |
  1585920.9 |
  1686034.9 |########################
  1786148.9 |
  1886262.9 |
  1986376.9 |
  2086490.9 |
  2186604.9 |
  2286718.9 |
  2386832.9 |
  2486946.9 |
  2587060.9 |
  2687174.9 |########
  2787288.9 |
  2887402.9 |
  2987516.9 |
  3087630.9 |
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=344.9% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=5813.8% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=272.7% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=162.7% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=30.2% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=910.7% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=1171.1% of algo (FFI overhead may distort results)
- **index_cold**: bridge=136.9% of algo (FFI overhead may distort results)
- **index_open**: CV=32.0% (high variance, measurements may be unstable)
- **index_open**: bridge=3140.1% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=58.5% (high variance, measurements may be unstable)
- **index_part_sources**: worst_20/best_20 = 3.6x (possible bimodal distribution)
- **index_part_sources**: bridge=1155.4% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=26.7% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1497.2% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=167.7% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=21.7% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=173.0% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=57.7% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 5.2x (possible bimodal distribution)
- **lint_open_bare**: bridge=2344.0% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=91.8% of algo (FFI overhead may distort results)
- **registry_check**: CV=24.0% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=57.8% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=94.5% of algo (FFI overhead may distort results)
