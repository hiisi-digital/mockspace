# registry-cold: the registry check from nothing and through a warm index

14 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 267% faster than the next best (cold_part_config)

lint_open_bare (84.35 us) leads cold_part_config (309.73 us) by 267%, a clear separation rather than a photo finish. CV 29.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -130.23 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### index_cold is an outlier: 3833.1x slower than the field

index_cold (323.33 ms) is 3833.1x the fastest (84.35 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_index shows alternating (throttle bounce) (autocorr -0.67)

lint_open_index's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 3833.1x the fastest

Fastest lint_open_bare (84.35 us) to slowest index_cold (323.33 ms): 3833.1x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_part_sources is inconsistent: worst-20% is 7.2x its best-20%

index_part_sources's best 20% of batches run at 11.59 ms but its worst 20% at 83.69 ms (7.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 84352.0 ns median (-99.9% vs baseline)
- 10 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 3833.12x (fastest 84352.0 ns, slowest 323331233.7 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ef6fbc09f2502f |
| Counter frequency | 2100433268 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 45947731ns | 43518119ns | 39313435ns | 43938121ns | 58610856ns | -63.98% |
| cold_part_close | 5383553ns | 5367937ns | 3730087ns | 5254035ns | 7425572ns | -95.78% |
| cold_part_config | 328233ns | 310101ns | 257988ns | 320980ns | 420240ns | -99.74% |
| cold_part_gather | 38901584ns | 37932895ns | 35803436ns | 38631089ns | 42811218ns | -69.50% |
| cold_part_parse | 27352335ns | 28736279ns | 22917760ns | 27717546ns | 30691280ns | -78.56% |
| cold_part_read | 1098103ns | 1030093ns | 877173ns | 1039978ns | 1493409ns | -99.14% |
| cold_part_view | 11438185ns | 11414077ns | 10344590ns | 11487664ns | 12383341ns | -91.03% |
| index_cold | 372631567ns | 323334840ns | 303369131ns | 323042017ns | 590662655ns | +192.13% |
| index_part_sources | 30102184ns | 13735330ns | 11594710ns | 18406109ns | 83697884ns | -76.40% |
| index_warm_open | 292229905ns | 284141619ns | 270507526ns | 289024779ns | 323567663ns | +129.10% |
| lint_open_bare | 94336ns | 88770ns | 67364ns | 90428ns | 133034ns | -99.93% |
| lint_open_index | 5414428ns | 5271846ns | 4864650ns | 5258293ns | 6432610ns | -95.76% |
| registry_check | 127556824ns | 130313740ns | 102231066ns | 128472401ns | 150135853ns | base |
| registry_index_warm | 292712387ns | 296556031ns | 263774195ns | 293726181ns | 318609199ns | +129.48% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 45941506ns | 39305717ns | 58603659ns | -63.98% | 0.000 |
| cold_part_close | 5376688ns | 3718678ns | 7417952ns | -95.78% | 0.002 |
| cold_part_config | 326103ns | 256799ns | 418688ns | -99.74% | 0.031 |
| cold_part_gather | 38893085ns | 35799765ns | 42792245ns | -69.51% | 0.000 |
| cold_part_parse | 27347520ns | 22914447ns | 30687668ns | -78.56% | 0.000 |
| cold_part_read | 1092676ns | 875497ns | 1485746ns | -99.14% | 0.009 |
| cold_part_view | 11432552ns | 10340893ns | 12376807ns | -91.04% | 0.001 |
| index_cold | 372625613ns | 303365467ns | 590659040ns | +192.14% | 0.000 |
| index_part_sources | 30098159ns | 11592123ns | 83692659ns | -76.40% | 0.000 |
| index_warm_open | 292226156ns | 270504340ns | 323563251ns | +129.10% | 0.000 |
| lint_open_bare | 90130ns | 63577ns | 128546ns | -99.93% | 0.111 |
| lint_open_index | 5410382ns | 4860575ns | 6428459ns | -95.76% | 0.002 |
| registry_check | 127551366ns | 102227479ns | 150125922ns | base | 0.000 |
| registry_index_warm | 292708256ns | 263769785ns | 318604993ns | +129.48% | 0.000 |

## Performance model

- Peak throughput: **0.157 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.1% |
| cold_part_close | 0.002 | 1.2% |
| cold_part_config | 0.032 | 20.5% |
| cold_part_gather | 0.000 | 0.2% |
| cold_part_parse | 0.000 | 0.2% |
| cold_part_read | 0.010 | 6.2% |
| cold_part_view | 0.001 | 0.6% |
| index_cold | 0.000 | 0.0% |
| index_part_sources | 0.001 | 0.5% |
| index_warm_open | 0.000 | 0.0% |
| lint_open_bare | 0.119 | 75.4% |
| lint_open_index | 0.002 | 1.2% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 45947731ns | 45947731ns | -63.98% |
| cold_part_close | 5383553ns | 5383553ns | -95.78% |
| cold_part_config | 328233ns | 328233ns | -99.74% |
| cold_part_gather | 38901584ns | 38901584ns | -69.50% |
| cold_part_parse | 27352335ns | 27352335ns | -78.56% |
| cold_part_read | 1098103ns | 1098103ns | -99.14% |
| cold_part_view | 11438185ns | 11438185ns | -91.03% |
| index_cold | 372631567ns | 372631567ns | +192.13% |
| index_part_sources | 30102184ns | 30102184ns | -76.40% |
| index_warm_open | 292229905ns | 292229905ns | +129.10% |
| lint_open_bare | 94336ns | 94336ns | -99.93% |
| lint_open_index | 5414428ns | 5414428ns | -95.76% |
| registry_check | 127556824ns | 127556824ns | base |
| registry_index_warm | 292712387ns | 292712387ns | +129.48% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 130310043ns | base | --- | [109505627, 142406282] | --- | --- | --- | --- |
| cold_part_check | 43514164ns | -84341168.8ns (-64.7%) | [-95991749, -66389815]ns | [42125563, 45752233] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 5363477ns | -126160507.4ns (-96.8%) | [-136532873, -102353789]ns | [4328589, 5974254] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 309726ns | -130004295.8ns (-99.8%) | [-142060956, -107564424]ns | [303093, 352494] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 37929025ns | -91154509.3ns (-70.0%) | [-103021365, -71446532]ns | [36453157, 42128793] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 28725377ns | -106812598.3ns (-82.0%) | [-118398969, -78609432]ns | [23632561, 29483136] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 1028828ns | -129451215.5ns (-99.3%) | [-142518773, -108476798]ns | [965805, 1054262] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 11409783ns | -118900259.9ns (-91.2%) | [-132289137, -95425492]ns | [10906404, 11988657] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 323331234ns | +195566712.6ns (+150.1%) | [+175356529, +227241049]ns | [311456067, 329085106] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 13732658ns | -115697514.5ns (-88.8%) | [-130711540, -73977048]ns | [11751174, 37967765] | YES | 0.0010 | 0.0010 | 0 |
| index_warm_open | 284138118ns | +165097466.7ns (+126.7%) | [+138970951, +182294062]ns | [282059980, 297562100] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 84352ns | -130234957.3ns (-99.9%) | [-143332187, -107789850]ns | [71026, 107168] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_index | 5267376ns | -124806341.3ns (-95.8%) | [-138558880, -102836240]ns | [5056200, 5503702] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 296552033ns | +162262160.4ns (+124.5%) | [+147816010, +184290518]ns | [281050615, 303112734] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_part_sources | index_warm_open | lint_open_bare | lint_open_index | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 143484578ns | -63.2% | -96.6% | -99.8% | -70.3% | -80.0% | -99.3% | -92.7% | +120.6% | -91.8% | +96.8% | -99.9% | -96.5% | +98.6% |
| 1 | 2 | 130310043ns | -67.6% | -96.8% | -99.7% | -70.0% | -82.2% | -99.3% | -90.9% | +148.3% | -90.2% | +132.0% | -99.9% | -95.8% | +128.9% |
| 1 | 3 | 102809703ns | -59.0% | -94.3% | -99.7% | -64.5% | -71.2% | -99.0% | -88.3% | +220.1% | -39.4% | +176.4% | -99.9% | -95.1% | +190.7% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.165 | ok |
| cold_part_close | -0.473 | moderate- |
| cold_part_config | -0.133 | ok |
| cold_part_gather | -0.003 | ok |
| cold_part_parse | -0.655 | HIGH- (thermal bounce) |
| cold_part_read | -0.664 | HIGH- (thermal bounce) |
| cold_part_view | -0.133 | ok |
| index_cold | -0.003 | ok |
| index_part_sources | -0.156 | ok |
| index_warm_open | -0.662 | HIGH- (thermal bounce) |
| lint_open_bare | -0.205 | moderate- |
| lint_open_index | -0.667 | HIGH- (thermal bounce) |
| registry_check | -0.026 | ok |
| registry_index_warm | -0.142 | ok |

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
| cold_part_check | 114029384.5ns | 45941505.8ns | 248.2% | HIGH |
| cold_part_close | 85470787.8ns | 5376687.7ns | 1589.7% | HIGH |
| cold_part_config | 4360049.2ns | 326103.2ns | 1337.0% | HIGH |
| cold_part_gather | 51667096.8ns | 38893084.9ns | 132.8% | HIGH |
| cold_part_parse | 6449757.9ns | 27347519.7ns | 23.6% | HIGH |
| cold_part_read | 388765.4ns | 1092675.6ns | 35.6% | HIGH |
| cold_part_view | 89227036.7ns | 11432551.9ns | 780.5% | HIGH |
| index_cold | 314632737.6ns | 372625612.8ns | 84.4% | HIGH |
| index_part_sources | 456495.3ns | 30098159.0ns | 1.5% |  |
| index_warm_open | 324265407.5ns | 292226155.8ns | 111.0% | HIGH |
| lint_open_bare | 358629763.8ns | 90129.8ns | 397903.6% | HIGH |
| lint_open_index | 599804157.8ns | 5410382.0ns | 11086.2% | HIGH |
| registry_check | 1628.3ns | 127551366.5ns | 0.0% |  |
| registry_index_warm | 287402471.8ns | 292708255.7ns | 98.2% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 39305717.0-58603659.0 ns)
  39305717.0 |
  40270614.1 |
  41235511.2 |########################################
  42200408.3 |##########
  43165305.4 |####################
  44130202.5 |
  45095099.6 |####################
  46059996.7 |
  47024893.8 |##########
  47989790.9 |
  48954688.0 |
  49919585.1 |
  50884482.2 |
  51849379.3 |
  52814276.4 |####################
  53779173.5 |
  54744070.6 |
  55708967.7 |
  56673864.8 |
  57638761.9 |
  (2 below, 1 above range)

cold_part_close (n=15, range 3718678.1-7417951.5 ns)
  3718678.1 |
  3903641.8 |####################
  4088605.4 |####################
  4273569.1 |####################
  4458532.8 |####################
  4643496.5 |
  4828460.1 |####################
  5013423.8 |
  5198387.5 |####################
  5383351.1 |####################
  5568314.8 |
  5753278.5 |####################
  5938242.2 |####################
  6123205.8 |
  6308169.5 |
  6493133.2 |########################################
  6678096.8 |
  6863060.5 |####################
  7048024.2 |
  7232987.9 |
  (2 below, 1 above range)

cold_part_config (n=15, range 256799.1-418688.0 ns)
  256799.1 |
  264893.6 |#############
  272988.0 |#############
  281082.5 |
  289176.9 |
  297271.3 |#############
  305365.8 |########################################
  313460.2 |
  321554.7 |
  329649.1 |##########################
  337743.5 |#############
  345838.0 |#############
  353932.4 |
  362026.9 |
  370121.3 |
  378215.8 |
  386310.2 |#############
  394404.6 |
  402499.1 |
  410593.5 |
  (2 below, 2 above range)

cold_part_gather (n=15, range 35799765.4-42792245.3 ns)
  35799765.4 |
  36149389.4 |########################################
  36499013.4 |########################################
  36848637.4 |
  37198261.4 |
  37547885.4 |####################
  37897509.3 |####################
  38247133.3 |
  38596757.3 |
  38946381.3 |####################
  39296005.3 |
  39645629.3 |####################
  39995253.3 |
  40344877.3 |
  40694501.3 |####################
  41044125.3 |
  41393749.3 |
  41743373.3 |
  42092997.3 |####################
  42442621.3 |########################################
  (2 below, 1 above range)

cold_part_parse (n=15, range 22914447.1-30687667.9 ns)
  22914447.1 |####################
  23303108.1 |####################
  23691769.2 |
  24080430.2 |
  24469091.3 |
  24857752.3 |
  25246413.3 |
  25635074.4 |
  26023735.4 |
  26412396.5 |
  26801057.5 |
  27189718.5 |
  27578379.6 |
  27967040.6 |####################
  28355701.7 |##########
  28744362.7 |
  29133023.7 |########################################
  29521684.8 |##########
  29910345.8 |
  30299006.9 |
  (1 below, 2 above range)

cold_part_read (n=15, range 875497.0-1485745.5 ns)
  875497.0 |####################
  906009.4 |
  936521.8 |##########
  967034.3 |####################
  997546.7 |##########
  1028059.1 |########################################
  1058571.6 |
  1089084.0 |
  1119596.4 |
  1150108.8 |
  1180621.2 |####################
  1211133.7 |
  1241646.1 |##########
  1272158.5 |
  1302670.9 |
  1333183.4 |
  1363695.8 |
  1394208.2 |
  1424720.6 |
  1455233.1 |
  (1 below, 1 above range)

cold_part_view (n=15, range 10340892.5-12376807.0 ns)
  10340892.5 |####################
  10442688.3 |####################
  10544484.0 |
  10646279.7 |
  10748075.4 |
  10849871.1 |####################
  10951666.9 |####################
  11053462.6 |
  11155258.3 |########################################
  11257054.0 |
  11358849.8 |####################
  11460645.5 |
  11562441.2 |
  11664236.9 |
  11766032.6 |####################
  11867828.4 |########################################
  11969624.1 |####################
  12071419.8 |
  12173215.5 |
  12275011.2 |########################################
  (1 below, 1 above range)

index_cold (n=15, range 303365467.4-590659040.3 ns)
  303365467.4 |################################
  317730146.1 |########################################
  332094824.7 |########
  346459503.4 |########
  360824182.0 |########
  375188860.7 |
  389553539.3 |
  403918217.9 |
  418282896.6 |
  432647575.2 |
  447012253.9 |
  461376932.5 |
  475741611.2 |
  490106289.8 |
  504470968.4 |
  518835647.1 |
  533200325.7 |
  547565004.4 |
  561929683.0 |
  576294361.7 |
  (2 below, 1 above range)

index_part_sources (n=15, range 11592123.3-83692658.8 ns)
  11592123.3 |########################################
  15197150.1 |
  18802176.9 |
  22407203.6 |
  26012230.4 |
  29617257.2 |
  33222284.0 |####
  36827310.7 |####
  40432337.5 |
  44037364.3 |
  47642391.1 |
  51247417.8 |
  54852444.6 |
  58457471.4 |
  62062498.2 |####
  65667524.9 |
  69272551.7 |
  72877578.5 |
  76482605.3 |
  80087632.1 |####
  (1 below, 1 above range)

index_warm_open (n=15, range 270504339.6-323563250.8 ns)
  270504339.6 |
  273157285.1 |##########
  275810230.7 |
  278463176.3 |##########
  281116121.8 |########################################
  283769067.4 |##########
  286422012.9 |
  289074958.5 |
  291727904.1 |##########
  294380849.6 |##########
  297033795.2 |##########
  299686740.7 |##########
  302339686.3 |
  304992631.9 |##########
  307645577.4 |
  310298523.0 |##########
  312951468.6 |
  315604414.1 |
  318257359.7 |
  320910305.2 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 63577.3-128546.2 ns)
  63577.3 |########################################
  66825.8 |
  70074.2 |####################
  73322.7 |####################
  76571.1 |####################
  79819.6 |
  83068.0 |####################
  86316.4 |
  89564.9 |####################
  92813.3 |####################
  96061.8 |
  99310.2 |
  102558.7 |
  105807.1 |####################
  109055.6 |####################
  112304.0 |
  115552.5 |########################################
  118800.9 |
  122049.3 |
  125297.8 |
  (2 below, 1 above range)

lint_open_index (n=15, range 4860575.3-6428459.0 ns)
  4860575.3 |##########################
  4938969.5 |#############
  5017363.7 |##########################
  5095757.9 |
  5174152.0 |#############
  5252546.2 |#############
  5330940.4 |##########################
  5409334.6 |
  5487728.8 |########################################
  5566123.0 |
  5644517.2 |#############
  5722911.4 |
  5801305.5 |
  5879699.7 |
  5958093.9 |
  6036488.1 |
  6114882.3 |
  6193276.5 |
  6271670.7 |
  6350064.8 |
  (1 below, 1 above range)

registry_check (n=15, range 102227478.6-150125922.2 ns)
  102227478.6 |#############
  104622400.8 |
  107017323.0 |#############
  109412245.1 |#############
  111807167.3 |#############
  114202089.5 |
  116597011.7 |
  118991933.9 |
  121386856.1 |
  123781778.2 |
  126176700.4 |#############
  128571622.6 |#############
  130966544.8 |
  133361467.0 |
  135756389.1 |
  138151311.3 |
  140546233.5 |########################################
  142941155.7 |##########################
  145336077.9 |#############
  147731000.1 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 263769784.7-318604992.9 ns)
  263769784.7 |
  266511545.1 |
  269253305.5 |
  271995065.9 |
  274736826.3 |####################
  277478586.7 |
  280220347.1 |####################
  282962107.6 |####################
  285703868.0 |####################
  288445628.4 |
  291187388.8 |####################
  293929149.2 |####################
  296670909.6 |########################################
  299412670.0 |####################
  302154430.4 |####################
  304896190.8 |
  307637951.2 |
  310379711.6 |####################
  313121472.0 |
  315863232.5 |
  (2 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=242.5% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=26.0% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1559.4% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=142.9% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=138.0% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=19.9% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=24.2% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=35.7% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=767.6% of algo (FFI overhead may distort results)
- **index_cold**: CV=49.6% (high variance, measurements may be unstable)
- **index_cold**: bridge=95.2% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=96.6% (high variance, measurements may be unstable)
- **index_part_sources**: worst_20/best_20 = 7.2x (possible bimodal distribution)
- **index_warm_open**: bridge=113.3% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=27.8% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=364556.0% of algo (FFI overhead may distort results)
- **lint_open_index**: bridge=11263.0% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=97.8% of algo (FFI overhead may distort results)
