# registry-cold: the registry check from nothing and through a warm index

16 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_config dominates: 1208% faster than the next best (cold_part_read)

cold_part_config (355.85 us) leads cold_part_read (4.65 ms) by 1208%, a clear separation rather than a photo finish. CV 13.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_config beats baseline by 100% (significant)

cold_part_config is -476.00 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 8539.8x slower than the field

ref_check (3038.89 ms) is 8539.8x the fastest (355.85 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### registry_check shows alternating (throttle bounce) (autocorr -0.67)

registry_check's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_config} vs {cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_churned, index_warm_rollover, index_warm_open, registry_index_warm, ref_index_warm, registry_check, index_cold, ref_check} (1208% apart)

The field splits into a fast tier {cold_part_config} and a slow tier {cold_part_read, index_open, cold_part_close, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_churned, index_warm_rollover, index_warm_open, registry_index_warm, ref_index_warm, registry_check, index_cold, ref_check} with a 1208% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 8539.8x the fastest

Fastest cold_part_config (355.85 us) to slowest ref_check (3038.89 ms): 8539.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_check is inconsistent: worst-20% is 2.9x its best-20%

registry_check's best 20% of batches run at 385.02 ms but its worst 20% at 1123.70 ms (2.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_config** at 355852.4 ns median (-99.9% vs baseline)
- 12 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 8539.76x (fastest 355852.4 ns, slowest 3038893922.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f038f5b43d1d19 |
| Counter frequency | 2300215174 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 154374205ns | 140501590ns | 126002312ns | 143400536ns | 215667104ns | -75.44% |
| cold_part_close | 19069223ns | 18435816ns | 12856722ns | 18819006ns | 26032372ns | -96.97% |
| cold_part_config | 355469ns | 356972ns | 294351ns | 351910ns | 427263ns | -99.94% |
| cold_part_gather | 103583897ns | 96220699ns | 93938415ns | 97929875ns | 130191443ns | -83.52% |
| cold_part_parse | 101498011ns | 84553240ns | 76955623ns | 97542101ns | 137908127ns | -83.85% |
| cold_part_read | 4960714ns | 4657127ns | 3057535ns | 4845829ns | 7208548ns | -99.21% |
| cold_part_view | 49982584ns | 49169377ns | 41025935ns | 49563324ns | 60197012ns | -92.05% |
| index_cold | 637036054ns | 514849861ns | 444206282ns | 564859222ns | 1046396322ns | +1.34% |
| index_open | 6772513ns | 6446073ns | 6003402ns | 6601447ns | 8054823ns | -98.92% |
| index_warm_churned | 449131210ns | 371675625ns | 328929398ns | 379820306ns | 777265737ns | -28.55% |
| index_warm_open | 377504168ns | 375311471ns | 319006073ns | 376111720ns | 440179605ns | -39.95% |
| index_warm_rollover | 436096258ns | 373979008ns | 322974590ns | 376285107ns | 728651380ns | -30.63% |
| ref_check | 3264882191ns | 3038897746ns | 2747976181ns | 3112040107ns | 4240314452ns | +419.36% |
| ref_index_warm | 470166478ns | 443283278ns | 391033396ns | 455222042ns | 594132870ns | -25.21% |
| registry_check | 628636462ns | 476401542ns | 385024454ns | 544814233ns | 1123715158ns | base |
| registry_index_warm | 427131382ns | 379324347ns | 322205945ns | 382238552ns | 666735310ns | -32.05% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 154367812ns | 125998230ns | 215660351ns | -75.44% | 0.000 |
| cold_part_close | 19062580ns | 12850524ns | 26023960ns | -96.97% | 0.002 |
| cold_part_config | 352987ns | 293691ns | 426213ns | -99.94% | 0.085 |
| cold_part_gather | 103577856ns | 93935062ns | 130183311ns | -83.52% | 0.000 |
| cold_part_parse | 101490591ns | 76951970ns | 137902936ns | -83.86% | 0.000 |
| cold_part_read | 4955623ns | 3054655ns | 7199200ns | -99.21% | 0.006 |
| cold_part_view | 49976243ns | 41022241ns | 60189017ns | -92.05% | 0.001 |
| index_cold | 637032379ns | 444202645ns | 1046393178ns | +1.34% | 0.000 |
| index_open | 6768661ns | 5999527ns | 8050815ns | -98.92% | 0.004 |
| index_warm_churned | 449127035ns | 328924671ns | 777261712ns | -28.55% | 0.000 |
| index_warm_open | 377500443ns | 319002575ns | 440176153ns | -39.95% | 0.000 |
| index_warm_rollover | 436092465ns | 322970566ns | 728647377ns | -30.63% | 0.000 |
| ref_check | 3264875081ns | 2747966832ns | 4240310455ns | +419.36% | 0.000 |
| ref_index_warm | 470162488ns | 391030258ns | 594128857ns | -25.21% | 0.000 |
| registry_check | 628629278ns | 385020262ns | 1123703355ns | base | 0.000 |
| registry_index_warm | 427127165ns | 322201649ns | 666731795ns | -32.05% | 0.000 |

## Performance model

- Peak throughput: **0.102 Gops/s** (cold_part_config; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.2% |
| cold_part_close | 0.002 | 1.6% |
| cold_part_config | 0.084 | 82.5% |
| cold_part_gather | 0.000 | 0.3% |
| cold_part_parse | 0.000 | 0.3% |
| cold_part_read | 0.006 | 6.3% |
| cold_part_view | 0.001 | 0.6% |
| index_cold | 0.000 | 0.1% |
| index_open | 0.005 | 4.6% |
| index_warm_churned | 0.000 | 0.1% |
| index_warm_open | 0.000 | 0.1% |
| index_warm_rollover | 0.000 | 0.1% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.1% |
| registry_index_warm | 0.000 | 0.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 154374205ns | 154374205ns | -75.44% |
| cold_part_close | 19069223ns | 19069223ns | -96.97% |
| cold_part_config | 355469ns | 355469ns | -99.94% |
| cold_part_gather | 103583897ns | 103583897ns | -83.52% |
| cold_part_parse | 101498011ns | 101498011ns | -83.85% |
| cold_part_read | 4960714ns | 4960714ns | -99.21% |
| cold_part_view | 49982584ns | 49982584ns | -92.05% |
| index_cold | 637036054ns | 637036054ns | +1.34% |
| index_open | 6772513ns | 6772513ns | -98.92% |
| index_warm_churned | 449131210ns | 449131210ns | -28.55% |
| index_warm_open | 377504168ns | 377504168ns | -39.95% |
| index_warm_rollover | 436096258ns | 436096258ns | -30.63% |
| ref_check | 3264882191ns | 3264882191ns | +419.36% |
| ref_index_warm | 470166478ns | 470166478ns | -25.21% |
| registry_check | 628636462ns | 628636462ns | base |
| registry_index_warm | 427131382ns | 427131382ns | -32.05% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 476387005ns | base | --- | [422454862, 690677690] | --- | --- | --- | --- |
| cold_part_check | 140496712ns | -340733238.5ns (-71.5%) | [-562159453, -251372682]ns | [135653766, 146806599] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 18431189ns | -464369740.4ns (-97.5%) | [-677779399, -372602068]ns | [14427504, 25171013] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 355852ns | -476003375.0ns (-99.9%) | [-690377505, -390298827]ns | [319776, 383630] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 96199265ns | -379152012.2ns (-79.6%) | [-596209551, -293114656]ns | [94786951, 103137346] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 84541941ns | -397936623.6ns (-83.5%) | [-609081127, -310287679]ns | [77187930, 132130211] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 4652937ns | -469348467.4ns (-98.5%) | [-688964204, -416348268]ns | [3755967, 6106594] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 49166029ns | -423437334.4ns (-88.9%) | [-641156335, -345381184]ns | [43233024, 51379075] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 514846767ns | no significant difference | [-175830923, +162120122]ns | [487713579, 698451888] | no | 1.0000 | 1.0000 | 0 |
| index_open | 6442466ns | -469137831.1ns (-98.5%) | [-684620669, -414487144]ns | [6236156, 7249174] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 371670834ns | -86748062.2ns (-18.2%) | [-240077518, -9327559]ns | [341725475, 473630030] | YES | 0.0085 | 0.0074 | 0 |
| index_warm_open | 375306587ns | -128387747.0ns (-27.0%) | [-292482516, -76029988]ns | [335475380, 416169604] | YES | 0.0013 | 0.0010 | 0 |
| index_warm_rollover | 373975151ns | -112824600.1ns (-23.7%) | [-321914964, -13054420]ns | [347706988, 411573572] | YES | 0.0085 | 0.0074 | 0 |
| ref_check | 3038893923ns | +2387925291.3ns (+501.3%) | [+2081809026, +3140922771]ns | [2836208394, 3112437748] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 443278352ns | no significant difference | [-240679200, +54374627]ns | [423589671, 543598513] | no | 0.3233 | 0.3018 | 0 |
| registry_index_warm | 379319627ns | -123766915.4ns (-26.0%) | [-293111153, -24427642]ns | [324516187, 422081145] | YES | 0.0013 | 0.0010 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_warm_churned | index_warm_open | index_warm_rollover | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 434550366ns | -66.2% | -94.2% | -99.9% | -76.3% | -69.6% | -99.1% | -88.2% | +60.7% | -98.5% | -21.4% | -22.8% | -20.0% | +616.2% | +25.1% | -2.9% |
| 1 | 2 | 690677690ns | -79.7% | -97.2% | -100.0% | -86.3% | -87.8% | -99.1% | -92.8% | -27.5% | -99.1% | -31.4% | -39.7% | -40.4% | +317.3% | -35.8% | -46.1% |
| 1 | 3 | 422454862ns | -67.9% | -96.6% | -99.9% | -77.3% | -81.7% | -98.6% | -89.8% | +15.4% | -98.3% | -13.7% | -17.6% | -11.5% | +571.4% | +0.3% | -23.2% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.004 | ok |
| cold_part_close | -0.001 | ok |
| cold_part_config | -0.404 | moderate- |
| cold_part_gather | -0.233 | moderate- |
| cold_part_parse | -0.101 | ok |
| cold_part_read | -0.141 | ok |
| cold_part_view | -0.060 | ok |
| index_cold | -0.137 | ok |
| index_open | -0.288 | moderate- |
| index_warm_churned | -0.649 | HIGH- (thermal bounce) |
| index_warm_open | -0.653 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.555 | HIGH- (thermal bounce) |
| ref_check | -0.087 | ok |
| ref_index_warm | -0.087 | ok |
| registry_check | -0.666 | HIGH- (thermal bounce) |
| registry_index_warm | -0.000 | ok |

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
- **index_warm_rollover**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 1/3, lost 2/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 327824242.5ns | 154367812.3ns | 212.4% | HIGH |
| cold_part_close | 259001327.6ns | 19062579.5ns | 1358.7% | HIGH |
| cold_part_config | 1460067.8ns | 352986.9ns | 413.6% | HIGH |
| cold_part_gather | 160480904.0ns | 103577856.3ns | 154.9% | HIGH |
| cold_part_parse | 31360411.5ns | 101490591.0ns | 30.9% | HIGH |
| cold_part_read | 557937.0ns | 4955622.9ns | 11.3% | HIGH |
| cold_part_view | 289839435.3ns | 49976243.2ns | 580.0% | HIGH |
| index_cold | 475617900.4ns | 637032379.3ns | 74.7% | HIGH |
| index_open | 831241811.4ns | 6768660.5ns | 12280.7% | HIGH |
| index_warm_churned | 5330153940.2ns | 449127034.9ns | 1186.8% | HIGH |
| index_warm_open | 431372407.4ns | 377500442.8ns | 114.3% | HIGH |
| index_warm_rollover | 561087777.2ns | 436092465.1ns | 128.7% | HIGH |
| ref_check | 1648.3ns | 3264875081.5ns | 0.0% |  |
| ref_index_warm | 508575226.9ns | 470162488.4ns | 108.2% | HIGH |
| registry_check | 2084.2ns | 628629278.1ns | 0.0% |  |
| registry_index_warm | 523340287.1ns | 427127165.3ns | 122.5% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 125998230.4-215660350.7 ns)
  125998230.4 |####################
  130481336.4 |########################################
  134964442.4 |########################################
  139447548.4 |########################################
  143930654.5 |########################################
  148413760.5 |
  152896866.5 |
  157379972.5 |
  161863078.5 |
  166346184.5 |
  170829290.6 |####################
  175312396.6 |
  179795502.6 |####################
  184278608.6 |
  188761714.6 |
  193244820.6 |
  197727926.6 |
  202211032.7 |
  206694138.7 |
  211177244.7 |
  (2 below, 2 above range)

cold_part_close (n=15, range 12850523.9-26023959.8 ns)
  12850523.9 |##########################
  13509195.7 |
  14167867.5 |#############
  14826539.3 |
  15485211.1 |
  16143882.9 |
  16802554.7 |##########################
  17461226.5 |
  18119898.3 |########################################
  18778570.1 |
  19437241.9 |#############
  20095913.6 |
  20754585.4 |#############
  21413257.2 |
  22071929.0 |
  22730600.8 |
  23389272.6 |
  24047944.4 |
  24706616.2 |##########################
  25365288.0 |#############
  (1 below, 1 above range)

cold_part_config (n=15, range 293691.0-426213.1 ns)
  293691.0 |##########################
  300317.1 |#############
  306943.2 |
  313569.3 |#############
  320195.4 |
  326821.5 |
  333447.6 |
  340073.7 |#############
  346699.8 |#############
  353325.9 |########################################
  359952.1 |#############
  366578.2 |
  373204.3 |
  379830.4 |#############
  386456.5 |
  393082.6 |
  399708.7 |
  406334.8 |
  412960.9 |
  419587.0 |##########################
  (1 below, 1 above range)

cold_part_gather (n=15, range 93935062.2-130183311.0 ns)
  93935062.2 |########################################
  95747474.7 |##############################
  97559887.1 |
  99372299.5 |
  101184712.0 |####################
  102997124.4 |####################
  104809536.9 |
  106621949.3 |
  108434361.7 |
  110246774.2 |
  112059186.6 |
  113871599.0 |
  115684011.5 |
  117496423.9 |
  119308836.3 |
  121121248.8 |
  122933661.2 |
  124746073.7 |
  126558486.1 |
  128370898.5 |
  (2 below, 2 above range)

cold_part_parse (n=15, range 76951970.5-137902935.5 ns)
  76951970.5 |########################################
  79999518.8 |
  83047067.0 |########
  86094615.3 |
  89142163.5 |
  92189711.8 |
  95237260.0 |
  98284808.3 |
  101332356.5 |
  104379904.8 |
  107427453.0 |########
  110475001.3 |
  113522549.5 |########
  116570097.8 |
  119617646.0 |
  122665194.3 |########
  125712742.5 |########
  128760290.8 |
  131807839.0 |################
  134855387.3 |
  (2 below, 1 above range)

cold_part_read (n=15, range 3054655.4-7199199.9 ns)
  3054655.4 |########################################
  3261882.7 |#############
  3469109.9 |
  3676337.1 |##########################
  3883564.3 |
  4090791.5 |
  4298018.8 |
  4505246.0 |#############
  4712473.2 |
  4919700.4 |
  5126927.7 |
  5334154.9 |
  5541382.1 |
  5748609.3 |
  5955836.6 |########################################
  6163063.8 |
  6370291.0 |
  6577518.2 |#############
  6784745.5 |#############
  6991972.7 |#############
  (1 below, 1 above range)

cold_part_view (n=15, range 41022241.3-60189016.8 ns)
  41022241.3 |####################
  41980580.0 |
  42938918.8 |####################
  43897257.6 |
  44855596.4 |
  45813935.2 |####################
  46772273.9 |########################################
  47730612.7 |####################
  48688951.5 |########################################
  49647290.3 |
  50605629.0 |####################
  51563967.8 |
  52522306.6 |####################
  53480645.4 |
  54438984.2 |####################
  55397322.9 |####################
  56355661.7 |
  57314000.5 |
  58272339.3 |
  59230678.1 |
  (1 below, 2 above range)

index_cold (n=15, range 444202644.6-1046393177.5 ns)
  444202644.6 |
  474312171.2 |########################################
  504421697.9 |########
  534531224.5 |
  564640751.2 |
  594750277.8 |########
  624859804.4 |########
  654969331.1 |########
  685078857.7 |################
  715188384.4 |
  745297911.0 |
  775407437.7 |
  805516964.3 |
  835626491.0 |
  865736017.6 |
  895845544.3 |
  925955070.9 |
  956064597.6 |
  986174124.2 |
  1016283650.9 |
  (2 below, 2 above range)

index_open (n=15, range 5999527.2-8050814.9 ns)
  5999527.2 |##########################
  6102091.6 |#############
  6204656.0 |#############
  6307220.4 |
  6409784.8 |########################################
  6512349.1 |#############
  6614913.5 |
  6717477.9 |#############
  6820042.3 |
  6922606.7 |
  7025171.1 |#############
  7127735.4 |
  7230299.8 |#############
  7332864.2 |
  7435428.6 |
  7537993.0 |
  7640557.3 |
  7743121.7 |#############
  7845686.1 |
  7948250.5 |#############
  (1 below, 1 above range)

index_warm_churned (n=15, range 328924671.2-777261712.3 ns)
  328924671.2 |########################################
  351341523.3 |##############################
  373758375.3 |####################
  396175227.4 |##########
  418592079.4 |
  441008931.5 |
  463425783.5 |##########
  485842635.6 |##########
  508259487.6 |
  530676339.7 |
  553093191.8 |
  575510043.8 |
  597926895.9 |
  620343747.9 |
  642760600.0 |
  665177452.0 |##########
  687594304.1 |
  710011156.1 |
  732428008.2 |
  754844860.2 |
  (1 below, 1 above range)

index_warm_open (n=15, range 319002575.3-440176152.6 ns)
  319002575.3 |
  325061254.2 |####################
  331119933.0 |####################
  337178611.9 |####################
  343237290.8 |####################
  349295969.6 |
  355354648.5 |####################
  361413327.3 |
  367472006.2 |
  373530685.1 |####################
  379589363.9 |
  385648042.8 |
  391706721.7 |
  397765400.5 |########################################
  403824079.4 |####################
  409882758.2 |
  415941437.1 |####################
  422000116.0 |
  428058794.8 |########################################
  434117473.7 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 322970565.7-728647376.5 ns)
  322970565.7 |########################################
  343254406.3 |########################################
  363538246.8 |##########################
  383822087.4 |#############
  404105927.9 |#############
  424389768.4 |#############
  444673609.0 |
  464957449.5 |
  485241290.1 |
  505525130.6 |
  525808971.1 |
  546092811.7 |
  566376652.2 |##########################
  586660492.8 |
  606944333.3 |
  627228173.8 |
  647512014.4 |
  667795854.9 |
  688079695.5 |
  708363536.0 |
  (1 below, 1 above range)

ref_check (n=15, range 2747966831.7-4240310454.7 ns)
  2747966831.7 |########################################
  2822584012.8 |########################################
  2897201194.0 |
  2971818375.1 |#############
  3046435556.3 |##########################
  3121052737.4 |
  3195669918.6 |
  3270287099.7 |
  3344904280.9 |
  3419521462.0 |
  3494138643.2 |#############
  3568755824.3 |
  3643373005.5 |
  3717990186.6 |
  3792607367.8 |#############
  3867224548.9 |#############
  3941841730.1 |
  4016458911.2 |
  4091076092.4 |
  4165693273.5 |#############
  (1 below, 1 above range)

ref_index_warm (n=15, range 391030258.1-594128857.0 ns)
  391030258.1 |
  401185188.0 |####################
  411340118.0 |
  421495047.9 |########################################
  431649977.9 |########################################
  441804907.8 |########################################
  451959837.8 |####################
  462114767.7 |
  472269697.6 |
  482424627.6 |####################
  492579557.5 |
  502734487.5 |
  512889417.4 |
  523044347.4 |
  533199277.3 |####################
  543354207.2 |####################
  553509137.2 |
  563664067.1 |
  573818997.1 |
  583973927.0 |####################
  (2 below, 1 above range)

registry_check (n=15, range 385020262.0-1123703354.7 ns)
  385020262.0 |########################################
  421954416.6 |########################################
  458888571.3 |#############
  495822725.9 |
  532756880.5 |
  569691035.2 |
  606625189.8 |
  643559344.4 |#############
  680493499.1 |########################################
  717427653.7 |#############
  754361808.3 |
  791295963.0 |
  828230117.6 |
  865164272.2 |
  902098426.9 |
  939032581.5 |
  975966736.1 |
  1012900890.8 |
  1049835045.4 |
  1086769200.0 |
  (1 below, 2 above range)

registry_index_warm (n=15, range 322201648.8-666731795.3 ns)
  322201648.8 |##########
  339428156.1 |##########
  356654663.4 |####################
  373881170.7 |########################################
  391107678.1 |##########
  408334185.4 |##########
  425560692.7 |##########
  442787200.1 |
  460013707.4 |
  477240214.7 |
  494466722.0 |
  511693229.4 |
  528919736.7 |
  546146244.0 |
  563372751.3 |
  580599258.7 |
  597825766.0 |
  615052273.3 |
  632278780.6 |##########
  649505288.0 |
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: CV=22.3% (high variance, measurements may be unstable)
- **cold_part_check**: bridge=222.4% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=24.7% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1291.5% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=317.9% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=156.9% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=25.3% (high variance, measurements may be unstable)
- **cold_part_parse**: bridge=33.0% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=33.7% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=11.3% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=584.4% of algo (FFI overhead may distort results)
- **index_cold**: CV=38.8% (high variance, measurements may be unstable)
- **index_cold**: bridge=85.9% of algo (FFI overhead may distort results)
- **index_open**: bridge=11975.8% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=46.8% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1351.5% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=112.3% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=41.2% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=133.9% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=99.6% of algo (FFI overhead may distort results)
- **registry_check**: CV=48.0% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=35.2% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=100.6% of algo (FFI overhead may distort results)
