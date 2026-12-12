# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 176% faster than the next best (index_part_sources)

lint_open_bare (58.77 us) leads index_part_sources (162.27 us) by 176%, a clear separation rather than a photo finish. CV 191.3%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -34.66 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 8364.3x slower than the field

ref_check (491.59 ms) is 8364.3x the fastest (58.77 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_view shows alternating (throttle bounce) (autocorr -0.67)

cold_part_view's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {lint_open_bare, index_part_sources, cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, registry_index_warm, index_warm_churned, index_cold, registry_check, index_warm_rollover} vs {ref_index_warm, ref_check} (574% apart)

The field splits into a fast tier {lint_open_bare, index_part_sources, cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, index_warm_open, registry_index_warm, index_warm_churned, index_cold, registry_check, index_warm_rollover} and a slow tier {ref_index_warm, ref_check} with a 574% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 8364.3x the fastest

Fastest lint_open_bare (58.77 us) to slowest ref_check (491.59 ms): 8364.3x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_config is inconsistent: worst-20% is 23.9x its best-20%

cold_part_config's best 20% of batches run at 646.51 us but its worst 20% at 15.42 ms (23.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 58772.1 ns median (-99.8% vs baseline)
- 11 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 8364.34x (fastest 58772.1 ns, slowest 491589904.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04990c9d8b927 |
| Counter frequency | 2300229154 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 12026528ns | 10777842ns | 8819134ns | 11088271ns | 18048694ns | -68.13% |
| cold_part_close | 1230326ns | 1218495ns | 879062ns | 1208264ns | 1647777ns | -96.74% |
| cold_part_config | 3720519ns | 745583ns | 646961ns | 842584ns | 15427879ns | -90.14% |
| cold_part_gather | 7948587ns | 7778744ns | 7462264ns | 7770404ns | 8969462ns | -78.94% |
| cold_part_parse | 8096379ns | 7761039ns | 7590271ns | 7849848ns | 9342079ns | -78.54% |
| cold_part_read | 272064ns | 247960ns | 235808ns | 253676ns | 363482ns | -99.28% |
| cold_part_view | 4772683ns | 3218478ns | 2774384ns | 4006411ns | 9069799ns | -87.35% |
| index_cold | 35800003ns | 30930528ns | 30206427ns | 32429702ns | 51504483ns | -5.13% |
| index_open | 2659066ns | 2537022ns | 2099544ns | 2513021ns | 3656725ns | -92.95% |
| index_part_sources | 184007ns | 172380ns | 136117ns | 175193ns | 258338ns | -99.51% |
| index_warm_churned | 29544677ns | 26111908ns | 23239813ns | 27839824ns | 40964099ns | -21.70% |
| index_warm_open | 30232751ns | 24654779ns | 22025244ns | 28256618ns | 44368657ns | -19.88% |
| index_warm_rollover | 34700934ns | 36510349ns | 24285036ns | 35728371ns | 42034522ns | -8.04% |
| lint_open_bare | 129086ns | 64429ns | 49591ns | 95499ns | 309342ns | -99.66% |
| ref_check | 540923466ns | 491594262ns | 425689008ns | 490641536ns | 807003715ns | +1333.51% |
| ref_index_warm | 247444547ns | 246090936ns | 220241314ns | 244851135ns | 282428016ns | +555.76% |
| registry_check | 37734189ns | 34721179ns | 29593646ns | 35121176ns | 53713773ns | base |
| registry_index_warm | 25360844ns | 24988416ns | 21160749ns | 25421887ns | 29377811ns | -32.79% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 12019856ns | 8815843ns | 18040185ns | -68.14% | 0.000 |
| cold_part_close | 1224150ns | 875979ns | 1643775ns | -96.76% | 0.002 |
| cold_part_config | 3718250ns | 646506ns | 15422450ns | -90.14% | 0.001 |
| cold_part_gather | 7943167ns | 7458974ns | 8959662ns | -78.95% | 0.000 |
| cold_part_parse | 8091553ns | 7587319ns | 9337450ns | -78.55% | 0.000 |
| cold_part_read | 269970ns | 235432ns | 357320ns | -99.28% | 0.011 |
| cold_part_view | 4766555ns | 2766884ns | 9065172ns | -87.37% | 0.001 |
| index_cold | 35796883ns | 30203755ns | 51500874ns | -5.11% | 0.000 |
| index_open | 2655377ns | 2096194ns | 3652371ns | -92.96% | 0.001 |
| index_part_sources | 181848ns | 135685ns | 255120ns | -99.52% | 0.016 |
| index_warm_churned | 29540727ns | 23236223ns | 40959381ns | -21.70% | 0.000 |
| index_warm_open | 30229294ns | 22022105ns | 44364982ns | -19.87% | 0.000 |
| index_warm_rollover | 34697216ns | 24281895ns | 42030768ns | -8.03% | 0.000 |
| lint_open_bare | 125090ns | 46276ns | 305124ns | -99.67% | 0.024 |
| ref_check | 540917524ns | 425686008ns | 806991597ns | +1333.80% | 0.000 |
| ref_index_warm | 247440757ns | 220237655ns | 282424155ns | +555.88% | 0.000 |
| registry_check | 37726279ns | 29590812ns | 53696113ns | base | 0.000 |
| registry_index_warm | 25357354ns | 21157828ns | 29374245ns | -32.79% | 0.000 |

## Performance model

- Peak throughput: **0.065 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.4% |
| cold_part_close | 0.002 | 3.8% |
| cold_part_config | 0.004 | 6.2% |
| cold_part_gather | 0.000 | 0.6% |
| cold_part_parse | 0.000 | 0.6% |
| cold_part_read | 0.012 | 18.7% |
| cold_part_view | 0.001 | 1.4% |
| index_cold | 0.000 | 0.1% |
| index_open | 0.001 | 1.8% |
| index_part_sources | 0.018 | 28.5% |
| index_warm_churned | 0.000 | 0.2% |
| index_warm_open | 0.000 | 0.2% |
| index_warm_rollover | 0.000 | 0.1% |
| lint_open_bare | 0.051 | 78.7% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.1% |
| registry_index_warm | 0.000 | 0.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 12026528ns | 12026528ns | -68.13% |
| cold_part_close | 1230326ns | 1230326ns | -96.74% |
| cold_part_config | 3720519ns | 3720519ns | -90.14% |
| cold_part_gather | 7948587ns | 7948587ns | -78.94% |
| cold_part_parse | 8096379ns | 8096379ns | -78.54% |
| cold_part_read | 272064ns | 272064ns | -99.28% |
| cold_part_view | 4772683ns | 4772683ns | -87.35% |
| index_cold | 35800003ns | 35800003ns | -5.13% |
| index_open | 2659066ns | 2659066ns | -92.95% |
| index_part_sources | 184007ns | 184007ns | -99.51% |
| index_warm_churned | 29544677ns | 29544677ns | -21.70% |
| index_warm_open | 30232751ns | 30232751ns | -19.88% |
| index_warm_rollover | 34700934ns | 34700934ns | -8.04% |
| lint_open_bare | 129086ns | 129086ns | -99.66% |
| ref_check | 540923466ns | 540923466ns | +1333.51% |
| ref_index_warm | 247444547ns | 247444547ns | +555.76% |
| registry_check | 37734189ns | 37734189ns | base |
| registry_index_warm | 25360844ns | 25360844ns | -32.79% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 34717751ns | base | --- | [33522456, 42815927] | --- | --- | --- | --- |
| cold_part_check | 10773966ns | -24307745.2ns (-70.0%) | [-25674572, -21538139]ns | [9407767, 17364229] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 1213716ns | -33453163.1ns (-96.4%) | [-37119080, -30180391]ns | [909889, 1572186] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 743101ns | -33259004.8ns (-95.8%) | [-36184348, -30521984]ns | [657972, 1046059] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 7775966ns | -26766954.1ns (-77.1%) | [-29091054, -23558306]ns | [7651069, 7845612] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 7757458ns | -27100723.4ns (-78.1%) | [-29124088, -24691433]ns | [7717958, 8090527] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 247247ns | -34365140.9ns (-99.0%) | [-38199441, -33275824]ns | [238561, 265808] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 3214022ns | -30749433.6ns (-88.6%) | [-33577955, -27606795]ns | [2931497, 8799068] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 30927093ns | no significant difference | [-6888578, +7318747]ns | [30538246, 41323164] | no | 0.1343 | 0.1185 | 0 |
| index_open | 2533630ns | -31945103.0ns (-92.0%) | [-34380661, -30635502]ns | [2348402, 2669323] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 162270ns | -34581235.7ns (-99.6%) | [-36837905, -33388014]ns | [136515, 245798] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 26108601ns | no significant difference | [-12393064, +50184]ns | [25422770, 30566839] | no | 0.1343 | 0.1185 | 0 |
| index_warm_open | 24650667ns | no significant difference | [-13064659, +8327237]ns | [22208675, 42907757] | no | 0.3206 | 0.3018 | 0 |
| index_warm_rollover | 36506179ns | no significant difference | [-10862673, +3241210]ns | [24544897, 41287873] | no | 0.6072 | 0.6072 | 0 |
| lint_open_bare | 58772ns | -34663311.5ns (-99.8%) | [-36937911, -33459641]ns | [47527, 62815] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 491589904ns | +452158684.9ns (+1302.4%) | [+426272475, +478884743]ns | [453756664, 512407198] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 246086789ns | +212176280.5ns (+611.1%) | [+191469179, +223922391]ns | [225238784, 254992208] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 24985039ns | -10014218.2ns (-28.8%) | [-13538451, -6705937]ns | [21399824, 27564270] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 33522456ns | -66.9% | -96.2% | -98.0% | -76.6% | -75.9% | -99.3% | -91.3% | -8.9% | -92.2% | -99.6% | -8.8% | -26.5% | -26.8% | -99.8% | +1428.5% | +638.8% | -19.5% |
| 1 | 2 | 42815927ns | -59.4% | -96.3% | -98.3% | -81.8% | -82.0% | -99.4% | -79.4% | -28.6% | -93.8% | -99.7% | -39.0% | -48.1% | -14.7% | -99.9% | +1042.2% | +495.6% | -35.6% |
| 1 | 3 | 33769605ns | -72.1% | -97.3% | -96.9% | -77.3% | -76.3% | -99.3% | -91.3% | +22.4% | -93.0% | -99.3% | -24.7% | +27.1% | +22.3% | -99.8% | +1243.7% | +567.0% | -36.6% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.639 | HIGH- (thermal bounce) |
| cold_part_close | -0.476 | moderate- |
| cold_part_config | -0.063 | ok |
| cold_part_gather | -0.015 | ok |
| cold_part_parse | -0.639 | HIGH- (thermal bounce) |
| cold_part_read | -0.611 | HIGH- (thermal bounce) |
| cold_part_view | -0.667 | HIGH- (thermal bounce) |
| index_cold | -0.166 | ok |
| index_open | -0.263 | moderate- |
| index_part_sources | -0.141 | ok |
| index_warm_churned | -0.101 | ok |
| index_warm_open | -0.232 | moderate- |
| index_warm_rollover | -0.039 | ok |
| lint_open_bare | -0.623 | HIGH- (thermal bounce) |
| ref_check | -0.009 | ok |
| ref_index_warm | -0.318 | moderate- |
| registry_check | -0.666 | HIGH- (thermal bounce) |
| registry_index_warm | -0.218 | moderate- |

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
- **index_warm_open**: won 2/3, lost 1/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 32563342.9ns | 12019855.6ns | 270.9% | HIGH |
| cold_part_close | 20760078.4ns | 1224149.9ns | 1695.9% | HIGH |
| cold_part_config | 199773.6ns | 3718249.8ns | 5.4% | HIGH |
| cold_part_gather | 12291895.6ns | 7943167.0ns | 154.7% | HIGH |
| cold_part_parse | 2339918.2ns | 8091552.6ns | 28.9% | HIGH |
| cold_part_read | 801101.8ns | 269970.2ns | 296.7% | HIGH |
| cold_part_view | 30624639.5ns | 4766554.8ns | 642.5% | HIGH |
| index_cold | 37639037.9ns | 35796882.7ns | 105.1% | HIGH |
| index_open | 60936073.4ns | 2655377.4ns | 2294.8% | HIGH |
| index_part_sources | 786918.6ns | 181847.8ns | 432.7% | HIGH |
| index_warm_churned | 405687209.3ns | 29540726.8ns | 1373.3% | HIGH |
| index_warm_open | 38884431.9ns | 30229293.7ns | 128.6% | HIGH |
| index_warm_rollover | 49127761.6ns | 34697215.7ns | 141.6% | HIGH |
| lint_open_bare | 57466519.8ns | 125090.2ns | 45940.1% | HIGH |
| ref_check | 1476.9ns | 540917524.5ns | 0.0% |  |
| ref_index_warm | 251075505.1ns | 247440756.6ns | 101.5% | HIGH |
| registry_check | 1563.2ns | 37726279.4ns | 0.0% |  |
| registry_index_warm | 27685314.7ns | 25357354.4ns | 109.2% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 8815842.9-18040185.2 ns)
  8815842.9 |####################
  9277060.0 |########################################
  9738277.1 |########################################
  10199494.2 |
  10660711.4 |########################################
  11121928.5 |####################
  11583145.6 |
  12044362.7 |
  12505579.8 |####################
  12966796.9 |
  13428014.1 |
  13889231.2 |
  14350448.3 |
  14811665.4 |
  15272882.5 |####################
  15734099.6 |
  16195316.7 |
  16656533.9 |
  17117751.0 |####################
  17578968.1 |
  (2 below, 2 above range)

cold_part_close (n=15, range 875979.0-1643774.7 ns)
  875979.0 |####################
  914368.8 |####################
  952758.6 |
  991148.4 |####################
  1029538.1 |####################
  1067927.9 |
  1106317.7 |
  1144707.5 |####################
  1183097.3 |####################
  1221487.1 |
  1259876.9 |########################################
  1298266.7 |####################
  1336656.4 |
  1375046.2 |
  1413436.0 |
  1451825.8 |
  1490215.6 |####################
  1528605.4 |
  1566995.2 |####################
  1605384.9 |####################
  (2 below, 1 above range)

cold_part_config (n=15, range 646505.8-15422449.6 ns)
  646505.8 |########################################
  1385303.0 |
  2124100.2 |
  2862897.4 |
  3601694.6 |
  4340491.8 |
  5079289.0 |
  5818086.1 |
  6556883.3 |
  7295680.5 |
  8034477.7 |
  8773274.9 |
  9512072.1 |
  10250869.3 |
  10989666.4 |
  11728463.6 |
  12467260.8 |
  13206058.0 |
  13944855.2 |
  14683652.4 |###
  (1 below, 1 above range)

cold_part_gather (n=15, range 7458973.6-8959662.5 ns)
  7458973.6 |
  7534008.0 |
  7609042.5 |##############################
  7684076.9 |##########
  7759111.4 |########################################
  7834145.8 |####################
  7909180.3 |##########
  7984214.7 |
  8059249.2 |
  8134283.6 |
  8209318.1 |
  8284352.5 |
  8359386.9 |
  8434421.4 |
  8509455.8 |
  8584490.3 |
  8659524.7 |##########
  8734559.2 |
  8809593.6 |
  8884628.1 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 7587318.7-9337449.7 ns)
  7587318.7 |################
  7674825.2 |########################################
  7762331.8 |########
  7849838.4 |
  7937344.9 |########
  8024851.5 |################
  8112358.0 |
  8199864.6 |
  8287371.1 |########
  8374877.7 |
  8462384.2 |
  8549890.8 |
  8637397.3 |
  8724903.9 |
  8812410.4 |
  8899917.0 |
  8987423.5 |
  9074930.1 |########
  9162436.6 |
  9249943.2 |
  (1 below, 1 above range)

cold_part_read (n=15, range 235431.7-357320.5 ns)
  235431.7 |########################################
  241526.1 |##############################
  247620.5 |
  253715.0 |##########
  259809.4 |####################
  265903.9 |
  271998.3 |##########
  278092.8 |
  284187.2 |
  290281.6 |
  296376.1 |
  302470.5 |
  308565.0 |##########
  314659.4 |
  320753.8 |
  326848.3 |
  332942.7 |
  339037.2 |
  345131.6 |
  351226.1 |##########
  (1 below, 1 above range)

cold_part_view (n=15, range 2766884.1-9065172.4 ns)
  2766884.1 |########################################
  3081798.5 |######
  3396712.9 |#############
  3711627.3 |
  4026541.7 |
  4341456.2 |
  4656370.6 |
  4971285.0 |
  5286199.4 |
  5601113.8 |######
  5916028.2 |
  6230942.7 |
  6545857.1 |
  6860771.5 |
  7175685.9 |
  7490600.3 |
  7805514.7 |
  8120429.2 |
  8435343.6 |######
  8750258.0 |#############
  (1 below, 1 above range)

index_cold (n=15, range 30203754.9-51500874.2 ns)
  30203754.9 |########################################
  31268610.9 |######
  32333466.8 |
  33398322.8 |######
  34463178.8 |######
  35528034.7 |
  36592890.7 |######
  37657746.7 |
  38722602.6 |
  39787458.6 |
  40852314.5 |######
  41917170.5 |
  42982026.5 |
  44046882.4 |
  45111738.4 |
  46176594.4 |
  47241450.3 |
  48306306.3 |
  49371162.3 |
  50436018.2 |
  (2 below, 2 above range)

index_open (n=15, range 2096194.3-3652371.4 ns)
  2096194.3 |#############
  2174003.2 |#############
  2251812.0 |#############
  2329620.9 |##########################
  2407429.8 |
  2485238.6 |########################################
  2563047.5 |#############
  2640856.3 |##########################
  2718665.2 |
  2796474.0 |
  2874282.9 |##########################
  2952091.7 |
  3029900.6 |
  3107709.4 |
  3185518.3 |
  3263327.2 |
  3341136.0 |
  3418944.9 |
  3496753.7 |
  3574562.6 |
  (1 below, 1 above range)

index_part_sources (n=15, range 135685.0-255120.5 ns)
  135685.0 |########################################
  141656.8 |##########
  147628.5 |
  153600.3 |##########
  159572.1 |##########
  165543.9 |
  171515.6 |
  177487.4 |####################
  183459.2 |
  189431.0 |
  195402.8 |
  201374.5 |
  207346.3 |
  213318.1 |##########
  219289.8 |
  225261.6 |
  231233.4 |##########
  237205.2 |
  243177.0 |##########
  249148.7 |##########
  (1 below, 1 above range)

index_warm_churned (n=15, range 23236222.8-40959380.9 ns)
  23236222.8 |
  24122380.7 |########################################
  25008538.6 |########################################
  25894696.5 |########################################
  26780854.5 |
  27667012.4 |####################
  28553170.3 |
  29439328.2 |
  30325486.1 |####################
  31211644.0 |####################
  32097801.9 |
  32983959.8 |####################
  33870117.7 |
  34756275.6 |####################
  35642433.5 |
  36528591.4 |
  37414749.3 |
  38300907.2 |
  39187065.1 |
  40073223.0 |
  (2 below, 2 above range)

index_warm_open (n=15, range 22022105.3-44364981.9 ns)
  22022105.3 |#############
  23139249.1 |##########################
  24256393.0 |########################################
  25373536.8 |##########################
  26490680.6 |
  27607824.4 |
  28724968.3 |
  29842112.1 |
  30959255.9 |
  32076399.8 |
  33193543.6 |
  34310687.4 |
  35427831.2 |
  36544975.1 |
  37662118.9 |
  38779262.7 |
  39896406.6 |#############
  41013550.4 |#############
  42130694.2 |#############
  43247838.0 |#############
  (2 below, 1 above range)

index_warm_rollover (n=15, range 24281894.7-42030768.3 ns)
  24281894.7 |##########################
  25169338.3 |#############
  26056782.0 |
  26944225.7 |
  27831669.4 |
  28719113.1 |#############
  29606556.7 |
  30494000.4 |
  31381444.1 |
  32268887.8 |
  33156331.5 |
  34043775.1 |
  34931218.8 |#############
  35818662.5 |##########################
  36706106.2 |
  37593549.9 |
  38480993.5 |########################################
  39368437.2 |
  40255880.9 |#############
  41143324.6 |#############
  (1 below, 2 above range)

lint_open_bare (n=15, range 46276.3-305123.5 ns)
  46276.3 |########################################
  59218.6 |#############
  72161.0 |
  85103.4 |
  98045.7 |
  110988.1 |
  123930.4 |
  136872.8 |
  149815.2 |
  162757.5 |
  175699.9 |
  188642.3 |######
  201584.6 |
  214527.0 |######
  227469.4 |#############
  240411.7 |
  253354.1 |
  266296.4 |
  279238.8 |
  292181.2 |
  (2 below, 1 above range)

ref_check (n=15, range 425686007.5-806991596.6 ns)
  425686007.5 |
  444751287.0 |################
  463816566.4 |########
  482881845.9 |########################################
  501947125.4 |################
  521012404.8 |########
  540077684.3 |########
  559142963.7 |
  578208243.2 |
  597273522.6 |
  616338802.1 |
  635404081.5 |
  654469361.0 |
  673534640.4 |
  692599919.9 |
  711665199.4 |
  730730478.8 |
  749795758.3 |
  768861037.7 |
  787926317.2 |
  (2 below, 1 above range)

ref_index_warm (n=15, range 220237655.2-282424154.8 ns)
  220237655.2 |
  223346980.2 |########################################
  226456305.2 |
  229565630.1 |
  232674955.1 |
  235784280.1 |########################################
  238893605.1 |####################
  242002930.0 |
  245112255.0 |########################################
  248221580.0 |####################
  251330905.0 |
  254440230.0 |####################
  257549554.9 |
  260658879.9 |########################################
  263768204.9 |
  266877529.9 |
  269986854.9 |
  273096179.8 |
  276205504.8 |
  279314829.8 |
  (2 below, 2 above range)

registry_check (n=15, range 29590811.6-53696112.7 ns)
  29590811.6 |#############
  30796076.7 |##########################
  32001341.7 |
  33206606.8 |########################################
  34411871.9 |#############
  35617136.9 |#############
  36822402.0 |##########################
  38027667.0 |#############
  39232932.1 |
  40438197.1 |
  41643462.2 |#############
  42848727.2 |
  44053992.3 |
  45259257.3 |
  46464522.4 |
  47669787.5 |
  48875052.5 |
  50080317.6 |
  51285582.6 |
  52490847.7 |#############
  (1 below, 1 above range)

registry_index_warm (n=15, range 21157828.3-29374245.0 ns)
  21157828.3 |########################################
  21568649.1 |
  21979469.9 |
  22390290.8 |
  22801111.6 |
  23211932.5 |
  23622753.3 |
  24033574.1 |#############
  24444395.0 |
  24855215.8 |########################################
  25266036.6 |
  25676857.5 |#############
  26087678.3 |
  26498499.2 |
  26909320.0 |#############
  27320140.8 |#############
  27730961.7 |########################################
  28141782.5 |
  28552603.4 |
  28963424.2 |
  (1 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: CV=28.6% (high variance, measurements may be unstable)
- **cold_part_check**: bridge=272.6% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=22.8% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1609.6% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=213.1% (high variance, measurements may be unstable)
- **cold_part_config**: worst_20/best_20 = 23.9x (possible bimodal distribution)
- **cold_part_config**: bridge=29.1% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=158.8% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=31.6% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=276.4% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=54.4% (high variance, measurements may be unstable)
- **cold_part_view**: worst_20/best_20 = 3.3x (possible bimodal distribution)
- **cold_part_view**: bridge=710.7% of algo (FFI overhead may distort results)
- **index_cold**: CV=24.4% (high variance, measurements may be unstable)
- **index_cold**: bridge=95.0% of algo (FFI overhead may distort results)
- **index_open**: CV=26.8% (high variance, measurements may be unstable)
- **index_open**: bridge=2083.4% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=25.7% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=410.6% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=22.7% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1313.2% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=30.1% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=128.0% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=149.6% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=89.9% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 6.6x (possible bimodal distribution)
- **lint_open_bare**: bridge=90714.1% of algo (FFI overhead may distort results)
- **ref_check**: CV=40.3% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=99.2% of algo (FFI overhead may distort results)
- **registry_check**: CV=24.9% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=105.5% of algo (FFI overhead may distort results)
