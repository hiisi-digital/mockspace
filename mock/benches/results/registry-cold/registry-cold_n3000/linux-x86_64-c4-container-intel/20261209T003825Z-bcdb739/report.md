# registry-cold: the registry check from nothing and through a warm index

14 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 473% faster than the next best (cold_part_read)

lint_open_bare (78.00 us) leads cold_part_read (446.88 us) by 473%, a clear separation rather than a photo finish. CV 39.4%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -34.85 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### index_cold is an outlier: 1183.3x slower than the field

index_cold (92.30 ms) is 1183.3x the fastest (78.00 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_bare is fastest but the noisiest (CV 39.4%)

lint_open_bare wins on median (78.00 us) yet has the highest variance (CV 39.4%), while cold_part_gather is the steadiest (CV 2.6%, 9.39 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### cold_part_check shows alternating (throttle bounce) (autocorr -0.67)

cold_part_check's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 1183.3x the fastest

Fastest lint_open_bare (78.00 us) to slowest index_cold (92.30 ms): 1183.3x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_index is inconsistent: worst-20% is 3.1x its best-20%

lint_open_index's best 20% of batches run at 1.49 ms but its worst 20% at 4.68 ms (3.1x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 78001.4 ns median (-99.8% vs baseline)
- 10 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 1183.34x (fastest 78001.4 ns, slowest 92302353.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ef6f6f5c57f431 |
| Counter frequency | 2100433268 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 9686970ns | 10059338ns | 7794206ns | 9611437ns | 11806332ns | -72.43% |
| cold_part_close | 1228137ns | 1221929ns | 1035624ns | 1236475ns | 1395635ns | -96.50% |
| cold_part_config | 821801ns | 809439ns | 745515ns | 812955ns | 924625ns | -97.66% |
| cold_part_gather | 9493267ns | 9395147ns | 9222680ns | 9462190ns | 9857085ns | -72.98% |
| cold_part_parse | 8901270ns | 8639940ns | 8409591ns | 8667680ns | 10093717ns | -74.66% |
| cold_part_read | 485171ns | 448365ns | 369244ns | 458946ns | 679775ns | -98.62% |
| cold_part_view | 2841591ns | 2934409ns | 2253795ns | 2874720ns | 3330001ns | -91.91% |
| index_cold | 92220376ns | 92304829ns | 80573314ns | 92898573ns | 101832850ns | +162.48% |
| index_part_sources | 8907790ns | 8737112ns | 8266144ns | 8854322ns | 9709837ns | -74.65% |
| index_warm_open | 86785985ns | 83913997ns | 79140958ns | 84757779ns | 100515628ns | +147.01% |
| lint_open_bare | 95353ns | 82436ns | 64879ns | 89090ns | 144617ns | -99.73% |
| lint_open_index | 3132086ns | 3804830ns | 1497267ns | 3161105ns | 4679852ns | -91.09% |
| registry_check | 35134023ns | 34916096ns | 27740806ns | 34420823ns | 44666839ns | base |
| registry_index_warm | 81919207ns | 82929741ns | 69736518ns | 82812139ns | 91423099ns | +133.16% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 9681226ns | 7782802ns | 11802915ns | -72.44% | 0.000 |
| cold_part_close | 1223056ns | 1029869ns | 1386015ns | -96.52% | 0.002 |
| cold_part_config | 819751ns | 744770ns | 921323ns | -97.67% | 0.004 |
| cold_part_gather | 9488543ns | 9219626ns | 9851537ns | -72.99% | 0.000 |
| cold_part_parse | 8897565ns | 8405506ns | 10091478ns | -74.67% | 0.000 |
| cold_part_read | 480010ns | 367909ns | 675141ns | -98.63% | 0.006 |
| cold_part_view | 2836128ns | 2248833ns | 3323962ns | -91.93% | 0.001 |
| index_cold | 92216962ns | 80570020ns | 101830221ns | +162.52% | 0.000 |
| index_part_sources | 8904284ns | 8261786ns | 9707536ns | -74.65% | 0.000 |
| index_warm_open | 86782259ns | 79137398ns | 100512176ns | +147.05% | 0.000 |
| lint_open_bare | 91349ns | 60323ns | 140984ns | -99.74% | 0.033 |
| lint_open_index | 3128200ns | 1492997ns | 4675653ns | -91.09% | 0.001 |
| registry_check | 35127815ns | 27733638ns | 44660031ns | base | 0.000 |
| registry_index_warm | 81915093ns | 69732800ns | 91418801ns | +133.19% | 0.000 |

## Performance model

- Peak throughput: **0.050 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.6% |
| cold_part_close | 0.002 | 4.9% |
| cold_part_config | 0.004 | 7.5% |
| cold_part_gather | 0.000 | 0.6% |
| cold_part_parse | 0.000 | 0.7% |
| cold_part_read | 0.007 | 13.5% |
| cold_part_view | 0.001 | 2.1% |
| index_cold | 0.000 | 0.1% |
| index_part_sources | 0.000 | 0.7% |
| index_warm_open | 0.000 | 0.1% |
| lint_open_bare | 0.038 | 77.3% |
| lint_open_index | 0.001 | 1.6% |
| registry_check | 0.000 | 0.2% |
| registry_index_warm | 0.000 | 0.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 9686970ns | 9686970ns | -72.43% |
| cold_part_close | 1228137ns | 1228137ns | -96.50% |
| cold_part_config | 821801ns | 821801ns | -97.66% |
| cold_part_gather | 9493267ns | 9493267ns | -72.98% |
| cold_part_parse | 8901270ns | 8901270ns | -74.66% |
| cold_part_read | 485171ns | 485171ns | -98.62% |
| cold_part_view | 2841591ns | 2841591ns | -91.91% |
| index_cold | 92220376ns | 92220376ns | +162.48% |
| index_part_sources | 8907790ns | 8907790ns | -74.65% |
| index_warm_open | 86785985ns | 86785985ns | +147.01% |
| lint_open_bare | 95353ns | 95353ns | -99.73% |
| lint_open_index | 3132086ns | 3132086ns | -91.09% |
| registry_check | 35134023ns | 35134023ns | base |
| registry_index_warm | 81919207ns | 81919207ns | +133.16% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 34912884ns | base | --- | [29110444, 38382678] | --- | --- | --- | --- |
| cold_part_check | 10055274ns | -24163762.9ns (-69.2%) | [-29164328, -20118692]ns | [8015652, 10670314] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 1218974ns | -33814555.0ns (-96.9%) | [-38866622, -27605471]ns | [1146450, 1319299] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 808461ns | -34083347.0ns (-97.6%) | [-37599614, -28131791]ns | [786855, 854324] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 9392549ns | -25101895.3ns (-71.9%) | [-29102743, -19607208]ns | [9296365, 9750228] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 8637823ns | -26318407.0ns (-75.4%) | [-31465831, -20612911]ns | [8563442, 8871908] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 446884ns | -34517550.4ns (-98.9%) | [-39789062, -28590786]ns | [395334, 501406] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 2930687ns | -32694831.4ns (-93.6%) | [-36086224, -25560822]ns | [2329628, 3165813] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 92302353ns | +58144675.5ns (+166.5%) | [+49127210, +63056472]ns | [89417678, 96858598] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 8730075ns | -25486561.3ns (-73.0%) | [-28972486, -20719895]ns | [8529299, 9327822] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_open | 83909681ns | +53053356.0ns (+152.0%) | [+45729098, +57953802]ns | [80748526, 88305560] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 78001ns | -34846595.6ns (-99.8%) | [-40183633, -28778746]ns | [70258, 106835] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_index | 3801411ns | -33091555.2ns (-94.8%) | [-38196990, -24848482]ns | [1715588, 4013731] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 82925671ns | +49122243.8ns (+140.7%) | [+40353665, +52218710]ns | [75187742, 88730002] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_part_sources | index_warm_open | lint_open_bare | lint_open_index | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 36370209ns | -70.7% | -97.1% | -97.7% | -73.2% | -76.2% | -98.8% | -93.7% | +161.6% | -74.3% | +161.8% | -99.8% | -95.1% | +139.6% |
| 1 | 2 | 28865013ns | -72.4% | -95.6% | -97.3% | -67.5% | -70.7% | -98.6% | -89.8% | +235.6% | -69.8% | +190.7% | -99.7% | -86.2% | +174.2% |
| 1 | 3 | 40290468ns | -73.8% | -96.7% | -98.0% | -76.7% | -78.0% | -98.8% | -92.5% | +122.1% | -78.6% | +106.4% | -99.8% | -90.6% | +111.7% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.666 | HIGH- (thermal bounce) |
| cold_part_close | -0.057 | ok |
| cold_part_config | -0.610 | HIGH- (thermal bounce) |
| cold_part_gather | -0.157 | ok |
| cold_part_parse | -0.473 | moderate- |
| cold_part_read | -0.597 | HIGH- (thermal bounce) |
| cold_part_view | -0.124 | ok |
| index_cold | -0.308 | moderate- |
| index_part_sources | -0.105 | ok |
| index_warm_open | -0.135 | ok |
| lint_open_bare | -0.549 | HIGH- (thermal bounce) |
| lint_open_index | -0.209 | moderate- |
| registry_check | -0.591 | HIGH- (thermal bounce) |
| registry_index_warm | -0.635 | HIGH- (thermal bounce) |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 0/3, lost 3/3
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_open**: won 0/3, lost 3/3
- **lint_open_bare**: won 3/3, lost 0/3
- **lint_open_index**: won 3/3, lost 0/3
- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 26948694.5ns | 9681226.2ns | 278.4% | HIGH |
| cold_part_close | 21140586.8ns | 1223056.2ns | 1728.5% | HIGH |
| cold_part_config | 274383.1ns | 819751.4ns | 33.5% | HIGH |
| cold_part_gather | 13611334.2ns | 9488543.1ns | 143.5% | HIGH |
| cold_part_parse | 2566575.7ns | 8897565.3ns | 28.8% | HIGH |
| cold_part_read | 841870.3ns | 480009.8ns | 175.4% | HIGH |
| cold_part_view | 23568865.0ns | 2836128.0ns | 831.0% | HIGH |
| index_cold | 87318446.5ns | 92216961.7ns | 94.7% | HIGH |
| index_part_sources | 944025.1ns | 8904284.2ns | 10.6% | HIGH |
| index_warm_open | 95266717.1ns | 86782258.9ns | 109.8% | HIGH |
| lint_open_bare | 98643894.5ns | 91349.4ns | 107985.3% | HIGH |
| lint_open_index | 221955972.4ns | 3128200.0ns | 7095.3% | HIGH |
| registry_check | 1542.0ns | 35127814.8ns | 0.0% |  |
| registry_index_warm | 102681357.9ns | 81915093.0ns | 125.4% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 7782802.4-11802914.9 ns)
  7782802.4 |########################################
  7983808.1 |#############
  8184813.7 |#############
  8385819.3 |
  8586824.9 |
  8787830.6 |
  8988836.2 |
  9189841.8 |
  9390847.4 |#############
  9591853.1 |
  9792858.7 |
  9993864.3 |#############
  10194869.9 |
  10395875.6 |##########################
  10596881.2 |##########################
  10797886.8 |#############
  10998892.4 |
  11199898.1 |#############
  11400903.7 |
  11601909.3 |
  (1 below, 1 above range)

cold_part_close (n=15, range 1029868.8-1386014.6 ns)
  1029868.8 |
  1047676.1 |####################
  1065483.4 |
  1083290.7 |
  1101098.0 |
  1118905.3 |####################
  1136712.6 |####################
  1154519.8 |####################
  1172327.1 |
  1190134.4 |
  1207941.7 |########################################
  1225749.0 |
  1243556.3 |####################
  1261363.6 |
  1279170.8 |
  1296978.1 |####################
  1314785.4 |########################################
  1332592.7 |####################
  1350400.0 |
  1368207.3 |
  (2 below, 2 above range)

cold_part_config (n=15, range 744769.6-921323.3 ns)
  744769.6 |
  753597.3 |
  762425.0 |
  771252.7 |####################
  780080.4 |########################################
  788908.1 |
  797735.7 |########################################
  806563.4 |########################################
  815391.1 |
  824218.8 |########################################
  833046.5 |
  841874.2 |
  850701.9 |####################
  859529.5 |####################
  868357.2 |
  877184.9 |####################
  886012.6 |
  894840.3 |
  903668.0 |
  912495.6 |
  (2 below, 1 above range)

cold_part_gather (n=15, range 9219626.4-9851537.4 ns)
  9219626.4 |
  9251222.0 |##########################
  9282817.5 |########################################
  9314413.1 |
  9346008.6 |
  9377604.2 |########################################
  9409199.7 |
  9440795.3 |
  9472390.8 |
  9503986.4 |
  9535581.9 |#############
  9567177.4 |
  9598773.0 |
  9630368.5 |
  9661964.1 |
  9693559.6 |
  9725155.2 |##########################
  9756750.7 |#############
  9788346.3 |#############
  9819941.8 |
  (1 below, 1 above range)

cold_part_parse (n=15, range 8405505.6-10091478.4 ns)
  8405505.6 |####################
  8489804.2 |####################
  8574102.9 |########################################
  8658401.5 |##########
  8742700.1 |##########
  8826998.8 |##########
  8911297.4 |
  8995596.1 |
  9079894.7 |##########
  9164193.4 |
  9248492.0 |
  9332790.6 |##########
  9417089.3 |
  9501387.9 |
  9585686.6 |
  9669985.2 |
  9754283.9 |
  9838582.5 |
  9922881.1 |
  10007179.8 |
  (1 below, 1 above range)

cold_part_read (n=15, range 367908.9-675140.7 ns)
  367908.9 |
  383270.5 |########################################
  398632.1 |####################
  413993.7 |
  429355.3 |########################################
  444716.8 |########################################
  460078.4 |####################
  475440.0 |
  490801.6 |####################
  506163.2 |####################
  521524.8 |
  536886.4 |####################
  552248.0 |
  567609.5 |####################
  582971.1 |
  598332.7 |
  613694.3 |
  629055.9 |
  644417.5 |
  659779.1 |
  (2 below, 1 above range)

cold_part_view (n=15, range 2248832.5-3323962.1 ns)
  2248832.5 |#############
  2302589.0 |#############
  2356345.5 |
  2410102.0 |
  2463858.4 |
  2517614.9 |
  2571371.4 |
  2625127.9 |
  2678884.4 |#############
  2732640.8 |
  2786397.3 |
  2840153.8 |#############
  2893910.3 |########################################
  2947666.8 |#############
  3001423.2 |#############
  3055179.7 |
  3108936.2 |
  3162692.7 |#############
  3216449.1 |
  3270205.6 |##########################
  (2 below, 1 above range)

index_cold (n=15, range 80570019.7-101830221.3 ns)
  80570019.7 |
  81633029.8 |
  82696039.9 |
  83759050.0 |
  84822060.1 |
  85885070.1 |####################
  86948080.2 |
  88011090.3 |
  89074100.4 |########################################
  90137110.5 |####################
  91200120.5 |####################
  92263130.6 |########################################
  93326140.7 |
  94389150.8 |####################
  95452160.9 |
  96515170.9 |########################################
  97578181.0 |
  98641191.1 |
  99704201.2 |####################
  100767211.3 |
  (2 below, 2 above range)

index_part_sources (n=15, range 8261786.3-9707536.5 ns)
  8261786.3 |
  8334073.8 |
  8406361.3 |####################
  8478648.8 |####################
  8550936.3 |####################
  8623223.8 |####################
  8695511.4 |########################################
  8767798.9 |####################
  8840086.4 |
  8912373.9 |
  8984661.4 |
  9056948.9 |
  9129236.4 |########################################
  9201523.9 |
  9273811.4 |####################
  9346098.9 |########################################
  9418386.5 |
  9490674.0 |
  9562961.5 |
  9635249.0 |
  (2 below, 1 above range)

index_warm_open (n=15, range 79137397.8-100512176.2 ns)
  79137397.8 |########################################
  80206136.7 |########################################
  81274875.6 |
  82343614.5 |####################
  83412353.5 |########################################
  84481092.4 |####################
  85549831.3 |
  86618570.2 |####################
  87687309.1 |####################
  88756048.1 |####################
  89824787.0 |
  90893525.9 |
  91962264.8 |
  93031003.7 |
  94099742.7 |
  95168481.6 |####################
  96237220.5 |
  97305959.4 |
  98374698.4 |
  99443437.3 |
  (1 below, 2 above range)

lint_open_bare (n=15, range 60323.4-140984.3 ns)
  60323.4 |########################################
  64356.4 |####################
  68389.5 |####################
  72422.5 |########################################
  76455.6 |####################
  80488.6 |
  84521.7 |####################
  88554.7 |####################
  92587.7 |
  96620.8 |
  100653.8 |
  104686.9 |####################
  108719.9 |
  112753.0 |
  116786.0 |
  120819.1 |####################
  124852.1 |
  128885.1 |########################################
  132918.2 |
  136951.2 |
  (1 below, 1 above range)

lint_open_index (n=15, range 1492997.4-4675652.6 ns)
  1492997.4 |####################
  1652130.2 |####################
  1811262.9 |
  1970395.7 |
  2129528.5 |
  2288661.2 |
  2447794.0 |
  2606926.7 |
  2766059.5 |
  2925192.2 |
  3084325.0 |
  3243457.8 |
  3402590.5 |
  3561723.3 |##########
  3720856.0 |##########
  3879988.8 |########################################
  4039121.5 |##########
  4198254.3 |
  4357387.1 |
  4516519.8 |##########
  (2 below, 1 above range)

registry_check (n=15, range 27733638.2-44660031.3 ns)
  27733638.2 |####################
  28579957.9 |########################################
  29426277.5 |####################
  30272597.2 |
  31118916.9 |
  31965236.5 |
  32811556.2 |
  33657875.8 |
  34504195.5 |########################################
  35350515.1 |
  36196834.8 |########################################
  37043154.4 |
  37889474.1 |####################
  38735793.7 |
  39582113.4 |####################
  40428433.1 |
  41274752.7 |####################
  42121072.4 |
  42967392.0 |
  43813711.7 |####################
  (2 below, 1 above range)

registry_index_warm (n=15, range 69732800.5-91418801.0 ns)
  69732800.5 |
  70817100.5 |
  71901400.5 |
  72985700.5 |####################
  74070000.6 |
  75154300.6 |####################
  76238600.6 |
  77322900.6 |
  78407200.7 |####################
  79491500.7 |
  80575800.7 |####################
  81660100.7 |####################
  82744400.8 |########################################
  83828700.8 |
  84913000.8 |####################
  85997300.8 |
  87081600.9 |####################
  88165900.9 |########################################
  89250200.9 |
  90334500.9 |####################
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=271.1% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=1826.7% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=32.4% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=139.7% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=28.9% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=27.1% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=186.1% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=821.2% of algo (FFI overhead may distort results)
- **index_cold**: bridge=96.5% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=10.3% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=112.4% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=33.6% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=126099.1% of algo (FFI overhead may distort results)
- **lint_open_index**: CV=41.9% (high variance, measurements may be unstable)
- **lint_open_index**: worst_20/best_20 = 3.1x (possible bimodal distribution)
- **lint_open_index**: bridge=4749.0% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=98.1% of algo (FFI overhead may distort results)
