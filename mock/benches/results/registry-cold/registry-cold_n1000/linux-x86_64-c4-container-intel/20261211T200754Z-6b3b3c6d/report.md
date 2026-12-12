# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 53% faster than the next best (index_part_sources)

lint_open_bare (52.52 us) leads index_part_sources (80.57 us) by 53%, a clear separation rather than a photo finish. CV 46.1%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 99% (significant)

lint_open_bare is -9.70 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 2760.1x slower than the field

ref_check (144.97 ms) is 2760.1x the fastest (52.52 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_part_sources shows alternating (throttle bounce) (autocorr -0.67)

index_part_sources's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 2760.1x the fastest

Fastest lint_open_bare (52.52 us) to slowest ref_check (144.97 ms): 2760.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_check is inconsistent: worst-20% is 11.3x its best-20%

cold_part_check's best 20% of batches run at 2.71 ms but its worst 20% at 30.62 ms (11.3x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 52522.6 ns median (-99.5% vs baseline)
- 12 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 2760.08x (fastest 52522.6 ns, slowest 144966351.0 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04c36dc1b242b |
| Counter frequency | 2300289928 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 8640185ns | 2935398ns | 2710648ns | 3288698ns | 30624183ns | -24.51% |
| cold_part_close | 256017ns | 253249ns | 200566ns | 248591ns | 333744ns | -97.76% |
| cold_part_config | 343869ns | 306608ns | 248536ns | 329009ns | 483783ns | -97.00% |
| cold_part_gather | 8203262ns | 2675931ns | 2598263ns | 3875236ns | 26792337ns | -28.33% |
| cold_part_parse | 2468996ns | 2442538ns | 2359942ns | 2442764ns | 2656746ns | -78.43% |
| cold_part_read | 101071ns | 85035ns | 74300ns | 94658ns | 147082ns | -99.12% |
| cold_part_view | 1793766ns | 780218ns | 730265ns | 774596ns | 5914778ns | -84.33% |
| index_cold | 11658071ns | 11122495ns | 9324285ns | 11028596ns | 15880281ns | +1.85% |
| index_open | 544284ns | 526420ns | 434925ns | 544124ns | 654123ns | -95.24% |
| index_part_sources | 74956ns | 81189ns | 45713ns | 73358ns | 108992ns | -99.35% |
| index_warm_churned | 8319626ns | 7440307ns | 7105878ns | 7679038ns | 11455137ns | -27.32% |
| index_warm_open | 7880181ns | 7250198ns | 6922241ns | 7348625ns | 10432787ns | -31.15% |
| index_warm_rollover | 9511319ns | 9450449ns | 7241267ns | 9380551ns | 12173674ns | -16.90% |
| lint_open_bare | 65698ns | 56782ns | 46176ns | 60026ns | 102237ns | -99.43% |
| ref_check | 146050081ns | 144971101ns | 116019497ns | 146256828ns | 175460423ns | +1175.97% |
| ref_index_warm | 57329699ns | 56537835ns | 53338649ns | 56702586ns | 63202088ns | +400.86% |
| registry_check | 11446168ns | 9748919ns | 9467988ns | 10826683ns | 15282802ns | base |
| registry_index_warm | 11695507ns | 8707252ns | 7769361ns | 8697715ns | 24615027ns | +2.18% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 8635664ns | 2708410ns | 30617080ns | -24.52% | 0.000 |
| cold_part_close | 252096ns | 198614ns | 327902ns | -97.80% | 0.004 |
| cold_part_config | 341894ns | 248348ns | 477145ns | -97.01% | 0.003 |
| cold_part_gather | 8198688ns | 2592864ns | 26788221ns | -28.34% | 0.000 |
| cold_part_parse | 2466616ns | 2358721ns | 2653470ns | -78.44% | 0.000 |
| cold_part_read | 99319ns | 74137ns | 143141ns | -99.13% | 0.010 |
| cold_part_view | 1789681ns | 727894ns | 5907137ns | -84.36% | 0.001 |
| index_cold | 11654686ns | 9320992ns | 15876803ns | +1.87% | 0.000 |
| index_open | 541403ns | 431944ns | 650705ns | -95.27% | 0.002 |
| index_part_sources | 72508ns | 44263ns | 102668ns | -99.37% | 0.014 |
| index_warm_churned | 8316568ns | 7103598ns | 11451696ns | -27.31% | 0.000 |
| index_warm_open | 7877065ns | 6919453ns | 10429857ns | -31.15% | 0.000 |
| index_warm_rollover | 9508480ns | 7238679ns | 12170537ns | -16.89% | 0.000 |
| lint_open_bare | 62478ns | 43447ns | 99223ns | -99.45% | 0.016 |
| ref_check | 146045364ns | 116013325ns | 175454608ns | +1176.54% | 0.000 |
| ref_index_warm | 57325540ns | 53334758ns | 63198287ns | +401.07% | 0.000 |
| registry_check | 11440677ns | 9465116ns | 15278935ns | base | 0.000 |
| registry_index_warm | 11691162ns | 7765278ns | 24610389ns | +2.19% | 0.000 |

## Performance model

- Peak throughput: **0.023 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 1.5% |
| cold_part_close | 0.004 | 17.3% |
| cold_part_config | 0.003 | 14.2% |
| cold_part_gather | 0.000 | 1.6% |
| cold_part_parse | 0.000 | 1.8% |
| cold_part_read | 0.012 | 53.9% |
| cold_part_view | 0.001 | 5.6% |
| index_cold | 0.000 | 0.4% |
| index_open | 0.002 | 8.3% |
| index_part_sources | 0.012 | 53.9% |
| index_warm_churned | 0.000 | 0.6% |
| index_warm_open | 0.000 | 0.6% |
| index_warm_rollover | 0.000 | 0.5% |
| lint_open_bare | 0.019 | 82.7% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.4% |
| registry_index_warm | 0.000 | 0.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 8640185ns | 8640185ns | -24.51% |
| cold_part_close | 256017ns | 256017ns | -97.76% |
| cold_part_config | 343869ns | 343869ns | -97.00% |
| cold_part_gather | 8203262ns | 8203262ns | -28.33% |
| cold_part_parse | 2468996ns | 2468996ns | -78.43% |
| cold_part_read | 101071ns | 101071ns | -99.12% |
| cold_part_view | 1793766ns | 1793766ns | -84.33% |
| index_cold | 11658071ns | 11658071ns | +1.85% |
| index_open | 544284ns | 544284ns | -95.24% |
| index_part_sources | 74956ns | 74956ns | -99.35% |
| index_warm_churned | 8319626ns | 8319626ns | -27.32% |
| index_warm_open | 7880181ns | 7880181ns | -31.15% |
| index_warm_rollover | 9511319ns | 9511319ns | -16.90% |
| lint_open_bare | 65698ns | 65698ns | -99.43% |
| ref_check | 146050081ns | 146050081ns | +1175.97% |
| ref_index_warm | 57329699ns | 57329699ns | +400.86% |
| registry_check | 11446168ns | 11446168ns | base |
| registry_index_warm | 11695507ns | 11695507ns | +2.18% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 9747130ns | base | --- | [9644545, 15120710] | --- | --- | --- | --- |
| cold_part_check | 2932476ns | -6829431.5ns (-70.1%) | [-6960089, -6433058]ns | [2743634, 19332707] | YES | 0.0427 | 0.0352 | 0 |
| cold_part_close | 250706ns | -9529888.9ns (-97.8%) | [-14297972, -9378802]ns | [200191, 265743] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 305134ns | -9481900.4ns (-97.3%) | [-13958054, -9377491]ns | [253446, 397552] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 2673061ns | no significant difference | [-10946223, +2997961]ns | [2601810, 18772233] | no | 0.1343 | 0.1185 | 0 |
| cold_part_parse | 2441170ns | -7421941.5ns (-76.1%) | [-11896205, -7279252]ns | [2385682, 2463573] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 80606ns | -9667822.1ns (-99.2%) | [-14391263, -9527908]ns | [76622, 125158] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 777394ns | -8967049.4ns (-92.0%) | [-9388433, -8859679]ns | [752257, 792460] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 11118768ns | no significant difference | [-675314, +1413054]ns | [9685738, 14665294] | no | 1.0000 | 1.0000 | 0 |
| index_open | 522600ns | -9183114.7ns (-94.2%) | [-13892157, -9118891]ns | [506910, 633184] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 80572ns | -9695712.6ns (-99.5%) | [-14300419, -9602503]ns | [46226, 81618] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 7437975ns | -2333359.2ns (-23.9%) | [-5676227, -1931715]ns | [7267746, 7514179] | YES | 0.0097 | 0.0074 | 0 |
| index_warm_open | 7247137ns | -2737765.2ns (-28.1%) | [-6191586, -2376620]ns | [7095057, 7386447] | YES | 0.0015 | 0.0010 | 0 |
| index_warm_rollover | 9447136ns | no significant difference | [-7216535, +2033227]ns | [7263918, 12047810] | no | 1.0000 | 1.0000 | 0 |
| lint_open_bare | 52523ns | -9696992.8ns (-99.5%) | [-14319944, -9591352]ns | [50138, 65892] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 144966351ns | +135328905.2ns (+1388.4%) | [+110696531, +155723400]ns | [120341076, 164866476] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 56533975ns | +47032580.1ns (+482.5%) | [+43231581, +48610936]ns | [54650875, 57695756] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 8702520ns | -1828034.9ns (-18.8%) | [-4805839, -1522404]ns | [7919095, 9273822] | YES | 0.0097 | 0.0074 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 15120710ns | +27.9% | -98.7% | -97.4% | -82.3% | -83.7% | -99.5% | -94.8% | -3.0% | -96.6% | -99.5% | -50.3% | -51.2% | -52.0% | -99.6% | +990.3% | +268.4% | -38.7% |
| 1 | 2 | 9644545ns | -71.6% | -97.2% | -97.4% | -73.0% | -75.3% | -98.7% | -92.2% | +15.3% | -94.6% | -99.5% | -22.7% | -24.9% | -2.0% | -99.5% | +1147.8% | +498.2% | -17.9% |
| 1 | 3 | 9744444ns | -69.9% | -97.3% | -96.9% | +92.6% | -74.8% | -99.2% | -92.2% | -0.6% | -93.5% | -99.2% | -25.4% | -27.2% | +23.6% | -99.5% | +1405.7% | +460.8% | -17.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.172 | ok |
| cold_part_close | -0.168 | ok |
| cold_part_config | -0.400 | moderate- |
| cold_part_gather | -0.169 | ok |
| cold_part_parse | -0.666 | HIGH- (thermal bounce) |
| cold_part_read | -0.664 | HIGH- (thermal bounce) |
| cold_part_view | -0.336 | moderate- |
| index_cold | -0.038 | ok |
| index_open | -0.106 | ok |
| index_part_sources | -0.667 | HIGH- (thermal bounce) |
| index_warm_churned | -0.059 | ok |
| index_warm_open | -0.000 | ok |
| index_warm_rollover | -0.002 | ok |
| lint_open_bare | -0.183 | ok |
| ref_check | -0.557 | HIGH- (thermal bounce) |
| ref_index_warm | -0.589 | HIGH- (thermal bounce) |
| registry_check | -0.176 | ok |
| registry_index_warm | -0.222 | moderate- |

**Consistency summary:**

- **cold_part_check**: won 2/3, lost 1/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 2/3, lost 1/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 2/3, lost 1/3
- **index_open**: won 3/3, lost 0/3
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 26210032.9ns | 8635663.9ns | 303.5% | HIGH |
| cold_part_close | 7642098.8ns | 252095.8ns | 3031.4% | HIGH |
| cold_part_config | 63631.7ns | 341893.6ns | 18.6% | HIGH |
| cold_part_gather | 9000718.7ns | 8198688.3ns | 109.8% | HIGH |
| cold_part_parse | 765613.2ns | 2466615.7ns | 31.0% | HIGH |
| cold_part_read | 320093.3ns | 99319.3ns | 322.3% | HIGH |
| cold_part_view | 9836219.3ns | 1789680.6ns | 549.6% | HIGH |
| index_cold | 11848978.7ns | 11654685.6ns | 101.7% | HIGH |
| index_open | 18888638.7ns | 541403.0ns | 3488.8% | HIGH |
| index_part_sources | 392635.4ns | 72507.6ns | 541.5% | HIGH |
| index_warm_churned | 108349160.6ns | 8316568.1ns | 1302.8% | HIGH |
| index_warm_open | 9847639.5ns | 7877064.7ns | 125.0% | HIGH |
| index_warm_rollover | 13794666.8ns | 9508480.4ns | 145.1% | HIGH |
| lint_open_bare | 17799715.5ns | 62478.2ns | 28489.5% | HIGH |
| ref_check | 1673.3ns | 146045364.1ns | 0.0% |  |
| ref_index_warm | 60088514.5ns | 57325540.1ns | 104.8% | HIGH |
| registry_check | 1406.9ns | 11440676.8ns | 0.0% |  |
| registry_index_warm | 12846839.2ns | 11691162.4ns | 109.9% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 2708409.8-30617079.6 ns)
  2708409.8 |########################################
  4103843.3 |##########
  5499276.8 |
  6894710.3 |
  8290143.8 |
  9685577.3 |
  11081010.8 |
  12476444.3 |
  13871877.8 |
  15267311.2 |
  16662744.7 |
  18058178.2 |#####
  19453611.7 |
  20849045.2 |
  22244478.7 |
  23639912.2 |
  25035345.7 |
  26430779.2 |
  27826212.7 |
  29221646.1 |
  (2 below, 2 above range)

cold_part_close (n=15, range 198614.5-327901.9 ns)
  198614.5 |####################
  205078.8 |####################
  211543.2 |####################
  218007.6 |
  224471.9 |####################
  230936.3 |####################
  237400.7 |
  243865.1 |
  250329.4 |########################################
  256793.8 |
  263258.2 |########################################
  269722.5 |
  276186.9 |####################
  282651.3 |
  289115.6 |
  295580.0 |####################
  302044.4 |
  308508.8 |
  314973.1 |
  321437.5 |
  (2 below, 2 above range)

cold_part_config (n=15, range 248347.8-477145.5 ns)
  248347.8 |########################################
  259787.7 |####################
  271227.5 |########################################
  282667.4 |####################
  294107.3 |####################
  305547.2 |
  316987.1 |
  328427.0 |
  339866.8 |####################
  351306.7 |
  362746.6 |
  374186.5 |
  385626.4 |########################################
  397066.3 |####################
  408506.2 |
  419946.0 |####################
  431385.9 |
  442825.8 |####################
  454265.7 |
  465705.6 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 2592864.4-26788221.0 ns)
  2592864.4 |########################################
  3802632.2 |
  5012400.1 |
  6222167.9 |
  7431935.7 |
  8641703.5 |
  9851471.4 |
  11061239.2 |
  12271007.0 |####
  13480774.9 |
  14690542.7 |
  15900310.5 |
  17110078.3 |
  18319846.2 |####
  19529614.0 |
  20739381.8 |
  21949149.7 |
  23158917.5 |
  24368685.3 |
  25578453.1 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 2358721.5-2653470.2 ns)
  2358721.5 |####################
  2373458.9 |####################
  2388196.3 |########################################
  2402933.8 |####################
  2417671.2 |####################
  2432408.6 |####################
  2447146.1 |####################
  2461883.5 |####################
  2476620.9 |########################################
  2491358.4 |
  2506095.8 |
  2520833.3 |####################
  2535570.7 |
  2550308.1 |
  2565045.6 |
  2579783.0 |
  2594520.4 |
  2609257.9 |
  2623995.3 |
  2638732.7 |
  (1 below, 2 above range)

cold_part_read (n=15, range 74137.3-143141.2 ns)
  74137.3 |########################################
  77587.5 |################
  81037.7 |
  84487.9 |
  87938.1 |
  91388.3 |
  94838.5 |
  98288.7 |
  101738.9 |########
  105189.1 |
  108639.2 |
  112089.4 |################
  115539.6 |########
  118989.8 |
  122440.0 |########
  125890.2 |
  129340.4 |########
  132790.6 |
  136240.8 |
  139691.0 |
  (1 below, 1 above range)

cold_part_view (n=15, range 727893.6-5907137.4 ns)
  727893.6 |########################################
  986855.8 |
  1245818.0 |
  1504780.2 |
  1763742.4 |
  2022704.5 |
  2281666.7 |
  2540628.9 |
  2799591.1 |
  3058553.3 |###
  3317515.5 |
  3576477.7 |
  3835439.9 |
  4094402.0 |
  4353364.2 |
  4612326.4 |
  4871288.6 |
  5130250.8 |
  5389213.0 |
  5648175.2 |
  (1 below, 1 above range)

index_cold (n=15, range 9320991.8-15876802.9 ns)
  9320991.8 |##########################
  9648782.3 |########################################
  9976572.9 |#############
  10304363.4 |
  10632154.0 |
  10959944.6 |#############
  11287735.1 |##########################
  11615525.7 |#############
  11943316.2 |
  12271106.8 |
  12598897.3 |
  12926687.9 |
  13254478.5 |
  13582269.0 |
  13910059.6 |#############
  14237850.1 |
  14565640.7 |#############
  14893431.3 |#############
  15221221.8 |
  15549012.4 |
  (1 below, 1 above range)

index_open (n=15, range 431944.2-650705.2 ns)
  431944.2 |####################
  442882.2 |
  453820.3 |
  464758.3 |
  475696.4 |
  486634.4 |########################################
  497572.5 |####################
  508510.5 |########################################
  519448.6 |####################
  530386.6 |####################
  541324.7 |
  552262.7 |
  563200.8 |
  574138.8 |
  585076.9 |########################################
  596014.9 |
  606953.0 |
  617891.0 |####################
  628829.1 |####################
  639767.1 |
  (1 below, 2 above range)

index_part_sources (n=15, range 44263.4-102667.8 ns)
  44263.4 |####################
  47183.6 |##########
  50103.8 |##########
  53024.1 |
  55944.3 |
  58864.5 |##########
  61784.7 |
  64704.9 |
  67625.1 |
  70545.4 |
  73465.6 |##########
  76385.8 |
  79306.0 |########################################
  82226.2 |
  85146.5 |####################
  88066.7 |
  90986.9 |##########
  93907.1 |
  96827.3 |
  99747.5 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 7103598.1-11451696.0 ns)
  7103598.1 |########################################
  7321003.0 |################################
  7538407.9 |
  7755812.8 |
  7973217.7 |
  8190622.6 |
  8408027.5 |########
  8625432.4 |########
  8842837.3 |
  9060242.2 |
  9277647.1 |
  9495051.9 |
  9712456.8 |
  9929861.7 |
  10147266.6 |
  10364671.5 |
  10582076.4 |########
  10799481.3 |
  11016886.2 |
  11234291.1 |########
  (1 below, 1 above range)

index_warm_open (n=15, range 6919452.8-10429857.3 ns)
  6919452.8 |########
  7094973.0 |########################################
  7270493.2 |########################
  7446013.5 |
  7621533.7 |
  7797053.9 |
  7972574.1 |
  8148094.4 |########
  8323614.6 |
  8499134.8 |########
  8674655.1 |
  8850175.3 |
  9025695.5 |
  9201215.7 |
  9376736.0 |
  9552256.2 |
  9727776.4 |
  9903296.6 |
  10078816.9 |
  10254337.1 |
  (2 below, 2 above range)

index_warm_rollover (n=15, range 7238678.8-12170537.2 ns)
  7238678.8 |########################################
  7485271.7 |
  7731864.6 |
  7978457.5 |
  8225050.5 |########
  8471643.4 |
  8718236.3 |
  8964829.2 |
  9211422.1 |########
  9458015.1 |
  9704608.0 |
  9951200.9 |########
  10197793.8 |
  10444386.7 |
  10690979.7 |########
  10937572.6 |
  11184165.5 |
  11430758.4 |########
  11677351.4 |
  11923944.3 |########################
  (1 below, 1 above range)

lint_open_bare (n=15, range 43446.7-99222.7 ns)
  43446.7 |########################################
  46235.5 |#############
  49024.3 |##########################
  51813.1 |#############
  54601.9 |
  57390.7 |
  60179.5 |#############
  62968.3 |
  65757.1 |########################################
  68545.9 |
  71334.7 |
  74123.5 |
  76912.3 |##########################
  79701.1 |
  82489.9 |
  85278.7 |
  88067.5 |
  90856.3 |
  93645.1 |
  96433.9 |
  (1 below, 1 above range)

ref_check (n=15, range 116013325.4-175454607.8 ns)
  116013325.4 |
  118985389.5 |########################################
  121957453.6 |
  124929517.8 |####################
  127901581.9 |
  130873646.0 |
  133845710.1 |####################
  136817774.2 |
  139789838.4 |
  142761902.5 |########################################
  145733966.6 |####################
  148706030.7 |
  151678094.8 |
  154650159.0 |
  157622223.1 |
  160594287.2 |####################
  163566351.3 |####################
  166538415.4 |
  169510479.6 |########################################
  172482543.7 |####################
  (2 below, 1 above range)

ref_index_warm (n=15, range 53334758.2-63198286.7 ns)
  53334758.2 |
  53827934.6 |
  54321111.0 |##########################
  54814287.5 |#############
  55307463.9 |##########################
  55800640.3 |
  56293816.7 |#############
  56786993.2 |
  57280169.6 |########################################
  57773346.0 |
  58266522.4 |
  58759698.9 |
  59252875.3 |
  59746051.7 |
  60239228.2 |#############
  60732404.6 |#############
  61225581.0 |
  61718757.4 |
  62211933.9 |
  62705110.3 |#############
  (2 below, 1 above range)

registry_check (n=15, range 9465115.7-15278934.8 ns)
  9465115.7 |########################################
  9755806.6 |#####
  10046497.6 |#####
  10337188.5 |
  10627879.5 |
  10918570.4 |
  11209261.4 |
  11499952.4 |
  11790643.3 |
  12081334.3 |
  12372025.2 |
  12662716.2 |
  12953407.1 |
  13244098.1 |
  13534789.1 |
  13825480.0 |
  14116171.0 |#####
  14406861.9 |#####
  14697552.9 |
  14988243.8 |###########
  (1 below, 1 above range)

registry_index_warm (n=15, range 7765278.2-24610388.7 ns)
  7765278.2 |########################################
  8607533.7 |################################
  9449789.3 |
  10292044.8 |################
  11134300.3 |
  11976555.8 |########
  12818811.4 |
  13661066.9 |
  14503322.4 |
  15345577.9 |
  16187833.5 |
  17030089.0 |
  17872344.5 |
  18714600.0 |
  19556855.6 |
  20399111.1 |
  21241366.6 |
  22083622.2 |
  22925877.7 |
  23768133.2 |
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: CV=134.1% (high variance, measurements may be unstable)
- **cold_part_check**: worst_20/best_20 = 11.3x (possible bimodal distribution)
- **cold_part_check**: bridge=272.6% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=3279.1% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=26.0% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=17.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: CV=122.2% (high variance, measurements may be unstable)
- **cold_part_gather**: worst_20/best_20 = 10.3x (possible bimodal distribution)
- **cold_part_gather**: bridge=150.0% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=27.6% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=28.6% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=349.8% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=181.0% (high variance, measurements may be unstable)
- **cold_part_view**: worst_20/best_20 = 8.1x (possible bimodal distribution)
- **cold_part_view**: bridge=827.4% of algo (FFI overhead may distort results)
- **index_cold**: CV=21.6% (high variance, measurements may be unstable)
- **index_cold**: bridge=107.4% of algo (FFI overhead may distort results)
- **index_open**: bridge=4003.1% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=31.1% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=474.8% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=20.1% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1331.6% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=127.4% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=21.8% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=131.4% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=38.8% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=32128.7% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=102.7% of algo (FFI overhead may distort results)
- **registry_check**: CV=21.8% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=91.0% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 3.2x (possible bimodal distribution)
- **registry_index_warm**: bridge=97.7% of algo (FFI overhead may distort results)
