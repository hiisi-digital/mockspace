# registry-cold: the registry check from nothing and through a warm index

16 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_config dominates: 161% faster than the next best (cold_part_read)

cold_part_config (293.36 us) leads cold_part_read (766.53 us) by 161%, a clear separation rather than a photo finish. CV 32.6%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_config beats baseline by 100% (significant)

cold_part_config is -138.63 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 3235.8x slower than the field

ref_check (949.27 ms) is 3235.8x the fastest (293.36 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_read shows alternating (throttle bounce) (autocorr -0.67)

cold_part_read's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_config, cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, index_warm_churned, index_warm_rollover, registry_index_warm, index_cold, registry_check, ref_index_warm} vs {ref_check} (480% apart)

The field splits into a fast tier {cold_part_config, cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, index_warm_churned, index_warm_rollover, registry_index_warm, index_cold, registry_check, ref_index_warm} and a slow tier {ref_check} with a 480% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3235.8x the fastest

Fastest cold_part_config (293.36 us) to slowest ref_check (949.27 ms): 3235.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_parse is inconsistent: worst-20% is 6.4x its best-20%

cold_part_parse's best 20% of batches run at 24.70 ms but its worst 20% at 158.00 ms (6.4x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_config** at 293362.7 ns median (-99.8% vs baseline)
- 10 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 3235.82x (fastest 293362.7 ns, slowest 949268747.8 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f038782b2be9e3 |
| Counter frequency | 2300215174 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 38522368ns | 37522159ns | 35536650ns | 37726131ns | 43896794ns | -78.27% |
| cold_part_close | 4331315ns | 4362746ns | 3422372ns | 4304298ns | 5321312ns | -97.56% |
| cold_part_config | 328208ns | 298705ns | 250683ns | 300368ns | 489256ns | -99.81% |
| cold_part_gather | 35625957ns | 32423558ns | 29684337ns | 33327599ns | 48462652ns | -79.90% |
| cold_part_parse | 58713899ns | 25495266ns | 24703262ns | 36952296ns | 158009343ns | -66.87% |
| cold_part_read | 847796ns | 768186ns | 663320ns | 808851ns | 1149108ns | -99.52% |
| cold_part_view | 12712317ns | 12536918ns | 10586464ns | 12551692ns | 15320045ns | -92.83% |
| index_cold | 135012085ns | 132601380ns | 126682381ns | 134163022ns | 145888977ns | -23.82% |
| index_open | 1991964ns | 1805174ns | 1694456ns | 1819710ns | 2806236ns | -98.88% |
| index_warm_churned | 113677574ns | 111566696ns | 95277762ns | 111604156ns | 138297640ns | -35.86% |
| index_warm_open | 118779605ns | 102858854ns | 91349827ns | 102897983ns | 193854249ns | -32.98% |
| index_warm_rollover | 118215228ns | 114333804ns | 97393552ns | 115419321ns | 147424622ns | -33.30% |
| ref_check | 1089270457ns | 949272597ns | 795121157ns | 992542386ns | 1673603969ns | +514.58% |
| ref_index_warm | 184782517ns | 163678724ns | 142150158ns | 162287153ns | 294900967ns | +4.26% |
| registry_check | 177238123ns | 138889626ns | 115725632ns | 143742739ns | 339236767ns | base |
| registry_index_warm | 119695501ns | 119501352ns | 102204603ns | 119063058ns | 139083729ns | -32.47% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 38516879ns | 35533062ns | 43887491ns | -78.27% | 0.000 |
| cold_part_close | 4325663ns | 3414706ns | 5316948ns | -97.56% | 0.002 |
| cold_part_config | 326545ns | 250306ns | 486855ns | -99.82% | 0.031 |
| cold_part_gather | 35619113ns | 29681073ns | 48458903ns | -79.90% | 0.000 |
| cold_part_parse | 58709494ns | 24700469ns | 158004381ns | -66.87% | 0.000 |
| cold_part_read | 843411ns | 662349ns | 1135016ns | -99.52% | 0.012 |
| cold_part_view | 12706363ns | 10579917ns | 15313358ns | -92.83% | 0.001 |
| index_cold | 135008284ns | 126678551ns | 145885153ns | -23.82% | 0.000 |
| index_open | 1988185ns | 1691190ns | 2802198ns | -98.88% | 0.005 |
| index_warm_churned | 113673335ns | 95273572ns | 138293714ns | -35.86% | 0.000 |
| index_warm_open | 118775368ns | 91346134ns | 193849375ns | -32.98% | 0.000 |
| index_warm_rollover | 118211538ns | 97390308ns | 147420681ns | -33.30% | 0.000 |
| ref_check | 1089264935ns | 795117414ns | 1673598411ns | +514.59% | 0.000 |
| ref_index_warm | 184778453ns | 142146731ns | 294897083ns | +4.26% | 0.000 |
| registry_check | 177232974ns | 115718490ns | 339231684ns | base | 0.000 |
| registry_index_warm | 119691202ns | 102200114ns | 139079328ns | -32.47% | 0.000 |

## Performance model

- Peak throughput: **0.040 Gops/s** (cold_part_config; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.7% |
| cold_part_close | 0.002 | 5.8% |
| cold_part_config | 0.034 | 85.3% |
| cold_part_gather | 0.000 | 0.8% |
| cold_part_parse | 0.000 | 1.0% |
| cold_part_read | 0.013 | 32.7% |
| cold_part_view | 0.001 | 2.0% |
| index_cold | 0.000 | 0.2% |
| index_open | 0.006 | 13.9% |
| index_warm_churned | 0.000 | 0.2% |
| index_warm_open | 0.000 | 0.2% |
| index_warm_rollover | 0.000 | 0.2% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.2% |
| registry_check | 0.000 | 0.2% |
| registry_index_warm | 0.000 | 0.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 38522368ns | 38522368ns | -78.27% |
| cold_part_close | 4331315ns | 4331315ns | -97.56% |
| cold_part_config | 328208ns | 328208ns | -99.81% |
| cold_part_gather | 35625957ns | 35625957ns | -79.90% |
| cold_part_parse | 58713899ns | 58713899ns | -66.87% |
| cold_part_read | 847796ns | 847796ns | -99.52% |
| cold_part_view | 12712317ns | 12712317ns | -92.83% |
| index_cold | 135012085ns | 135012085ns | -23.82% |
| index_open | 1991964ns | 1991964ns | -98.88% |
| index_warm_churned | 113677574ns | 113677574ns | -35.86% |
| index_warm_open | 118779605ns | 118779605ns | -32.98% |
| index_warm_rollover | 118215228ns | 118215228ns | -33.30% |
| ref_check | 1089270457ns | 1089270457ns | +514.58% |
| ref_index_warm | 184782517ns | 184782517ns | +4.26% |
| registry_check | 177238123ns | 177238123ns | base |
| registry_index_warm | 119695501ns | 119695501ns | -32.47% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 138886299ns | base | --- | [118038673, 198655182] | --- | --- | --- | --- |
| cold_part_check | 37518016ns | -102000220.1ns (-73.4%) | [-140543611, -83832359]ns | [37511693, 38999179] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 4350207ns | -134743466.8ns (-97.0%) | [-182337911, -117569103]ns | [3645368, 4778215] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 293363ns | -138634702.5ns (-99.8%) | [-181980140, -121470481]ns | [251596, 419410] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 32416541ns | -94713280.8ns (-68.2%) | [-145320769, -85622132]ns | [29830026, 44173018] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 25492154ns | -90509353.6ns (-65.2%) | [-156093631, -89050939]ns | [24778064, 143795690] | YES | 0.0101 | 0.0074 | 0 |
| cold_part_read | 766534ns | -138204536.7ns (-99.5%) | [-185474231, -122056293]ns | [685311, 1078194] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 12532623ns | -126408464.8ns (-91.0%) | [-166521231, -110416522]ns | [11124818, 14833859] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 132597067ns | no significant difference | [-46214797, +9101563]ns | [131478431, 137353763] | no | 0.6072 | 0.6072 | 0 |
| index_open | 1801010ns | -137223517.2ns (-98.8%) | [-180369079, -121204173]ns | [1716166, 1862123] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 111562977ns | -24154076.3ns (-17.4%) | [-49113208, -3494380]ns | [106468860, 117137870] | YES | 0.0101 | 0.0074 | 0 |
| index_warm_open | 102855787ns | -30464691.7ns (-21.9%) | [-82675140, -19320531]ns | [99635192, 114094077] | YES | 0.0016 | 0.0010 | 0 |
| index_warm_rollover | 114329052ns | no significant difference | [-72359066, +1412517]ns | [101363482, 115471957] | no | 0.1481 | 0.1185 | 0 |
| ref_check | 949268748ns | +767037545.3ns (+552.3%) | [+687867531, +1015461009]ns | [812059435, 1344376657] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 163674600ns | no significant difference | [-39701012, +47113899]ns | [145585422, 182184516] | no | 0.3233 | 0.3018 | 0 |
| registry_index_warm | 119497684ns | no significant difference | [-62733518, +14952029]ns | [108062085, 133632031] | no | 0.3233 | 0.3018 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_warm_churned | index_warm_open | index_warm_rollover | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 198655182ns | -80.4% | -98.2% | -99.9% | -85.0% | -87.5% | -99.6% | -92.5% | -30.9% | -99.1% | -46.4% | -42.6% | -49.0% | +391.9% | -26.7% | -39.8% |
| 1 | 2 | 118038673ns | -68.2% | -96.0% | -99.6% | -72.5% | -79.0% | -99.1% | -90.6% | +12.3% | -98.5% | -5.3% | -12.9% | -2.2% | +588.0% | +54.3% | +13.2% |
| 1 | 3 | 139791321ns | -73.2% | -96.9% | -99.8% | -68.4% | +2.9% | -99.5% | -90.8% | -5.9% | -98.8% | -16.2% | -28.7% | -18.2% | +861.7% | +17.1% | -22.7% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.165 | ok |
| cold_part_close | -0.414 | moderate- |
| cold_part_config | -0.629 | HIGH- (thermal bounce) |
| cold_part_gather | -0.080 | ok |
| cold_part_parse | -0.167 | ok |
| cold_part_read | -0.665 | HIGH- (thermal bounce) |
| cold_part_view | -0.483 | moderate- |
| index_cold | -0.083 | ok |
| index_open | -0.045 | ok |
| index_warm_churned | -0.000 | ok |
| index_warm_open | -0.065 | ok |
| index_warm_rollover | -0.210 | moderate- |
| ref_check | -0.364 | moderate- |
| ref_index_warm | -0.504 | HIGH- (thermal bounce) |
| registry_check | -0.335 | moderate- |
| registry_index_warm | -0.534 | HIGH- (thermal bounce) |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 2/3, lost 1/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 2/3, lost 1/3
- **index_open**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 1/3, lost 2/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 92685392.6ns | 38516879.0ns | 240.6% | HIGH |
| cold_part_close | 73047273.6ns | 4325662.6ns | 1688.7% | HIGH |
| cold_part_config | 334097.3ns | 326544.8ns | 102.3% | HIGH |
| cold_part_gather | 48758564.2ns | 35619113.2ns | 136.9% | HIGH |
| cold_part_parse | 19757962.2ns | 58709493.8ns | 33.7% | HIGH |
| cold_part_read | 361632.9ns | 843411.4ns | 42.9% | HIGH |
| cold_part_view | 82930948.8ns | 12706363.3ns | 652.7% | HIGH |
| index_cold | 116442679.9ns | 135008283.5ns | 86.2% | HIGH |
| index_open | 217753105.4ns | 1988185.1ns | 10952.4% | HIGH |
| index_warm_churned | 1431645033.4ns | 113673335.5ns | 1259.4% | HIGH |
| index_warm_open | 135865270.5ns | 118775368.5ns | 114.4% | HIGH |
| index_warm_rollover | 176159472.0ns | 118211538.2ns | 149.0% | HIGH |
| ref_check | 1380.9ns | 1089264934.7ns | 0.0% |  |
| ref_index_warm | 168667504.0ns | 184778453.4ns | 91.3% | HIGH |
| registry_check | 1696.0ns | 177232973.7ns | 0.0% |  |
| registry_index_warm | 124793598.5ns | 119691201.9ns | 104.3% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 35533061.9-43887491.1 ns)
  35533061.9 |##########################
  35950783.3 |
  36368504.8 |
  36786226.2 |########################################
  37203947.7 |##########################
  37621669.2 |#############
  38039390.6 |#############
  38457112.1 |
  38874833.5 |##########################
  39292555.0 |
  39710276.5 |
  40127997.9 |
  40545719.4 |
  40963440.8 |
  41381162.3 |
  41798883.8 |
  42216605.2 |
  42634326.7 |##########################
  43052048.1 |
  43469769.6 |
  (1 below, 1 above range)

cold_part_close (n=15, range 3414706.3-5316947.7 ns)
  3414706.3 |########################################
  3509818.4 |
  3604930.5 |####################
  3700042.5 |
  3795154.6 |####################
  3890266.7 |
  3985378.8 |
  4080490.8 |####################
  4175602.9 |####################
  4270715.0 |####################
  4365827.0 |
  4460939.1 |########################################
  4556051.2 |
  4651163.2 |####################
  4746275.3 |####################
  4841387.4 |
  4936499.5 |
  5031611.5 |
  5126723.6 |####################
  5221835.7 |####################
  (1 below, 1 above range)

cold_part_config (n=15, range 250306.3-486855.3 ns)
  250306.3 |########################################
  262133.7 |####################
  273961.2 |
  285788.6 |##########
  297616.1 |##########
  309443.5 |
  321271.0 |
  333098.4 |####################
  344925.9 |
  356753.3 |##########
  368580.8 |
  380408.2 |
  392235.7 |
  404063.1 |
  415890.6 |##########
  427718.0 |##########
  439545.5 |
  451372.9 |
  463200.4 |
  475027.8 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 29681072.5-48458903.3 ns)
  29681072.5 |########################################
  30619964.1 |
  31558855.6 |####################
  32497747.2 |##########
  33436638.7 |##########
  34375530.2 |
  35314421.8 |
  36253313.3 |##########
  37192204.9 |
  38131096.4 |
  39069987.9 |
  40008879.5 |
  40947771.0 |##########
  41886662.6 |
  42825554.1 |
  43764445.6 |##########
  44703337.2 |
  45642228.7 |##########
  46581120.3 |
  47520011.8 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 24700469.4-158004381.0 ns)
  24700469.4 |########################################
  31365665.0 |
  38030860.6 |
  44696056.2 |
  51361251.8 |#####
  58026447.3 |
  64691642.9 |
  71356838.5 |
  78022034.1 |
  84687229.7 |
  91352425.2 |#####
  98017620.8 |
  104682816.4 |
  111348012.0 |
  118013207.6 |
  124678403.1 |
  131343598.7 |
  138008794.3 |#####
  144673989.9 |
  151339185.5 |#####
  (2 below, 1 above range)

cold_part_read (n=15, range 662349.3-1135015.5 ns)
  662349.3 |########################################
  685982.6 |##########
  709616.0 |##########
  733249.3 |
  756882.6 |##########
  780515.9 |##########
  804149.2 |
  827782.5 |
  851415.8 |##########
  875049.1 |
  898682.4 |
  922315.7 |
  945949.1 |##########
  969582.4 |
  993215.7 |
  1016849.0 |
  1040482.3 |
  1064115.6 |####################
  1087748.9 |##########
  1111382.2 |
  (1 below, 1 above range)

cold_part_view (n=15, range 10579916.9-15313358.3 ns)
  10579916.9 |
  10816589.0 |
  11053261.0 |########################################
  11289933.1 |####################
  11526605.2 |####################
  11763277.2 |
  11999949.3 |
  12236621.4 |
  12473293.5 |########################################
  12709965.5 |####################
  12946637.6 |####################
  13183309.7 |
  13419981.7 |####################
  13656653.8 |
  13893325.9 |
  14129998.0 |####################
  14366670.0 |
  14603342.1 |####################
  14840014.2 |
  15076686.2 |
  (2 below, 2 above range)

index_cold (n=15, range 126678551.2-145885153.3 ns)
  126678551.2 |####################
  127638881.3 |####################
  128599211.4 |####################
  129559541.5 |
  130519871.6 |########################################
  131480201.7 |
  132440531.8 |########################################
  133400861.9 |
  134361192.0 |
  135321522.1 |########################################
  136281852.2 |
  137242182.3 |####################
  138202512.4 |
  139162842.5 |
  140123172.6 |####################
  141083502.7 |
  142043832.8 |
  143004163.0 |
  143964493.1 |########################################
  144924823.2 |
  (1 below, 1 above range)

index_open (n=15, range 1691189.9-2802198.1 ns)
  1691189.9 |########################################
  1746740.3 |##############################
  1802290.8 |##########
  1857841.2 |####################
  1913391.6 |##########
  1968942.0 |##########
  2024492.4 |##########
  2080042.8 |
  2135593.2 |
  2191143.6 |
  2246694.0 |
  2302244.4 |
  2357794.8 |
  2413345.2 |
  2468895.7 |
  2524446.1 |
  2579996.5 |
  2635546.9 |
  2691097.3 |
  2746647.7 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 95273572.3-138293713.8 ns)
  95273572.3 |
  97424579.4 |##########################
  99575586.5 |#############
  101726593.5 |
  103877600.6 |
  106028607.7 |#############
  108179614.8 |
  110330621.8 |########################################
  112481628.9 |
  114632636.0 |
  116783643.1 |#############
  118934650.1 |
  121085657.2 |
  123236664.3 |##########################
  125387671.4 |
  127538678.4 |
  129689685.5 |
  131840692.6 |#############
  133991699.7 |
  136142706.7 |
  (2 below, 2 above range)

index_warm_open (n=15, range 91346134.2-193849375.2 ns)
  91346134.2 |################
  96471296.2 |########################
  101596458.3 |########################################
  106721620.3 |
  111846782.4 |################
  116971944.4 |
  122097106.5 |
  127222268.5 |
  132347430.6 |
  137472592.6 |########
  142597754.7 |
  147722916.7 |
  152848078.8 |
  157973240.8 |
  163098402.9 |
  168223564.9 |
  173348727.0 |
  178473889.0 |
  183599051.1 |
  188724213.1 |
  (1 below, 1 above range)

index_warm_rollover (n=15, range 97390308.4-147420681.0 ns)
  97390308.4 |####################
  99891827.0 |####################
  102393345.7 |
  104894864.3 |####################
  107396382.9 |####################
  109897901.6 |####################
  112399420.2 |########################################
  114900938.8 |####################
  117402457.5 |####################
  119903976.1 |####################
  122405494.7 |
  124907013.3 |
  127408532.0 |########################################
  129910050.6 |
  132411569.2 |
  134913087.9 |
  137414606.5 |
  139916125.1 |
  142417643.8 |
  144919162.4 |
  (1 below, 2 above range)

ref_check (n=15, range 795117414.0-1673598410.8 ns)
  795117414.0 |########################################
  839041463.8 |##########################
  882965513.7 |
  926889563.5 |##########################
  970813613.4 |#############
  1014737663.2 |#############
  1058661713.0 |
  1102585762.9 |#############
  1146509812.7 |
  1190433862.5 |
  1234357912.4 |
  1278281962.2 |#############
  1322206012.1 |#############
  1366130061.9 |
  1410054111.7 |
  1453978161.6 |
  1497902211.4 |
  1541826261.3 |
  1585750311.1 |
  1629674360.9 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 142146730.8-294897082.6 ns)
  142146730.8 |########################################
  149784248.4 |##########################
  157421765.9 |##########################
  165059283.5 |########################################
  172696801.1 |
  180334318.7 |#############
  187971836.3 |
  195609353.9 |
  203246871.5 |#############
  210884389.1 |#############
  218521906.7 |
  226159424.3 |
  233796941.8 |
  241434459.4 |
  249071977.0 |
  256709494.6 |
  264347012.2 |
  271984529.8 |
  279622047.4 |
  287259565.0 |
  (1 below, 1 above range)

registry_check (n=15, range 115718489.8-339231683.8 ns)
  115718489.8 |########################################
  126894149.5 |##########
  138069809.2 |##############################
  149245468.9 |
  160421128.6 |
  171596788.3 |##########
  182772448.0 |##########
  193948107.7 |##########
  205123767.4 |
  216299427.1 |
  227475086.8 |
  238650746.5 |
  249826406.2 |##########
  261002065.9 |
  272177725.6 |
  283353385.3 |
  294529045.0 |
  305704704.7 |
  316880364.4 |
  328056024.1 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 102200113.8-139079328.1 ns)
  102200113.8 |
  104044074.5 |####################
  105888035.3 |
  107731996.0 |####################
  109575956.7 |
  111419917.4 |########################################
  113263878.1 |
  115107838.8 |####################
  116951799.5 |
  118795760.3 |####################
  120639721.0 |####################
  122483681.7 |####################
  124327642.4 |
  126171603.1 |
  128015563.8 |########################################
  129859524.5 |
  131703485.2 |
  133547446.0 |####################
  135391406.7 |
  137235367.4 |
  (2 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=243.3% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=1620.8% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=29.3% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=98.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: CV=20.8% (high variance, measurements may be unstable)
- **cold_part_gather**: bridge=147.0% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=90.9% (high variance, measurements may be unstable)
- **cold_part_parse**: worst_20/best_20 = 6.4x (possible bimodal distribution)
- **cold_part_parse**: bridge=28.1% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=22.2% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=43.4% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=634.1% of algo (FFI overhead may distort results)
- **index_cold**: bridge=81.4% of algo (FFI overhead may distort results)
- **index_open**: CV=32.4% (high variance, measurements may be unstable)
- **index_open**: bridge=12019.8% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1257.0% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=48.0% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=118.7% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=136.9% of algo (FFI overhead may distort results)
- **ref_check**: CV=31.1% (high variance, measurements may be unstable)
- **ref_index_warm**: CV=42.0% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=96.8% of algo (FFI overhead may distort results)
- **registry_check**: CV=61.9% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=105.2% of algo (FFI overhead may distort results)
