# registry-cold: the registry check from nothing and through a warm index

14 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 66% faster than the next best (cold_part_read)

lint_open_bare (76.20 us) leads cold_part_read (126.83 us) by 66%, a clear separation rather than a photo finish. CV 50.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -11.61 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### index_cold is an outlier: 483.2x slower than the field

index_cold (36.82 ms) is 483.2x the fastest (76.20 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_index shows alternating (throttle bounce) (autocorr -0.65)

lint_open_index's per-pass series has lag-1 autocorrelation -0.65, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 483.2x the fastest

Fastest lint_open_bare (76.20 us) to slowest index_cold (36.82 ms): 483.2x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 2.8x its best-20%

lint_open_bare's best 20% of batches run at 56.37 us but its worst 20% at 155.98 us (2.8x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 76196.7 ns median (-99.3% vs baseline)
- 10 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 483.23x (fastest 76196.7 ns, slowest 36820433.0 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ef6f28dac5959d |
| Counter frequency | 2100433268 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 3365663ns | 3352803ns | 3137007ns | 3354999ns | 3626313ns | -71.38% |
| cold_part_close | 353050ns | 304935ns | 238929ns | 298367ns | 631220ns | -97.00% |
| cold_part_config | 316696ns | 289742ns | 232278ns | 284929ns | 496417ns | -97.31% |
| cold_part_gather | 3258279ns | 3211560ns | 3076825ns | 3228696ns | 3528481ns | -72.29% |
| cold_part_parse | 2639448ns | 2692272ns | 2109314ns | 2637998ns | 3173933ns | -77.55% |
| cold_part_read | 137657ns | 127722ns | 115104ns | 135367ns | 167082ns | -98.83% |
| cold_part_view | 815636ns | 723735ns | 648267ns | 745296ns | 1194027ns | -93.06% |
| index_cold | 37330643ns | 36822736ns | 33364690ns | 37305956ns | 41370656ns | +217.48% |
| index_part_sources | 7290131ns | 7302507ns | 6196079ns | 7281805ns | 8409160ns | -38.00% |
| index_warm_open | 32865771ns | 31125033ns | 29312743ns | 31360503ns | 40934604ns | +179.51% |
| lint_open_bare | 94866ns | 79910ns | 59493ns | 84974ns | 159915ns | -99.19% |
| lint_open_index | 916747ns | 1035158ns | 512690ns | 984567ns | 1117342ns | -92.20% |
| registry_check | 11758359ns | 11671978ns | 10963110ns | 11706255ns | 12709922ns | base |
| registry_index_warm | 34296306ns | 33854553ns | 29264646ns | 34381950ns | 39071034ns | +191.68% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 3361548ns | 3132060ns | 3618311ns | -71.40% | 0.000 |
| cold_part_close | 349285ns | 235129ns | 628828ns | -97.03% | 0.003 |
| cold_part_config | 305635ns | 232036ns | 446202ns | -97.40% | 0.003 |
| cold_part_gather | 3254648ns | 3074428ns | 3523738ns | -72.31% | 0.000 |
| cold_part_parse | 2636604ns | 2108114ns | 3172058ns | -77.57% | 0.000 |
| cold_part_read | 136050ns | 114742ns | 164918ns | -98.84% | 0.007 |
| cold_part_view | 812426ns | 646493ns | 1189535ns | -93.09% | 0.001 |
| index_cold | 37327378ns | 33360882ns | 41367098ns | +217.56% | 0.000 |
| index_part_sources | 7286510ns | 6192261ns | 8404020ns | -38.01% | 0.000 |
| index_warm_open | 32862194ns | 29308619ns | 40930848ns | +179.57% | 0.000 |
| lint_open_bare | 91590ns | 56372ns | 155976ns | -99.22% | 0.011 |
| lint_open_index | 912983ns | 508716ns | 1113861ns | -92.23% | 0.001 |
| registry_check | 11754456ns | 10960103ns | 12704697ns | base | 0.000 |
| registry_index_warm | 34292218ns | 29260621ns | 39067054ns | +191.74% | 0.000 |

## Performance model

- Peak throughput: **0.018 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 1.7% |
| cold_part_close | 0.003 | 18.7% |
| cold_part_config | 0.003 | 19.5% |
| cold_part_gather | 0.000 | 1.8% |
| cold_part_parse | 0.000 | 2.1% |
| cold_part_read | 0.008 | 44.4% |
| cold_part_view | 0.001 | 7.8% |
| index_cold | 0.000 | 0.2% |
| index_part_sources | 0.000 | 0.8% |
| index_warm_open | 0.000 | 0.2% |
| lint_open_bare | 0.013 | 74.0% |
| lint_open_index | 0.001 | 5.5% |
| registry_check | 0.000 | 0.5% |
| registry_index_warm | 0.000 | 0.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 3365663ns | 3365663ns | -71.38% |
| cold_part_close | 353050ns | 353050ns | -97.00% |
| cold_part_config | 316696ns | 316696ns | -97.31% |
| cold_part_gather | 3258279ns | 3258279ns | -72.29% |
| cold_part_parse | 2639448ns | 2639448ns | -77.55% |
| cold_part_read | 137657ns | 137657ns | -98.83% |
| cold_part_view | 815636ns | 815636ns | -93.06% |
| index_cold | 37330643ns | 37330643ns | +217.48% |
| index_part_sources | 7290131ns | 7290131ns | -38.00% |
| index_warm_open | 32865771ns | 32865771ns | +179.51% |
| lint_open_bare | 94866ns | 94866ns | -99.19% |
| lint_open_index | 916747ns | 916747ns | -92.20% |
| registry_check | 11758359ns | 11758359ns | base |
| registry_index_warm | 34296306ns | 34296306ns | +191.68% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 11669319ns | base | --- | [11417054, 12064978] | --- | --- | --- | --- |
| cold_part_check | 3350264ns | -8322530.8ns (-71.3%) | [-8692716, -8006158]ns | [3321641, 3379824] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 301423ns | -11412544.9ns (-97.8%) | [-11973272, -10948082]ns | [269723, 314498] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 288746ns | -11319968.1ns (-97.0%) | [-11681168, -11019399]ns | [242128, 325067] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 3208616ns | -8390800.7ns (-71.9%) | [-8822615, -8158891]ns | [3136426, 3355239] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 2691000ns | -9222985.8ns (-79.0%) | [-9664012, -8717986]ns | [2255928, 2872176] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 126834ns | -11506580.7ns (-98.6%) | [-12063482, -11259205]ns | [118858, 147520] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 722174ns | -11021447.0ns (-94.4%) | [-11425949, -10465451]ns | [663131, 877848] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 36820433ns | +25665575.5ns (+219.9%) | [+22976057, +28003915]ns | [35871485, 39420969] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 7299971ns | -4504975.5ns (-38.6%) | [-4947911, -3961556]ns | [6414970, 7606479] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_open | 31121493ns | +18841884.0ns (+161.5%) | [+18157860, +21512885]ns | [30267723, 33103047] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 76197ns | -11613640.4ns (-99.5%) | [-12114384, -11194275]ns | [60919, 102483] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_index | 1031455ns | -10911112.2ns (-93.5%) | [-11410042, -10226813]ns | [871647, 1074284] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 33851173ns | +22197052.2ns (+190.2%) | [+19846944, +25270725]ns | [30918197, 36643813] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_part_sources | index_warm_open | lint_open_bare | lint_open_index | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 11258823ns | -70.8% | -97.6% | -97.9% | -72.1% | -76.1% | -98.9% | -92.8% | +225.5% | -35.2% | +243.5% | -99.3% | -90.8% | +225.5% |
| 1 | 2 | 11703235ns | -71.4% | -97.8% | -97.0% | -72.5% | -81.8% | -98.6% | -94.3% | +220.1% | -45.2% | +160.5% | -99.3% | -92.6% | +163.5% |
| 1 | 3 | 12473374ns | -72.9% | -97.4% | -97.5% | -73.1% | -75.3% | -99.0% | -94.3% | +188.0% | -35.7% | +144.5% | -99.2% | -91.5% | +170.9% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.039 | ok |
| cold_part_close | -0.330 | moderate- |
| cold_part_config | -0.391 | moderate- |
| cold_part_gather | -0.020 | ok |
| cold_part_parse | -0.556 | HIGH- (thermal bounce) |
| cold_part_read | -0.650 | HIGH- (thermal bounce) |
| cold_part_view | -0.353 | moderate- |
| index_cold | -0.520 | HIGH- (thermal bounce) |
| index_part_sources | -0.534 | HIGH- (thermal bounce) |
| index_warm_open | -0.167 | ok |
| lint_open_bare | -0.031 | ok |
| lint_open_index | -0.651 | HIGH- (thermal bounce) |
| registry_check | -0.016 | ok |
| registry_index_warm | -0.506 | HIGH- (thermal bounce) |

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
| cold_part_check | 10276725.0ns | 3361547.9ns | 305.7% | HIGH |
| cold_part_close | 7637315.5ns | 349285.5ns | 2186.6% | HIGH |
| cold_part_config | 114161.4ns | 305634.8ns | 37.4% | HIGH |
| cold_part_gather | 4454807.9ns | 3254648.0ns | 136.9% | HIGH |
| cold_part_parse | 760207.8ns | 2636603.7ns | 28.8% | HIGH |
| cold_part_read | 314734.9ns | 136049.6ns | 231.3% | HIGH |
| cold_part_view | 6883859.3ns | 812426.0ns | 847.3% | HIGH |
| index_cold | 33914848.3ns | 37327377.7ns | 90.9% | HIGH |
| index_part_sources | 457449.4ns | 7286509.7ns | 6.3% | HIGH |
| index_warm_open | 34777123.3ns | 32862193.9ns | 105.8% | HIGH |
| lint_open_bare | 38806046.2ns | 91589.5ns | 42369.5% | HIGH |
| lint_open_index | 64949348.6ns | 912982.8ns | 7114.0% | HIGH |
| registry_check | 1068.8ns | 11754456.1ns | 0.0% |  |
| registry_index_warm | 35092367.4ns | 34292218.3ns | 102.3% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 3132059.7-3618310.6 ns)
  3132059.7 |
  3156372.2 |
  3180684.8 |
  3204997.3 |
  3229309.8 |
  3253622.4 |#############
  3277934.9 |##########################
  3302247.5 |#############
  3326560.0 |########################################
  3350872.6 |##########################
  3375185.1 |#############
  3399497.7 |#############
  3423810.2 |#############
  3448122.8 |
  3472435.3 |#############
  3496747.8 |
  3521060.4 |
  3545372.9 |
  3569685.5 |
  3593998.0 |
  (1 below, 1 above range)

cold_part_close (n=15, range 235128.7-628827.9 ns)
  235128.7 |##########
  254813.7 |########################################
  274498.6 |##########
  294183.6 |##############################
  313868.5 |####################
  333553.5 |
  353238.5 |
  372923.4 |
  392608.4 |##########
  412293.3 |
  431978.3 |##########
  451663.2 |
  471348.2 |
  491033.2 |
  510718.1 |
  530403.1 |
  550088.0 |
  569773.0 |
  589458.0 |
  609142.9 |
  (1 below, 1 above range)

cold_part_config (n=15, range 232036.1-446201.6 ns)
  232036.1 |########################################
  242744.4 |
  253452.7 |#############
  264160.9 |#############
  274869.2 |
  285577.5 |#############
  296285.8 |#############
  306994.0 |##########################
  317702.3 |#############
  328410.6 |
  339118.8 |#############
  349827.1 |
  360535.4 |
  371243.7 |
  381951.9 |
  392660.2 |
  403368.5 |
  414076.8 |
  424785.0 |
  435493.3 |#############
  (2 below, 1 above range)

cold_part_gather (n=15, range 3074427.7-3523738.4 ns)
  3074427.7 |
  3096893.2 |
  3119358.8 |####################
  3141824.3 |
  3164289.8 |
  3186755.4 |########################################
  3209220.9 |##########
  3231686.4 |##########
  3254152.0 |
  3276617.5 |##########
  3299083.0 |
  3321548.6 |
  3344014.1 |##########
  3366479.6 |
  3388945.2 |
  3411410.7 |##########
  3433876.2 |
  3456341.8 |##########
  3478807.3 |
  3501272.8 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 2108113.5-3172058.2 ns)
  2108113.5 |##########################
  2161310.8 |#############
  2214508.0 |#############
  2267705.2 |
  2320902.5 |
  2374099.7 |
  2427296.9 |
  2480494.2 |
  2533691.4 |
  2586888.6 |
  2640085.9 |########################################
  2693283.1 |
  2746480.4 |##########################
  2799677.6 |#############
  2852874.8 |#############
  2906072.1 |
  2959269.3 |
  3012466.5 |
  3065663.8 |#############
  3118861.0 |
  (1 below, 2 above range)

cold_part_read (n=15, range 114742.2-164918.3 ns)
  114742.2 |########################################
  117251.0 |####################
  119759.8 |########################################
  122268.6 |
  124777.4 |########################################
  127286.2 |
  129795.0 |
  132303.8 |
  134812.6 |####################
  137321.4 |
  139830.2 |
  142339.0 |####################
  144847.8 |
  147356.7 |####################
  149865.5 |
  152374.3 |
  154883.1 |
  157391.9 |
  159900.7 |####################
  162409.5 |####################
  (1 below, 2 above range)

cold_part_view (n=15, range 646493.1-1189535.4 ns)
  646493.1 |########################################
  673645.2 |#############
  700797.4 |##########################
  727949.5 |#############
  755101.6 |
  782253.7 |#############
  809405.8 |#############
  836557.9 |
  863710.0 |##########################
  890862.1 |
  918014.2 |
  945166.4 |
  972318.5 |
  999470.6 |
  1026622.7 |
  1053774.8 |
  1080926.9 |
  1108079.0 |
  1135231.1 |
  1162383.3 |
  (2 below, 2 above range)

index_cold (n=15, range 33360882.3-41367098.2 ns)
  33360882.3 |#############
  33761193.1 |#############
  34161503.9 |
  34561814.7 |
  34962125.5 |
  35362436.3 |
  35762747.1 |########################################
  36163057.9 |
  36563368.6 |##########################
  36963679.4 |
  37363990.2 |#############
  37764301.0 |#############
  38164611.8 |
  38564922.6 |
  38965233.4 |
  39365544.2 |#############
  39765855.0 |##########################
  40166165.8 |
  40566476.6 |
  40966787.4 |#############
  (1 below, 1 above range)

index_part_sources (n=15, range 6192260.8-8404019.8 ns)
  6192260.8 |##########
  6302848.8 |##########
  6413436.7 |##########
  6524024.7 |
  6634612.6 |
  6745200.6 |
  6855788.5 |
  6966376.5 |##########
  7076964.4 |
  7187552.4 |####################
  7298140.3 |##########
  7408728.3 |
  7519316.2 |########################################
  7629904.2 |
  7740492.1 |
  7851080.1 |
  7961668.0 |##########
  8072256.0 |
  8182843.9 |
  8293431.9 |##########
  (1 below, 1 above range)

index_warm_open (n=15, range 29308619.1-40930847.7 ns)
  29308619.1 |
  29889730.5 |########################################
  30470841.9 |##########################
  31051953.4 |########################################
  31633064.8 |
  32214176.2 |
  32795287.7 |#############
  33376399.1 |
  33957510.5 |#############
  34538622.0 |
  35119733.4 |
  35700844.8 |
  36281956.2 |
  36863067.7 |
  37444179.1 |
  38025290.5 |
  38606402.0 |#############
  39187513.4 |
  39768624.8 |
  40349736.3 |#############
  (2 below, 1 above range)

lint_open_bare (n=15, range 56372.0-155976.0 ns)
  56372.0 |########################################
  61352.2 |
  66332.4 |#############
  71312.6 |##########################
  76292.8 |
  81273.0 |#############
  86253.2 |
  91233.4 |
  96213.6 |#############
  101193.8 |#############
  106174.0 |
  111154.2 |#############
  116134.4 |
  121114.6 |#############
  126094.8 |
  131075.0 |
  136055.2 |
  141035.4 |
  146015.6 |#############
  150995.8 |
  (2 below, 1 above range)

lint_open_index (n=15, range 508715.6-1113861.0 ns)
  508715.6 |##########################
  538972.9 |
  569230.1 |
  599487.4 |
  629744.7 |
  660001.9 |
  690259.2 |
  720516.5 |
  750773.7 |#############
  781031.0 |
  811288.3 |
  841545.6 |#############
  871802.8 |#############
  902060.1 |
  932317.4 |
  962574.6 |
  992831.9 |
  1023089.2 |########################################
  1053346.4 |########################################
  1083603.7 |##########################
  (1 below, 1 above range)

registry_check (n=15, range 10960103.4-12704697.3 ns)
  10960103.4 |####################
  11047333.1 |
  11134562.8 |
  11221792.5 |########################################
  11309022.2 |
  11396251.8 |########################################
  11483481.5 |
  11570711.2 |####################
  11657940.9 |########################################
  11745170.6 |
  11832400.3 |
  11919630.0 |####################
  12006859.7 |####################
  12094089.4 |
  12181319.1 |####################
  12268548.8 |
  12355778.5 |
  12443008.2 |####################
  12530237.9 |
  12617467.6 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 29260621.2-39067053.6 ns)
  29260621.2 |
  29750942.8 |
  30241264.4 |####################
  30731586.0 |########################################
  31221907.6 |
  31712229.3 |
  32202550.9 |####################
  32692872.5 |
  33183194.1 |####################
  33673515.7 |########################################
  34163837.4 |
  34654159.0 |
  35144480.6 |####################
  35634802.2 |
  36125123.8 |########################################
  36615445.5 |########################################
  37105767.1 |
  37596088.7 |
  38086410.3 |
  38576731.9 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=284.3% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=54.6% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=2511.2% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=27.7% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=26.8% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=139.3% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=28.9% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=250.3% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=28.1% (high variance, measurements may be unstable)
- **cold_part_view**: bridge=877.0% of algo (FFI overhead may distort results)
- **index_cold**: bridge=92.7% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=110.5% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=42.2% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=51091.3% of algo (FFI overhead may distort results)
- **lint_open_index**: CV=24.7% (high variance, measurements may be unstable)
- **lint_open_index**: bridge=6163.4% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=101.6% of algo (FFI overhead may distort results)
