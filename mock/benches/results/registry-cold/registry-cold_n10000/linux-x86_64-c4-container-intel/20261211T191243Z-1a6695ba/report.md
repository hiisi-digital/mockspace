# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 97% faster than the next best (index_part_sources)

lint_open_bare (123.88 us) leads index_part_sources (244.60 us) by 97%, a clear separation rather than a photo finish. CV 40.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -116.77 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 8355.9x slower than the field

ref_check (1035.13 ms) is 8355.9x the fastest (123.88 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_read shows alternating (throttle bounce) (autocorr -0.67)

cold_part_read's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {lint_open_bare, index_part_sources, cold_part_config, cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_churned, index_warm_open, index_warm_rollover, registry_check, index_cold, ref_index_warm} vs {ref_check} (570% apart)

The field splits into a fast tier {lint_open_bare, index_part_sources, cold_part_config, cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_churned, index_warm_open, index_warm_rollover, registry_check, index_cold, ref_index_warm} and a slow tier {ref_check} with a 570% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 8355.9x the fastest

Fastest lint_open_bare (123.88 us) to slowest ref_check (1035.13 ms): 8355.9x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_read is inconsistent: worst-20% is 11.2x its best-20%

cold_part_read's best 20% of batches run at 748.92 us but its worst 20% at 8.39 ms (11.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 123880.3 ns median (-99.9% vs baseline)
- 11 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 8355.85x (fastest 123880.3 ns, slowest 1035125307.8 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f049fc457e17e3 |
| Counter frequency | 2300229154 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 38819890ns | 39000388ns | 34016120ns | 38314671ns | 45139317ns | -67.95% |
| cold_part_close | 4992346ns | 4257153ns | 3588314ns | 4511515ns | 7838869ns | -95.88% |
| cold_part_config | 422601ns | 404081ns | 260319ns | 411836ns | 617180ns | -99.65% |
| cold_part_gather | 33500850ns | 32041748ns | 29524908ns | 32653332ns | 40019346ns | -72.34% |
| cold_part_parse | 27338591ns | 26968803ns | 25124483ns | 26818156ns | 31114008ns | -77.43% |
| cold_part_read | 2505025ns | 862220ns | 750359ns | 1125197ns | 8399174ns | -97.93% |
| cold_part_view | 15678484ns | 13572744ns | 11970323ns | 14394303ns | 23239189ns | -87.06% |
| index_cold | 141627866ns | 139706725ns | 121722267ns | 138196863ns | 171826473ns | +16.93% |
| index_open | 2131980ns | 2108107ns | 1891518ns | 2094647ns | 2484442ns | -98.24% |
| index_part_sources | 470017ns | 244809ns | 239591ns | 254548ns | 1346848ns | -99.61% |
| index_warm_churned | 140968212ns | 111219276ns | 96631937ns | 111054205ns | 275046505ns | +16.38% |
| index_warm_open | 128781513ns | 112149363ns | 99488209ns | 118991736ns | 187444150ns | +6.32% |
| index_warm_rollover | 145734240ns | 112254329ns | 96279237ns | 117062700ns | 281203866ns | +20.32% |
| lint_open_bare | 123204ns | 127439ns | 55791ns | 121704ns | 195118ns | -99.90% |
| ref_check | 1068121514ns | 1035128480ns | 889315516ns | 1014104665ns | 1408978063ns | +781.83% |
| ref_index_warm | 180788482ns | 154519848ns | 138290749ns | 163147199ns | 276210066ns | +49.26% |
| registry_check | 121124891ns | 116898445ns | 111907918ns | 118105746ns | 139399299ns | base |
| registry_index_warm | 108724928ns | 100578904ns | 94426784ns | 103324367ns | 139224756ns | -10.24% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 38810446ns | 33994094ns | 45130974ns | -67.96% | 0.000 |
| cold_part_close | 4986797ns | 3585516ns | 7834768ns | -95.88% | 0.002 |
| cold_part_config | 420251ns | 260082ns | 614257ns | -99.65% | 0.024 |
| cold_part_gather | 33495354ns | 29521018ns | 40015113ns | -72.35% | 0.000 |
| cold_part_parse | 27333864ns | 25119592ns | 31108627ns | -77.43% | 0.000 |
| cold_part_read | 2501383ns | 748923ns | 8393500ns | -97.93% | 0.004 |
| cold_part_view | 15672738ns | 11962758ns | 23232836ns | -87.06% | 0.001 |
| index_cold | 141624386ns | 121719347ns | 171822567ns | +16.93% | 0.000 |
| index_open | 2127746ns | 1888129ns | 2480028ns | -98.24% | 0.005 |
| index_part_sources | 468181ns | 239247ns | 1343156ns | -99.61% | 0.021 |
| index_warm_churned | 140964445ns | 96628871ns | 275042652ns | +16.38% | 0.000 |
| index_warm_open | 128777731ns | 99484992ns | 187440331ns | +6.32% | 0.000 |
| index_warm_rollover | 145730733ns | 96275778ns | 281200077ns | +20.32% | 0.000 |
| lint_open_bare | 119613ns | 52512ns | 190456ns | -99.90% | 0.084 |
| ref_check | 1068114606ns | 889312210ns | 1408974310ns | +781.86% | 0.000 |
| ref_index_warm | 180780368ns | 138287425ns | 276200029ns | +49.26% | 0.000 |
| registry_check | 121120219ns | 111903107ns | 139393100ns | base | 0.000 |
| registry_index_warm | 108721290ns | 94423663ns | 139221047ns | -10.24% | 0.000 |

## Performance model

- Peak throughput: **0.190 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.1% |
| cold_part_close | 0.002 | 1.2% |
| cold_part_config | 0.025 | 13.0% |
| cold_part_gather | 0.000 | 0.2% |
| cold_part_parse | 0.000 | 0.2% |
| cold_part_read | 0.012 | 6.1% |
| cold_part_view | 0.001 | 0.4% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.005 | 2.5% |
| index_part_sources | 0.041 | 21.5% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.081 | 42.4% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 38819890ns | 38819890ns | -67.95% |
| cold_part_close | 4992346ns | 4992346ns | -95.88% |
| cold_part_config | 422601ns | 422601ns | -99.65% |
| cold_part_gather | 33500850ns | 33500850ns | -72.34% |
| cold_part_parse | 27338591ns | 27338591ns | -77.43% |
| cold_part_read | 2505025ns | 2505025ns | -97.93% |
| cold_part_view | 15678484ns | 15678484ns | -87.06% |
| index_cold | 141627866ns | 141627866ns | +16.93% |
| index_open | 2131980ns | 2131980ns | -98.24% |
| index_part_sources | 470017ns | 470017ns | -99.61% |
| index_warm_churned | 140968212ns | 140968212ns | +16.38% |
| index_warm_open | 128781513ns | 128781513ns | +6.32% |
| index_warm_rollover | 145734240ns | 145734240ns | +20.32% |
| lint_open_bare | 123204ns | 123204ns | -99.90% |
| ref_check | 1068121514ns | 1068121514ns | +781.83% |
| ref_index_warm | 180788482ns | 180788482ns | +49.26% |
| registry_check | 121124891ns | 121124891ns | base |
| registry_index_warm | 108724928ns | 108724928ns | -10.24% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 116887537ns | base | --- | [112332143, 131410756] | --- | --- | --- | --- |
| cold_part_check | 38996591ns | -78179974.8ns (-66.9%) | [-81443307, -72374002]ns | [34914879, 41378467] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 4252506ns | -110668453.1ns (-94.7%) | [-125592537, -108015753]ns | [3761429, 5328766] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 402686ns | -116408795.9ns (-99.6%) | [-123868001, -112369776]ns | [270690, 487584] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 32036788ns | -82686288.5ns (-70.7%) | [-92303458, -81863070]ns | [30011996, 35528503] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 26965695ns | -90826133.0ns (-77.7%) | [-101769792, -86726080]ns | [25805855, 27434607] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 859543ns | -112312929.4ns (-96.1%) | [-128400627, -111534855]ns | [764112, 5942872] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 13570294ns | -100351534.7ns (-85.9%) | [-109128735, -97055428]ns | [13406580, 15919739] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 139704021ns | +19683635.2ns (+16.8%) | [+8032280, +34041554]ns | [128691748, 147136408] | YES | 0.0097 | 0.0074 | 0 |
| index_open | 2103413ns | -114775783.6ns (-98.2%) | [-122329929, -110863775]ns | [2073120, 2197528] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 244596ns | -115842304.4ns (-99.1%) | [-124099543, -112827546]ns | [241624, 270283] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 111215481ns | no significant difference | [-25682677, +13978182]ns | [102772921, 130151492] | no | 0.1343 | 0.1185 | 0 |
| index_warm_open | 112144982ns | no significant difference | [-19265775, +39106573]ns | [103340332, 177699864] | no | 0.3206 | 0.3018 | 0 |
| index_warm_rollover | 112251567ns | no significant difference | [-15693369, +13580654]ns | [98550945, 155252674] | no | 0.6072 | 0.6072 | 0 |
| lint_open_bare | 123880ns | -116768854.5ns (-99.9%) | [-124157586, -112941527]ns | [54274, 145830] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 1035125308ns | +922030453.8ns (+788.8%) | [+835240148, +934398930]ns | [962786436, 1054187820] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 154514859ns | +39976194.8ns (+34.2%) | [+25587093, +82815844]ns | [145728147, 178543448] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 100576577ns | -16958132.3ns (-14.5%) | [-23603623, -7335144]ns | [98115787, 115926413] | YES | 0.0427 | 0.0352 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 112332143ns | -64.7% | -96.2% | -99.6% | -73.3% | -77.0% | -99.3% | -88.0% | +24.6% | -98.0% | -99.8% | -1.8% | +58.2% | -12.3% | -99.9% | +757.1% | +36.2% | -12.7% |
| 1 | 2 | 117534709ns | -64.8% | -95.5% | -99.6% | -69.8% | -77.9% | -94.9% | -86.5% | +9.5% | -98.2% | -99.8% | +10.7% | -7.9% | +32.1% | -99.9% | +796.9% | +51.9% | -14.8% |
| 1 | 3 | 131410756ns | -73.4% | -97.1% | -99.8% | -73.2% | -79.1% | -99.4% | -89.8% | +12.0% | -98.4% | -99.8% | -21.8% | -21.4% | -10.3% | -100.0% | +687.7% | +10.9% | -11.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.332 | moderate- |
| cold_part_close | -0.604 | HIGH- (thermal bounce) |
| cold_part_config | -0.131 | ok |
| cold_part_gather | -0.200 | ok |
| cold_part_parse | -0.131 | ok |
| cold_part_read | -0.667 | HIGH- (thermal bounce) |
| cold_part_view | -0.666 | HIGH- (thermal bounce) |
| index_cold | -0.568 | HIGH- (thermal bounce) |
| index_open | -0.054 | ok |
| index_part_sources | -0.662 | HIGH- (thermal bounce) |
| index_warm_churned | -0.620 | HIGH- (thermal bounce) |
| index_warm_open | -0.134 | ok |
| index_warm_rollover | -0.592 | HIGH- (thermal bounce) |
| lint_open_bare | -0.283 | moderate- |
| ref_check | -0.292 | moderate- |
| ref_index_warm | -0.637 | HIGH- (thermal bounce) |
| registry_check | -0.043 | ok |
| registry_index_warm | -0.111 | ok |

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
- **index_warm_open**: won 2/3, lost 1/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 98422977.0ns | 38810446.2ns | 253.6% | HIGH |
| cold_part_close | 76662758.4ns | 4986796.8ns | 1537.3% | HIGH |
| cold_part_config | 395894.4ns | 420250.5ns | 94.2% | HIGH |
| cold_part_gather | 51012736.0ns | 33495354.4ns | 152.3% | HIGH |
| cold_part_parse | 9401614.9ns | 27333864.1ns | 34.4% | HIGH |
| cold_part_read | 359626.4ns | 2501382.6ns | 14.4% | HIGH |
| cold_part_view | 89903291.3ns | 15672738.2ns | 573.6% | HIGH |
| index_cold | 115811400.2ns | 141624385.6ns | 81.8% | HIGH |
| index_open | 207408872.6ns | 2127746.2ns | 9747.8% | HIGH |
| index_part_sources | 314535.1ns | 468181.0ns | 67.2% | HIGH |
| index_warm_churned | 1499958723.0ns | 140964444.8ns | 1064.1% | HIGH |
| index_warm_open | 143855917.0ns | 128777730.8ns | 111.7% | HIGH |
| index_warm_rollover | 178088235.8ns | 145730733.3ns | 122.2% | HIGH |
| lint_open_bare | 244937050.8ns | 119612.8ns | 204774.9% | HIGH |
| ref_check | 1610.3ns | 1068114605.5ns | 0.0% |  |
| ref_index_warm | 188979103.2ns | 180780368.3ns | 104.5% | HIGH |
| registry_check | 1704.5ns | 121120219.4ns | 0.0% |  |
| registry_index_warm | 132304212.5ns | 108721290.5ns | 121.7% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 33994093.5-45130974.1 ns)
  33994093.5 |
  34550937.6 |########################################
  35107781.6 |
  35664625.6 |##########################
  36221469.6 |
  36778313.7 |
  37335157.7 |
  37892001.7 |
  38448845.8 |##########################
  39005689.8 |
  39562533.8 |##########################
  40119377.8 |##########################
  40676221.9 |
  41233065.9 |#############
  41789909.9 |
  42346754.0 |
  42903598.0 |#############
  43460442.0 |
  44017286.0 |
  44574130.1 |
  (1 below, 1 above range)

cold_part_close (n=15, range 3585515.8-7834768.0 ns)
  3585515.8 |########################################
  3797978.4 |####################
  4010441.0 |
  4222903.6 |####################
  4435366.2 |
  4647828.8 |
  4860291.4 |
  5072754.0 |##########
  5285216.7 |##########
  5497679.3 |
  5710141.9 |
  5922604.5 |
  6135067.1 |##########
  6347529.7 |
  6559992.3 |##########
  6772454.9 |
  6984917.6 |
  7197380.2 |##########
  7409842.8 |
  7622305.4 |
  (1 below, 1 above range)

cold_part_config (n=15, range 260081.6-614257.3 ns)
  260081.6 |####################
  277790.4 |####################
  295499.1 |
  313207.9 |
  330916.7 |
  348625.5 |####################
  366334.3 |########################################
  384043.1 |
  401751.9 |####################
  419460.6 |
  437169.4 |####################
  454878.2 |####################
  472587.0 |########################################
  490295.8 |####################
  508004.6 |
  525713.4 |####################
  543422.2 |
  561130.9 |
  578839.7 |
  596548.5 |
  (2 below, 1 above range)

cold_part_gather (n=15, range 29521017.7-40015113.1 ns)
  29521017.7 |########################################
  30045722.5 |########################################
  30570427.2 |
  31095132.0 |
  31619836.8 |#############
  32144541.6 |
  32669246.3 |
  33193951.1 |
  33718655.9 |
  34243360.6 |#############
  34768065.4 |#############
  35292770.2 |##########################
  35817475.0 |
  36342179.7 |#############
  36866884.5 |
  37391589.3 |
  37916294.0 |
  38440998.8 |
  38965703.6 |#############
  39490408.4 |
  (1 below, 1 above range)

cold_part_parse (n=15, range 25119592.3-31108627.0 ns)
  25119592.3 |########################################
  25419044.0 |####################
  25718495.8 |########################################
  26017947.5 |####################
  26317399.2 |
  26616851.0 |
  26916302.7 |####################
  27215754.4 |########################################
  27515206.2 |####################
  27814657.9 |
  28114109.6 |
  28413561.4 |####################
  28713013.1 |####################
  29012464.8 |
  29311916.6 |
  29611368.3 |
  29910820.0 |
  30210271.8 |
  30509723.5 |####################
  30809175.2 |
  (1 below, 1 above range)

cold_part_read (n=15, range 748923.2-8393499.8 ns)
  748923.2 |########################################
  1131152.1 |####
  1513380.9 |
  1895609.7 |
  2277838.5 |
  2660067.4 |
  3042296.2 |####
  3424525.0 |
  3806753.8 |
  4188982.7 |
  4571211.5 |
  4953440.3 |
  5335669.2 |
  5717898.0 |####
  6100126.8 |
  6482355.6 |
  6864584.5 |
  7246813.3 |
  7629042.1 |
  8011270.9 |
  (1 below, 2 above range)

cold_part_view (n=15, range 11962757.6-23232835.7 ns)
  11962757.6 |################
  12526261.5 |
  13089765.4 |########################################
  13653269.3 |
  14216773.2 |
  14780277.1 |########
  15343781.0 |################
  15907284.9 |################
  16470788.8 |
  17034292.7 |
  17597796.6 |
  18161300.5 |
  18724804.4 |
  19288308.3 |
  19851812.2 |
  20415316.1 |
  20978820.0 |
  21542324.0 |
  22105827.9 |
  22669331.8 |
  (1 below, 2 above range)

index_cold (n=15, range 121719347.4-171822567.0 ns)
  121719347.4 |
  124224508.3 |#############
  126729669.3 |##########################
  129234830.3 |
  131739991.3 |##########################
  134245152.3 |
  136750313.3 |
  139255474.2 |########################################
  141760635.2 |
  144265796.2 |
  146770957.2 |#############
  149276118.2 |
  151781279.2 |
  154286440.2 |#############
  156791601.1 |
  159296762.1 |#############
  161801923.1 |
  164307084.1 |
  166812245.1 |
  169317406.1 |#############
  (2 below, 1 above range)

index_open (n=15, range 1888129.2-2480027.9 ns)
  1888129.2 |####################
  1917724.2 |####################
  1947319.1 |########################################
  1976914.0 |
  2006509.0 |####################
  2036103.9 |
  2065698.8 |####################
  2095293.8 |########################################
  2124888.7 |####################
  2154483.6 |
  2184078.6 |####################
  2213673.5 |
  2243268.4 |####################
  2272863.4 |
  2302458.3 |
  2332053.2 |
  2361648.2 |
  2391243.1 |
  2420838.0 |
  2450433.0 |########################################
  (1 below, 1 above range)

index_part_sources (n=15, range 239247.4-1343156.0 ns)
  239247.4 |########################################
  294442.8 |#######
  349638.3 |
  404833.7 |
  460029.1 |
  515224.6 |
  570420.0 |
  625615.4 |
  680810.8 |
  736006.3 |
  791201.7 |
  846397.1 |
  901592.6 |
  956788.0 |
  1011983.4 |
  1067178.9 |
  1122374.3 |
  1177569.7 |
  1232765.1 |
  1287960.6 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 96628870.6-275042651.9 ns)
  96628870.6 |########################
  105549559.7 |########################################
  114470248.7 |########
  123390937.8 |########
  132311626.9 |########
  141232315.9 |
  150153005.0 |########
  159073694.0 |
  167994383.1 |
  176915072.2 |
  185835761.2 |
  194756450.3 |
  203677139.4 |
  212597828.4 |
  221518517.5 |
  230439206.5 |
  239359895.6 |
  248280584.7 |
  257201273.7 |
  266121962.8 |
  (2 below, 1 above range)

index_warm_open (n=15, range 99484992.1-187440331.2 ns)
  99484992.1 |##########
  103882759.0 |########################################
  108280526.0 |####################
  112678292.9 |
  117076059.9 |
  121473826.9 |##########
  125871593.8 |
  130269360.8 |
  134667127.7 |
  139064894.7 |
  143462661.7 |##########
  147860428.6 |##########
  152258195.6 |
  156655962.5 |
  161053729.5 |
  165451496.4 |
  169849263.4 |
  174247030.4 |##########
  178644797.3 |##########
  183042564.3 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 96275777.7-281200076.7 ns)
  96275777.7 |########################################
  105521992.6 |################
  114768207.6 |########
  124014422.5 |################
  133260637.5 |
  142506852.4 |
  151753067.4 |########
  160999282.3 |
  170245497.3 |
  179491712.2 |
  188737927.2 |
  197984142.2 |################
  207230357.1 |
  216476572.1 |
  225722787.0 |
  234969002.0 |
  244215216.9 |
  253461431.9 |
  262707646.8 |
  271953861.8 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 52511.7-190455.5 ns)
  52511.7 |#############
  59408.9 |#############
  66306.1 |#############
  73203.2 |
  80100.4 |
  86997.6 |
  93894.8 |
  100792.0 |
  107689.2 |
  114586.4 |#############
  121483.6 |########################################
  128380.8 |
  135278.0 |
  142175.2 |##########################
  149072.4 |#############
  155969.6 |
  162866.8 |#############
  169764.0 |
  176661.1 |#############
  183558.3 |
  (2 below, 1 above range)

ref_check (n=15, range 889312210.1-1408974310.2 ns)
  889312210.1 |
  915295315.1 |#############
  941278420.1 |########################################
  967261525.1 |##########################
  993244630.1 |
  1019227735.1 |##########################
  1045210840.2 |########################################
  1071193945.2 |
  1097177050.2 |
  1123160155.2 |
  1149143260.2 |
  1175126365.2 |
  1201109470.2 |#############
  1227092575.2 |
  1253075680.2 |#############
  1279058785.2 |
  1305041890.2 |
  1331024995.2 |
  1357008100.2 |
  1382991205.2 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 138287424.8-276200028.8 ns)
  138287424.8 |#############
  145183055.0 |##########################
  152078685.2 |########################################
  158974315.4 |#############
  165869945.6 |
  172765575.8 |##########################
  179661206.0 |
  186556836.2 |
  193452466.4 |##########################
  200348096.6 |
  207243726.8 |
  214139357.0 |
  221034987.2 |
  227930617.4 |
  234826247.6 |
  241721877.8 |#############
  248617508.0 |
  255513138.2 |
  262408768.4 |
  269304398.6 |
  (2 below, 1 above range)

registry_check (n=15, range 111903107.0-139393099.8 ns)
  111903107.0 |########################################
  113277606.6 |
  114652106.3 |
  116026605.9 |####################
  117401105.5 |##########
  118775605.2 |##########
  120150104.8 |
  121524604.5 |
  122899104.1 |
  124273603.8 |##########
  125648103.4 |
  127022603.0 |
  128397102.7 |##########
  129771602.3 |
  131146102.0 |##########
  132520601.6 |
  133895101.3 |
  135269600.9 |
  136644100.5 |
  138018600.2 |
  (2 below, 2 above range)

registry_index_warm (n=15, range 94423663.0-139221046.5 ns)
  94423663.0 |##########################
  96663532.2 |########################################
  98903401.4 |##########################
  101143270.6 |
  103383139.7 |#############
  105623008.9 |#############
  107862878.1 |#############
  110102747.3 |
  112342616.4 |
  114582485.6 |#############
  116822354.8 |
  119062224.0 |
  121302093.1 |
  123541962.3 |#############
  125781831.5 |
  128021700.7 |
  130261569.8 |
  132501439.0 |
  134741308.2 |
  136981177.4 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=252.2% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=33.9% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1771.4% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=33.0% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=108.6% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=154.0% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=34.5% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=124.7% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 11.2x (possible bimodal distribution)
- **cold_part_read**: bridge=41.4% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=29.7% (high variance, measurements may be unstable)
- **cold_part_view**: bridge=627.5% of algo (FFI overhead may distort results)
- **index_cold**: bridge=85.6% of algo (FFI overhead may distort results)
- **index_open**: bridge=9508.7% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=165.8% (high variance, measurements may be unstable)
- **index_part_sources**: worst_20/best_20 = 5.6x (possible bimodal distribution)
- **index_part_sources**: bridge=125.3% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=76.4% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1243.0% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=26.0% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=121.2% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=58.8% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=138.1% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=42.2% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 3.6x (possible bimodal distribution)
- **lint_open_bare**: bridge=174974.7% of algo (FFI overhead may distort results)
- **ref_index_warm**: CV=33.8% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=94.1% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=108.0% of algo (FFI overhead may distort results)
