# registry-cold: the registry check from nothing and through a warm index

14 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 192% faster than the next best (cold_part_config)

lint_open_bare (129.79 us) leads cold_part_config (378.41 us) by 192%, a clear separation rather than a photo finish. CV 24.9%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -501.63 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### registry_index_warm is an outlier: 9939.7x slower than the field

registry_index_warm (1290.07 ms) is 9939.7x the fastest (129.79 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_view shows alternating (throttle bounce) (autocorr -0.65)

cold_part_view's per-pass series has lag-1 autocorrelation -0.65, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {lint_open_bare, cold_part_config} vs {cold_part_read, cold_part_close, lint_open_index, index_part_sources, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_check, index_warm_open, index_cold, registry_index_warm} (975% apart)

The field splits into a fast tier {lint_open_bare, cold_part_config} and a slow tier {cold_part_read, cold_part_close, lint_open_index, index_part_sources, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_check, index_warm_open, index_cold, registry_index_warm} with a 975% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 9939.7x the fastest

Fastest lint_open_bare (129.79 us) to slowest registry_index_warm (1290.07 ms): 9939.7x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_view is inconsistent: worst-20% is 6.4x its best-20%

cold_part_view's best 20% of batches run at 39.89 ms but its worst 20% at 254.16 ms (6.4x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 129790.3 ns median (-100.0% vs baseline)
- 10 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 9939.66x (fastest 129790.3 ns, slowest 1290072054.2 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ef70210fde0179 |
| Counter frequency | 2100433268 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 166386848ns | 154269370ns | 140616012ns | 156841350ns | 220794178ns | -66.04% |
| cold_part_close | 16794123ns | 15223689ns | 13439631ns | 15671648ns | 23516038ns | -96.57% |
| cold_part_config | 393932ns | 379864ns | 328087ns | 388547ns | 475931ns | -99.92% |
| cold_part_gather | 136389645ns | 128810897ns | 111348310ns | 133659763ns | 169620626ns | -72.17% |
| cold_part_parse | 137885745ns | 99092511ns | 78765929ns | 102346708ns | 303622668ns | -71.86% |
| cold_part_read | 4696064ns | 4078405ns | 3000009ns | 4185281ns | 7924466ns | -99.04% |
| cold_part_view | 103482560ns | 58758431ns | 39896203ns | 74449906ns | 254166878ns | -78.88% |
| index_cold | 1294854188ns | 1197111538ns | 926814028ns | 1161906428ns | 2061737629ns | +164.25% |
| index_part_sources | 55849627ns | 41541805ns | 27009330ns | 42099065ns | 125941608ns | -88.60% |
| index_warm_open | 1132351482ns | 983382122ns | 814364030ns | 1015847751ns | 1799850125ns | +131.09% |
| lint_open_bare | 137621ns | 133444ns | 91910ns | 137132ns | 184800ns | -99.97% |
| lint_open_index | 21841566ns | 17956790ns | 16749822ns | 18613710ns | 36616880ns | -95.54% |
| registry_check | 490009975ns | 501724375ns | 388055567ns | 494735179ns | 577788770ns | base |
| registry_index_warm | 1509886072ns | 1290076058ns | 886803338ns | 1355108976ns | 2597300092ns | +208.13% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 166380643ns | 140611120ns | 220788060ns | -66.05% | 0.000 |
| cold_part_close | 16788077ns | 13434926ns | 23508936ns | -96.57% | 0.002 |
| cold_part_config | 390981ns | 326883ns | 470974ns | -99.92% | 0.077 |
| cold_part_gather | 136383323ns | 111344358ns | 169616305ns | -72.17% | 0.000 |
| cold_part_parse | 137879922ns | 78754668ns | 303619459ns | -71.86% | 0.000 |
| cold_part_read | 4691748ns | 2997989ns | 7921605ns | -99.04% | 0.006 |
| cold_part_view | 103474866ns | 39891752ns | 254159752ns | -78.88% | 0.000 |
| index_cold | 1294850450ns | 926809788ns | 2061733694ns | +164.25% | 0.000 |
| index_part_sources | 55844994ns | 27005779ns | 125938207ns | -88.60% | 0.001 |
| index_warm_open | 1132347481ns | 814360258ns | 1799845753ns | +131.09% | 0.000 |
| lint_open_bare | 133313ns | 88137ns | 180144ns | -99.97% | 0.225 |
| lint_open_index | 21837413ns | 16745946ns | 36612260ns | -95.54% | 0.001 |
| registry_check | 490004039ns | 388048691ns | 577781394ns | base | 0.000 |
| registry_index_warm | 1509881012ns | 886798932ns | 2597291470ns | +208.14% | 0.000 |

## Performance model

- Peak throughput: **0.340 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.1% |
| cold_part_close | 0.002 | 0.6% |
| cold_part_config | 0.079 | 23.3% |
| cold_part_gather | 0.000 | 0.1% |
| cold_part_parse | 0.000 | 0.1% |
| cold_part_read | 0.007 | 2.2% |
| cold_part_view | 0.001 | 0.2% |
| index_cold | 0.000 | 0.0% |
| index_part_sources | 0.001 | 0.2% |
| index_warm_open | 0.000 | 0.0% |
| lint_open_bare | 0.231 | 67.9% |
| lint_open_index | 0.002 | 0.5% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 166386848ns | 166386848ns | -66.04% |
| cold_part_close | 16794123ns | 16794123ns | -96.57% |
| cold_part_config | 393932ns | 393932ns | -99.92% |
| cold_part_gather | 136389645ns | 136389645ns | -72.17% |
| cold_part_parse | 137885745ns | 137885745ns | -71.86% |
| cold_part_read | 4696064ns | 4696064ns | -99.04% |
| cold_part_view | 103482560ns | 103482560ns | -78.88% |
| index_cold | 1294854188ns | 1294854188ns | +164.25% |
| index_part_sources | 55849627ns | 55849627ns | -88.60% |
| index_warm_open | 1132351482ns | 1132351482ns | +131.09% |
| lint_open_bare | 137621ns | 137621ns | -99.97% |
| lint_open_index | 21841566ns | 21841566ns | -95.54% |
| registry_check | 490009975ns | 490009975ns | base |
| registry_index_warm | 1509886072ns | 1509886072ns | +208.13% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 501720023ns | base | --- | [462439855, 521839318] | --- | --- | --- | --- |
| cold_part_check | 154265142ns | -348701885.6ns (-69.5%) | [-363450695, -274471066]ns | [147312747, 168079343] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 15209114ns | -486569897.5ns (-97.0%) | [-507153302, -434230686]ns | [14272935, 18655659] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 378412ns | -501342270.6ns (-99.9%) | [-521492272, -449043203]ns | [352139, 441555] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 128806788ns | -366896115.4ns (-73.1%) | [-387062295, -321484016]ns | [123929229, 145126354] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 99088934ns | -376807612.3ns (-75.1%) | [-420188707, -356935796]ns | [94720953, 121429434] | YES | 0.0010 | 0.0010 | 0 |
| cold_part_read | 4069042ns | -497737323.1ns (-99.2%) | [-531095857, -458749656]ns | [3465295, 4693787] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 58753688ns | -402581072.9ns (-80.2%) | [-441636441, -357071500]ns | [41711359, 144976351] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 1197107563ns | +695387539.8ns (+138.6%) | [+457543394, +961300013]ns | [956167373, 1315705098] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 41539136ns | -434085157.1ns (-86.5%) | [-457837441, -414605251]ns | [33863790, 63243023] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_open | 983378186ns | +449259141.7ns (+89.5%) | [+367825216, +673498526]ns | [866607657, 1054083593] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 129790ns | -501631962.9ns (-100.0%) | [-533983215, -449310618]ns | [117980, 135829] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_index | 17953482ns | -482277366.3ns (-96.1%) | [-505671144, -432161099]ns | [17656636, 19775152] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 1290072054ns | +841415489.1ns (+167.7%) | [+535258523, +1201690649]ns | [997698378, 1812972232] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_part_sources | index_warm_open | lint_open_bare | lint_open_index | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 475984535ns | -69.1% | -96.8% | -99.9% | -73.6% | -79.9% | -99.2% | -91.3% | +100.9% | -91.3% | +73.6% | -100.0% | -96.4% | +100.6% |
| 1 | 2 | 534119044ns | -70.3% | -97.1% | -99.9% | -72.0% | -81.4% | -99.3% | -70.2% | +81.8% | -88.2% | +202.0% | -100.0% | -96.3% | +239.4% |
| 1 | 3 | 441106494ns | -65.0% | -95.8% | -99.9% | -67.7% | -66.1% | -98.8% | -86.7% | +196.6% | -92.3% | +133.0% | -100.0% | -95.6% | +192.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.410 | moderate- |
| cold_part_close | -0.142 | ok |
| cold_part_config | -0.216 | moderate- |
| cold_part_gather | -0.352 | moderate- |
| cold_part_parse | -0.134 | ok |
| cold_part_read | -0.232 | moderate- |
| cold_part_view | -0.654 | HIGH- (thermal bounce) |
| index_cold | -0.146 | ok |
| index_part_sources | -0.624 | HIGH- (thermal bounce) |
| index_warm_open | -0.626 | HIGH- (thermal bounce) |
| lint_open_bare | -0.042 | ok |
| lint_open_index | -0.278 | moderate- |
| registry_check | -0.575 | HIGH- (thermal bounce) |
| registry_index_warm | -0.566 | HIGH- (thermal bounce) |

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
| cold_part_check | 433927019.2ns | 166380643.0ns | 260.8% | HIGH |
| cold_part_close | 326534792.9ns | 16788077.3ns | 1945.0% | HIGH |
| cold_part_config | 2533774.4ns | 390981.2ns | 648.1% | HIGH |
| cold_part_gather | 228112945.7ns | 136383323.1ns | 167.3% | HIGH |
| cold_part_parse | 36265081.4ns | 137879922.5ns | 26.3% | HIGH |
| cold_part_read | 510119.4ns | 4691748.1ns | 10.9% | HIGH |
| cold_part_view | 571278588.5ns | 103474865.8ns | 552.1% | HIGH |
| index_cold | 1142955683.2ns | 1294850450.5ns | 88.3% | HIGH |
| index_part_sources | 482357.0ns | 55844993.9ns | 0.9% |  |
| index_warm_open | 1234485977.0ns | 1132347481.1ns | 109.0% | HIGH |
| lint_open_bare | 1381250243.6ns | 133312.7ns | 1036098.0% | HIGH |
| lint_open_index | 2200150605.1ns | 21837412.8ns | 10075.1% | HIGH |
| registry_check | 1554.5ns | 490004038.6ns | 0.0% |  |
| registry_index_warm | 1255617019.3ns | 1509881012.3ns | 83.2% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 140611120.3-220788059.9 ns)
  140611120.3 |########################################
  144619967.2 |#############
  148628814.2 |##########################
  152637661.2 |#############
  156646508.2 |#############
  160655355.2 |#############
  164664202.2 |#############
  168673049.2 |
  172681896.1 |#############
  176690743.1 |
  180699590.1 |
  184708437.1 |#############
  188717284.1 |
  192726131.1 |
  196734978.0 |
  200743825.0 |
  204752672.0 |#############
  208761519.0 |
  212770366.0 |
  216779213.0 |
  (1 below, 1 above range)

cold_part_close (n=15, range 13434925.8-23508936.0 ns)
  13434925.8 |########################################
  13938626.3 |##########################
  14442326.8 |
  14946027.3 |########################################
  15449727.8 |#############
  15953428.3 |
  16457128.8 |
  16960829.3 |
  17464529.9 |
  17968230.4 |
  18471930.9 |##########################
  18975631.4 |
  19479331.9 |
  19983032.4 |
  20486732.9 |#############
  20990433.4 |
  21494134.0 |
  21997834.5 |
  22501535.0 |#############
  23005235.5 |
  (1 below, 1 above range)

cold_part_config (n=15, range 326882.8-470974.4 ns)
  326882.8 |########################################
  334087.4 |
  341292.0 |####################
  348496.5 |####################
  355701.1 |####################
  362905.7 |
  370110.3 |
  377314.8 |########################################
  384519.4 |
  391724.0 |####################
  398928.6 |
  406133.2 |########################################
  413337.7 |
  420542.3 |
  427746.9 |
  434951.5 |####################
  442156.1 |
  449360.6 |
  456565.2 |
  463769.8 |########################################
  (1 below, 1 above range)

cold_part_gather (n=15, range 111344357.9-169616305.0 ns)
  111344357.9 |#############
  114257955.2 |
  117171552.6 |
  120085149.9 |#############
  122998747.3 |########################################
  125912344.7 |##########################
  128825942.0 |
  131739539.4 |
  134653136.7 |
  137566734.1 |
  140480331.4 |########################################
  143393928.8 |#############
  146307526.1 |
  149221123.5 |#############
  152134720.9 |
  155048318.2 |
  157961915.6 |
  160875512.9 |
  163789110.3 |
  166702707.6 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 78754667.7-303619459.2 ns)
  78754667.7 |
  89997907.3 |########################################
  101241146.9 |#############
  112484386.4 |#############
  123727626.0 |
  134970865.6 |
  146214105.2 |######
  157457344.7 |######
  168700584.3 |
  179943823.9 |
  191187063.5 |
  202430303.0 |
  213673542.6 |
  224916782.2 |
  236160021.8 |
  247403261.4 |
  258646500.9 |
  269889740.5 |
  281132980.1 |
  292376219.7 |
  (2 below, 1 above range)

cold_part_read (n=15, range 2997989.4-7921604.5 ns)
  2997989.4 |########################################
  3244170.1 |########################################
  3490350.9 |####################
  3736531.6 |
  3982712.4 |########################################
  4228893.2 |########################################
  4475073.9 |####################
  4721254.7 |
  4967435.4 |
  5213616.2 |####################
  5459797.0 |
  5705977.7 |
  5952158.5 |
  6198339.2 |
  6444520.0 |
  6690700.7 |####################
  6936881.5 |
  7183062.3 |
  7429243.0 |
  7675423.8 |
  (1 below, 2 above range)

cold_part_view (n=15, range 39891751.6-254159751.6 ns)
  39891751.6 |########################################
  50605151.6 |########################################
  61318551.6 |##########################
  72031951.6 |
  82745351.6 |
  93458751.6 |
  104172151.6 |
  114885551.6 |
  125598951.6 |
  136312351.6 |##########################
  147025751.6 |
  157739151.6 |#############
  168452551.6 |#############
  179165951.6 |
  189879351.6 |
  200592751.6 |
  211306151.6 |
  222019551.6 |
  232732951.6 |
  243446351.6 |
  (2 below, 1 above range)

index_cold (n=15, range 926809787.6-2061733694.5 ns)
  926809787.6 |########################################
  983555982.9 |
  1040302178.3 |########
  1097048373.6 |
  1153794569.0 |################
  1210540764.3 |
  1267286959.7 |################
  1324033155.0 |
  1380779350.3 |
  1437525545.7 |
  1494271741.0 |########
  1551017936.4 |
  1607764131.7 |
  1664510327.1 |########
  1721256522.4 |
  1778002717.7 |
  1834748913.1 |
  1891495108.4 |
  1948241303.8 |
  2004987499.1 |
  (1 below, 2 above range)

index_part_sources (n=15, range 27005779.2-125938206.9 ns)
  27005779.2 |##########
  31952400.6 |########################################
  36899021.9 |##########
  41845643.3 |####################
  46792264.7 |##########
  51738886.1 |
  56685507.5 |
  61632128.9 |##########
  66578750.2 |
  71525371.6 |
  76471993.0 |
  81418614.4 |
  86365235.8 |##########
  91311857.2 |
  96258478.6 |
  101205099.9 |
  106151721.3 |##########
  111098342.7 |
  116044964.1 |
  120991585.5 |
  (2 below, 1 above range)

index_warm_open (n=15, range 814360258.3-1799845753.4 ns)
  814360258.3 |########################################
  863634533.0 |########################################
  912908807.8 |
  962183082.5 |##########################
  1011457357.3 |##########################
  1060731632.1 |
  1110005906.8 |
  1159280181.6 |
  1208554456.3 |
  1257828731.1 |
  1307103005.8 |
  1356377280.6 |
  1405651555.3 |
  1454925830.1 |
  1504200104.9 |
  1553474379.6 |
  1602748654.4 |#############
  1652022929.1 |
  1701297203.9 |##########################
  1750571478.6 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 88136.9-180144.3 ns)
  88136.9 |
  92737.3 |
  97337.7 |
  101938.0 |#############
  106538.4 |
  111138.8 |
  115739.1 |##########################
  120339.5 |
  124939.9 |##########################
  129540.2 |########################################
  134140.6 |#############
  138741.0 |
  143341.4 |
  147941.7 |
  152542.1 |
  157142.5 |
  161742.8 |
  166343.2 |
  170943.6 |##########################
  175543.9 |#############
  (2 below, 1 above range)

lint_open_index (n=15, range 16745945.8-36612260.2 ns)
  16745945.8 |########################################
  17739261.6 |########################################
  18732577.3 |##########
  19725893.0 |##########
  20719208.7 |##########
  21712524.4 |
  22705840.2 |
  23699155.9 |
  24692471.6 |##########
  25685787.3 |
  26679103.0 |
  27672418.8 |
  28665734.5 |
  29659050.2 |
  30652365.9 |
  31645681.6 |
  32638997.4 |##########
  33632313.1 |
  34625628.8 |
  35618944.5 |
  (1 below, 1 above range)

registry_check (n=15, range 388048690.9-577781393.6 ns)
  388048690.9 |
  397535326.1 |
  407021961.2 |
  416508596.3 |
  425995231.5 |
  435481866.6 |####################
  444968501.7 |####################
  454455136.9 |####################
  463941772.0 |
  473428407.1 |####################
  482915042.3 |
  492401677.4 |########################################
  501888312.6 |########################################
  511374947.7 |
  520861582.8 |####################
  530348218.0 |####################
  539834853.1 |####################
  549321488.2 |
  558808123.4 |
  568294758.5 |####################
  (2 below, 1 above range)

registry_index_warm (n=15, range 886798932.3-2597291469.6 ns)
  886798932.3 |##########################
  972323559.1 |##########################
  1057848186.0 |
  1143372812.9 |
  1228897439.7 |########################################
  1314422066.6 |##########################
  1399946693.5 |
  1485471320.3 |
  1570995947.2 |
  1656520574.1 |
  1742045200.9 |##########################
  1827569827.8 |
  1913094454.7 |
  1998619081.5 |
  2084143708.4 |
  2169668335.3 |
  2255192962.1 |
  2340717589.0 |
  2426242215.9 |#############
  2511766842.7 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=229.9% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=23.2% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1889.1% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=433.7% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=142.4% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=91.0% (high variance, measurements may be unstable)
- **cold_part_parse**: worst_20/best_20 = 3.9x (possible bimodal distribution)
- **cold_part_parse**: bridge=30.1% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=37.9% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=11.7% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=94.9% (high variance, measurements may be unstable)
- **cold_part_view**: worst_20/best_20 = 6.4x (possible bimodal distribution)
- **cold_part_view**: bridge=695.7% of algo (FFI overhead may distort results)
- **index_cold**: CV=33.5% (high variance, measurements may be unstable)
- **index_cold**: bridge=83.5% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=71.4% (high variance, measurements may be unstable)
- **index_part_sources**: worst_20/best_20 = 4.7x (possible bimodal distribution)
- **index_warm_open**: CV=34.1% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=107.7% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=24.2% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=977323.7% of algo (FFI overhead may distort results)
- **lint_open_index**: CV=41.3% (high variance, measurements may be unstable)
- **lint_open_index**: bridge=11238.0% of algo (FFI overhead may distort results)
- **registry_index_warm**: CV=40.5% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=95.0% of algo (FFI overhead may distort results)
