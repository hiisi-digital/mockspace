# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 439% faster than the next best (index_part_sources)

lint_open_bare (49.50 us) leads index_part_sources (266.97 us) by 439%, a clear separation rather than a photo finish. CV 315.6%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -124.91 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 18039.6x slower than the field

ref_check (893.00 ms) is 18039.6x the fastest (49.50 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_part_sources shows alternating (throttle bounce) (autocorr -0.67)

index_part_sources's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 18039.6x the fastest

Fastest lint_open_bare (49.50 us) to slowest ref_check (893.00 ms): 18039.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_read is inconsistent: worst-20% is 18.8x its best-20%

cold_part_read's best 20% of batches run at 847.39 us but its worst 20% at 15.96 ms (18.8x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 49502.2 ns median (-100.0% vs baseline)
- 11 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 18039.57x (fastest 49502.2 ns, slowest 892998624.8 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04cffa67669bb |
| Counter frequency | 2300289928 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 41968171ns | 41159568ns | 40213572ns | 41554153ns | 44964822ns | -66.67% |
| cold_part_close | 4787621ns | 4601304ns | 3493620ns | 4678873ns | 6407866ns | -96.20% |
| cold_part_config | 373088ns | 396766ns | 262634ns | 377076ns | 471577ns | -99.70% |
| cold_part_gather | 31183205ns | 31279211ns | 30270855ns | 31136755ns | 32234905ns | -75.23% |
| cold_part_parse | 26933622ns | 26273017ns | 25662095ns | 26458594ns | 29630234ns | -78.61% |
| cold_part_read | 4001477ns | 1035680ns | 849011ns | 1062071ns | 15972160ns | -96.82% |
| cold_part_view | 16646432ns | 16851078ns | 12625464ns | 16777354ns | 20274631ns | -86.78% |
| index_cold | 161794328ns | 137059387ns | 126167234ns | 155585238ns | 216048694ns | +28.51% |
| index_open | 2118675ns | 2053200ns | 1929428ns | 2073796ns | 2442559ns | -98.32% |
| index_part_sources | 316028ns | 267670ns | 240816ns | 274343ns | 516296ns | -99.75% |
| index_warm_churned | 119568428ns | 116178153ns | 94228079ns | 117222989ns | 151945095ns | -5.03% |
| index_warm_open | 123670117ns | 128303344ns | 94426767ns | 124027897ns | 151840130ns | -1.77% |
| index_warm_rollover | 121238456ns | 104071378ns | 94506705ns | 112775550ns | 173358925ns | -3.71% |
| lint_open_bare | 97405ns | 54015ns | 49821ns | 54789ns | 272837ns | -99.92% |
| ref_check | 880053897ns | 893003124ns | 798618604ns | 882829387ns | 953162721ns | +598.99% |
| ref_index_warm | 153527330ns | 151558375ns | 139937182ns | 151143518ns | 174268917ns | +21.94% |
| registry_check | 125904152ns | 124959954ns | 115629926ns | 125364879ns | 137796197ns | base |
| registry_index_warm | 100193237ns | 94534993ns | 90860554ns | 96968875ns | 119199008ns | -20.42% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 41960394ns | 40204497ns | 44959913ns | -66.63% | 0.000 |
| cold_part_close | 4780594ns | 3485495ns | 6398218ns | -96.20% | 0.002 |
| cold_part_config | 369881ns | 262431ns | 464685ns | -99.71% | 0.027 |
| cold_part_gather | 31176159ns | 30265312ns | 32225712ns | -75.21% | 0.000 |
| cold_part_parse | 26927451ns | 25653428ns | 29627108ns | -78.58% | 0.000 |
| cold_part_read | 3996365ns | 847392ns | 15964822ns | -96.82% | 0.003 |
| cold_part_view | 16636829ns | 12621463ns | 20259211ns | -86.77% | 0.001 |
| index_cold | 161790635ns | 126164248ns | 216044394ns | +28.67% | 0.000 |
| index_open | 2114480ns | 1924596ns | 2438109ns | -98.32% | 0.005 |
| index_part_sources | 313209ns | 240552ns | 509661ns | -99.75% | 0.032 |
| index_warm_churned | 119564408ns | 94224838ns | 151940539ns | -4.91% | 0.000 |
| index_warm_open | 123666819ns | 94423949ns | 151836937ns | -1.65% | 0.000 |
| index_warm_rollover | 121234620ns | 94503422ns | 173354286ns | -3.58% | 0.000 |
| lint_open_bare | 93448ns | 46602ns | 268672ns | -99.93% | 0.107 |
| ref_check | 880046724ns | 798607500ns | 953154897ns | +599.90% | 0.000 |
| ref_index_warm | 153523180ns | 139933277ns | 174264650ns | +22.10% | 0.000 |
| registry_check | 125739356ns | 115626019ns | 137792472ns | base | 0.000 |
| registry_index_warm | 100189261ns | 90856637ns | 119194892ns | -20.32% | 0.000 |

## Performance model

- Peak throughput: **0.215 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.1% |
| cold_part_close | 0.002 | 1.0% |
| cold_part_config | 0.026 | 12.0% |
| cold_part_gather | 0.000 | 0.1% |
| cold_part_parse | 0.000 | 0.2% |
| cold_part_read | 0.010 | 4.5% |
| cold_part_view | 0.001 | 0.3% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.005 | 2.3% |
| index_part_sources | 0.037 | 17.5% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.202 | 94.1% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 41968171ns | 41968171ns | -66.67% |
| cold_part_close | 4787621ns | 4787621ns | -96.20% |
| cold_part_config | 373088ns | 373088ns | -99.70% |
| cold_part_gather | 31183205ns | 31183205ns | -75.23% |
| cold_part_parse | 26933622ns | 26933622ns | -78.61% |
| cold_part_read | 4001477ns | 4001477ns | -96.82% |
| cold_part_view | 16646432ns | 16646432ns | -86.78% |
| index_cold | 161794328ns | 161794328ns | +28.51% |
| index_open | 2118675ns | 2118675ns | -98.32% |
| index_part_sources | 316028ns | 316028ns | -99.75% |
| index_warm_churned | 119568428ns | 119568428ns | -5.03% |
| index_warm_open | 123670117ns | 123670117ns | -1.77% |
| index_warm_rollover | 121238456ns | 121238456ns | -3.71% |
| lint_open_bare | 97405ns | 97405ns | -99.92% |
| ref_check | 880053897ns | 880053897ns | +598.99% |
| ref_index_warm | 153527330ns | 153527330ns | +21.94% |
| registry_check | 125904152ns | 125904152ns | base |
| registry_index_warm | 100193237ns | 100193237ns | -20.42% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 124957669ns | base | --- | [121039438, 133226260] | --- | --- | --- | --- |
| cold_part_check | 41155905ns | -82393315.4ns (-65.9%) | [-87441731, -77079194]ns | [40811550, 43333530] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 4597670ns | -120168409.9ns (-96.2%) | [-128564100, -115680058]ns | [3529500, 5377738] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 389615ns | -124685967.2ns (-99.8%) | [-128223966, -119831232]ns | [271702, 422447] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 31264376ns | -92184697.6ns (-73.8%) | [-97065743, -89046677]ns | [30464634, 31915646] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 26267493ns | -95499956.2ns (-76.4%) | [-106185849, -94645708]ns | [26045990, 26613886] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 1033065ns | -123711945.3ns (-99.0%) | [-128402698, -119188351]ns | [920790, 12647236] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 16848573ns | -108518709.6ns (-86.8%) | [-114123085, -104363971]ns | [12932419, 20112808] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 137054758ns | +10856995.5ns (+8.7%) | [+3520908, +84475024]ns | [128073082, 211972773] | YES | 0.0090 | 0.0074 | 0 |
| index_open | 2049042ns | -122814254.3ns (-98.3%) | [-126589336, -118982328]ns | [1944580, 2144342] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 266966ns | -124670511.0ns (-99.8%) | [-128052352, -120431804]ns | [264455, 356414] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 116172860ns | no significant difference | [-28134938, +13734218]ns | [96822731, 138700131] | no | 0.6452 | 0.6072 | 0 |
| index_warm_open | 128300246ns | no significant difference | [-16385545, +16687688]ns | [95450769, 144282502] | no | 1.0000 | 1.0000 | 0 |
| index_warm_rollover | 104068654ns | no significant difference | [-27781313, +1692875]ns | [95396134, 170093800] | no | 0.3420 | 0.3018 | 0 |
| lint_open_bare | 49502ns | -124905724.2ns (-100.0%) | [-128553321, -120749752]ns | [48051, 51944] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 892998625ns | +770022304.0ns (+616.2%) | [+694328084, +810735135]ns | [827994774, 931774574] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 151554995ns | +29628459.6ns (+23.7%) | [+19227608, +36722207]ns | [151055799, 152453868] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 94531682ns | -25305066.9ns (-20.3%) | [-37648722, -11664459]ns | [91894222, 115266537] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 121427340ns | -66.4% | -95.6% | -99.8% | -73.7% | -78.4% | -89.6% | -83.4% | +5.5% | -98.4% | -99.8% | -20.3% | -21.4% | +40.1% | -100.0% | +637.0% | +24.4% | -24.3% |
| 1 | 2 | 133226260ns | -69.1% | -97.4% | -99.7% | -77.1% | -80.4% | -99.3% | -87.4% | +2.9% | -98.4% | -99.7% | -12.8% | +8.3% | -23.5% | -100.0% | +521.5% | +14.4% | -30.6% |
| 1 | 3 | 121039438ns | -64.2% | -96.2% | -99.7% | -74.7% | -78.0% | -99.1% | -89.3% | +75.1% | -98.2% | -99.8% | +14.6% | +6.0% | -21.2% | -100.0% | +669.8% | +25.2% | -4.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.100 | ok |
| cold_part_close | -0.530 | HIGH- (thermal bounce) |
| cold_part_config | -0.083 | ok |
| cold_part_gather | -0.247 | moderate- |
| cold_part_parse | -0.423 | moderate- |
| cold_part_read | -0.171 | ok |
| cold_part_view | -0.002 | ok |
| index_cold | -0.114 | ok |
| index_open | -0.099 | ok |
| index_part_sources | -0.666 | HIGH- (thermal bounce) |
| index_warm_churned | -0.001 | ok |
| index_warm_open | -0.377 | moderate- |
| index_warm_rollover | -0.123 | ok |
| lint_open_bare | -0.643 | HIGH- (thermal bounce) |
| ref_check | -0.585 | HIGH- (thermal bounce) |
| ref_index_warm | -0.584 | HIGH- (thermal bounce) |
| registry_check | -0.666 | HIGH- (thermal bounce) |
| registry_index_warm | -0.156 | ok |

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
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_churned**: won 2/3, lost 1/3
- **index_warm_open**: won 1/3, lost 2/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 101454647.8ns | 41960393.6ns | 241.8% | HIGH |
| cold_part_close | 80177858.3ns | 4780594.0ns | 1677.2% | HIGH |
| cold_part_config | 374308.3ns | 369881.4ns | 101.2% | HIGH |
| cold_part_gather | 48623685.8ns | 31176158.7ns | 156.0% | HIGH |
| cold_part_parse | 8626428.7ns | 26927450.9ns | 32.0% | HIGH |
| cold_part_read | 1956869.5ns | 3996364.6ns | 49.0% | HIGH |
| cold_part_view | 105549232.6ns | 16636828.9ns | 634.4% | HIGH |
| index_cold | 124244285.0ns | 161790635.3ns | 76.8% | HIGH |
| index_open | 206870055.8ns | 2114480.4ns | 9783.5% | HIGH |
| index_part_sources | 359625.5ns | 313208.7ns | 114.8% | HIGH |
| index_warm_churned | 1402351366.0ns | 119564407.5ns | 1172.9% | HIGH |
| index_warm_open | 142468418.9ns | 123666819.3ns | 115.2% | HIGH |
| index_warm_rollover | 160855946.2ns | 121234619.9ns | 132.7% | HIGH |
| lint_open_bare | 209635225.2ns | 93448.2ns | 224333.2% | HIGH |
| ref_check | 1761.7ns | 880046723.7ns | 0.0% |  |
| ref_index_warm | 151521466.0ns | 153523180.5ns | 98.7% | HIGH |
| registry_check | 1897.1ns | 125739355.7ns | 0.0% |  |
| registry_index_warm | 103342421.3ns | 100189261.2ns | 103.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 40204497.0-44959913.0 ns)
  40204497.0 |
  40442267.8 |########################################
  40680038.6 |########################################
  40917809.4 |####################
  41155580.2 |####################
  41393351.0 |####################
  41631121.8 |
  41868892.6 |
  42106663.4 |####################
  42344434.2 |####################
  42582205.0 |
  42819975.8 |
  43057746.6 |
  43295517.4 |####################
  43533288.2 |
  43771059.0 |
  44008829.8 |####################
  44246600.6 |####################
  44484371.4 |
  44722142.2 |
  (2 below, 1 above range)

cold_part_close (n=15, range 3485495.0-6398217.5 ns)
  3485495.0 |##########################
  3631131.2 |
  3776767.3 |
  3922403.4 |
  4068039.5 |
  4213675.7 |
  4359311.8 |##########################
  4504947.9 |########################################
  4650584.0 |########################################
  4796220.2 |
  4941856.3 |
  5087492.4 |
  5233128.5 |##########################
  5378764.7 |
  5524400.8 |
  5670036.9 |
  5815673.0 |
  5961309.2 |
  6106945.3 |
  6252581.4 |
  (1 below, 2 above range)

cold_part_config (n=15, range 262431.2-464685.5 ns)
  262431.2 |########################################
  272543.9 |
  282656.6 |####################
  292769.3 |####################
  302882.1 |
  312994.8 |
  323107.5 |
  333220.2 |
  343332.9 |
  353445.6 |
  363558.3 |####################
  373671.0 |
  383783.8 |########################################
  393896.5 |####################
  404009.2 |########################################
  414121.9 |########################################
  424234.6 |
  434347.3 |
  444460.0 |
  454572.8 |
  (1 below, 2 above range)

cold_part_gather (n=15, range 30265312.2-32225712.5 ns)
  30265312.2 |
  30363332.2 |####################
  30461352.2 |####################
  30559372.2 |####################
  30657392.2 |########################################
  30755412.2 |
  30853432.3 |
  30951452.3 |
  31049472.3 |
  31147492.3 |
  31245512.3 |########################################
  31343532.4 |
  31441552.4 |####################
  31539572.4 |####################
  31637592.4 |
  31735612.4 |
  31833632.4 |####################
  31931652.4 |########################################
  32029672.5 |
  32127692.5 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 25653427.8-29627108.1 ns)
  25653427.8 |
  25852111.8 |##########################
  26050795.8 |########################################
  26249479.8 |##########################
  26448163.9 |#############
  26646847.9 |
  26845531.9 |#############
  27044215.9 |
  27242899.9 |#############
  27441583.9 |
  27640267.9 |
  27838951.9 |
  28037636.0 |
  28236320.0 |#############
  28435004.0 |#############
  28633688.0 |
  28832372.0 |
  29031056.0 |
  29229740.0 |
  29428424.1 |
  (2 below, 1 above range)

cold_part_read (n=15, range 847391.8-15964821.7 ns)
  847391.8 |########################################
  1603263.3 |
  2359134.8 |
  3115006.3 |
  3870877.8 |
  4626749.3 |
  5382620.8 |
  6138492.3 |
  6894363.8 |
  7650235.3 |
  8406106.8 |
  9161978.3 |
  9917849.8 |
  10673721.3 |
  11429592.8 |
  12185464.3 |####
  12941335.7 |
  13697207.2 |
  14453078.7 |
  15208950.2 |
  (2 below, 2 above range)

cold_part_view (n=15, range 12621463.2-20259210.9 ns)
  12621463.2 |#############
  13003350.6 |
  13385237.9 |#############
  13767125.3 |
  14149012.7 |#############
  14530900.1 |
  14912787.5 |
  15294674.9 |#############
  15676562.3 |
  16058449.7 |
  16440337.1 |#############
  16822224.4 |########################################
  17204111.8 |
  17585999.2 |
  17967886.6 |
  18349774.0 |
  18731661.4 |
  19113548.8 |
  19495436.2 |#############
  19877323.5 |########################################
  (2 below, 1 above range)

index_cold (n=15, range 126164247.5-216044393.7 ns)
  126164247.5 |########################################
  130658254.8 |########################################
  135152262.1 |########################################
  139646269.4 |####################
  144140276.7 |
  148634284.1 |
  153128291.4 |
  157622298.7 |
  162116306.0 |
  166610313.3 |####################
  171104320.6 |
  175598327.9 |
  180092335.2 |
  184586342.6 |
  189080349.9 |
  193574357.2 |
  198068364.5 |
  202562371.8 |####################
  207056379.1 |####################
  211550386.4 |####################
  (2 below, 2 above range)

index_open (n=15, range 1924595.9-2438108.5 ns)
  1924595.9 |#############
  1950271.6 |
  1975947.2 |#############
  2001622.8 |#############
  2027298.5 |########################################
  2052974.1 |
  2078649.7 |
  2104325.3 |##########################
  2130001.0 |##########################
  2155676.6 |
  2181352.2 |
  2207027.9 |
  2232703.5 |#############
  2258379.1 |
  2284054.8 |
  2309730.4 |
  2335406.0 |
  2361081.6 |
  2386757.3 |#############
  2412432.9 |
  (2 below, 1 above range)

index_part_sources (n=15, range 240551.9-509661.0 ns)
  240551.9 |########################################
  254007.4 |########################################
  267462.8 |#############
  280918.3 |########################################
  294373.7 |
  307829.2 |
  321284.6 |
  334740.1 |
  348195.5 |#############
  361651.0 |
  375106.4 |
  388561.9 |
  402017.4 |
  415472.8 |
  428928.3 |
  442383.7 |
  455839.2 |
  469294.6 |
  482750.1 |
  496205.5 |
  (2 below, 2 above range)

index_warm_churned (n=15, range 94224838.3-151940539.1 ns)
  94224838.3 |########################################
  97110623.4 |
  99996408.4 |
  102882193.5 |#############
  105767978.5 |
  108653763.5 |#############
  111539548.6 |
  114425333.6 |##########################
  117311118.7 |#############
  120196903.7 |#############
  123082688.7 |
  125968473.8 |
  128854258.8 |
  131740043.9 |
  134625828.9 |#############
  137511613.9 |#############
  140397399.0 |
  143283184.0 |#############
  146168969.1 |
  149054754.1 |#############
  (1 below, 1 above range)

index_warm_open (n=15, range 94423949.1-151836937.0 ns)
  94423949.1 |########################################
  97294598.5 |####################
  100165247.9 |
  103035897.3 |
  105906546.7 |
  108777196.1 |####################
  111647845.5 |####################
  114518494.9 |####################
  117389144.3 |
  120259793.7 |
  123130443.0 |
  126001092.4 |####################
  128871741.8 |####################
  131742391.2 |
  134613040.6 |
  137483690.0 |####################
  140354339.4 |########################################
  143224988.8 |####################
  146095638.2 |
  148966287.6 |####################
  (1 below, 1 above range)

index_warm_rollover (n=15, range 94503421.6-173354286.0 ns)
  94503421.6 |##########################
  98445964.9 |########################################
  102388508.1 |##########################
  106331051.3 |
  110273594.5 |
  114216137.7 |#############
  118158681.0 |
  122101224.2 |#############
  126043767.4 |
  129986310.6 |
  133928853.8 |
  137871397.1 |
  141813940.3 |
  145756483.5 |
  149699026.7 |
  153641569.9 |
  157584113.2 |
  161526656.4 |
  165469199.6 |#############
  169411742.8 |##########################
  (2 below, 1 above range)

lint_open_bare (n=15, range 46602.4-268671.9 ns)
  46602.4 |########################################
  57705.9 |###
  68809.3 |###
  79912.8 |
  91016.3 |
  102119.8 |
  113223.2 |
  124326.7 |
  135430.2 |
  146533.7 |
  157637.1 |
  168740.6 |
  179844.1 |
  190947.6 |
  202051.0 |
  213154.5 |
  224258.0 |
  235361.4 |
  246464.9 |
  257568.4 |
  (1 below, 1 above range)

ref_check (n=15, range 798607500.4-953154896.7 ns)
  798607500.4 |####################
  806334870.2 |
  814062240.0 |####################
  821789609.8 |####################
  829516979.7 |
  837244349.5 |
  844971719.3 |########################################
  852699089.1 |####################
  860426458.9 |
  868153828.7 |
  875881198.5 |
  883608568.4 |
  891335938.2 |########################################
  899063308.0 |
  906790677.8 |
  914518047.6 |########################################
  922245417.4 |
  929972787.3 |####################
  937700157.1 |####################
  945427526.9 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 139933277.1-174264650.3 ns)
  139933277.1 |####################
  141649845.8 |####################
  143366414.4 |
  145082983.1 |
  146799551.8 |####################
  148516120.4 |####################
  150232689.1 |########################################
  151949257.7 |########################################
  153665826.4 |####################
  155382395.1 |####################
  157098963.7 |
  158815532.4 |####################
  160532101.0 |
  162248669.7 |
  163965238.3 |
  165681807.0 |
  167398375.7 |
  169114944.3 |
  170831513.0 |
  172548081.6 |
  (2 below, 2 above range)

registry_check (n=15, range 115626019.4-137792471.6 ns)
  115626019.4 |
  116734342.0 |
  117842664.7 |#############
  118950987.3 |
  120059309.9 |########################################
  121167632.5 |#############
  122275955.1 |
  123384277.7 |
  124492600.3 |#############
  125600922.9 |
  126709245.5 |#############
  127817568.1 |##########################
  128925890.8 |
  130034213.4 |
  131142536.0 |
  132250858.6 |#############
  133359181.2 |##########################
  134467503.8 |
  135575826.4 |
  136684149.0 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 90856637.0-119194891.8 ns)
  90856637.0 |########################################
  92273549.7 |####################
  93690462.4 |##########
  95107375.2 |####################
  96524287.9 |
  97941200.7 |
  99358113.4 |
  100775026.2 |
  102191938.9 |
  103608851.6 |
  105025764.4 |
  106442677.1 |
  107859589.9 |####################
  109276502.6 |
  110693415.3 |
  112110328.1 |
  113527240.8 |
  114944153.6 |##########
  116361066.3 |
  117777979.1 |##########
  (1 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=246.6% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=21.0% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1631.6% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=20.0% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=98.5% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=152.5% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=33.4% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=152.1% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 18.8x (possible bimodal distribution)
- **cold_part_read**: bridge=40.5% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=662.0% of algo (FFI overhead may distort results)
- **index_cold**: CV=23.4% (high variance, measurements may be unstable)
- **index_cold**: bridge=79.0% of algo (FFI overhead may distort results)
- **index_open**: bridge=9901.7% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=35.4% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=119.6% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1181.8% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=121.0% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=26.0% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=129.7% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=167.2% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 5.8x (possible bimodal distribution)
- **lint_open_bare**: bridge=411339.2% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=99.8% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=103.6% of algo (FFI overhead may distort results)
