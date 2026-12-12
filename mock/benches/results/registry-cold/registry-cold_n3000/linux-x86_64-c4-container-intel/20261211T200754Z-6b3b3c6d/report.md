# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 96% faster than the next best (index_part_sources)

lint_open_bare (113.38 us) leads index_part_sources (222.48 us) by 96%, a clear separation rather than a photo finish. CV 119.9%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -40.03 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 4785.4x slower than the field

ref_check (542.54 ms) is 4785.4x the fastest (113.38 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_bare is fastest but the noisiest (CV 119.9%)

lint_open_bare wins on median (113.38 us) yet has the highest variance (CV 119.9%), while cold_part_gather is the steadiest (CV 1.1%, 7.83 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### cold_part_config shows alternating (throttle bounce) (autocorr -0.60)

cold_part_config's per-pass series has lag-1 autocorrelation -0.60, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {lint_open_bare, index_part_sources, cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_gather, cold_part_parse, cold_part_check, index_warm_rollover, registry_index_warm, index_warm_churned, index_cold, registry_check, index_warm_open} vs {ref_index_warm, ref_check} (558% apart)

The field splits into a fast tier {lint_open_bare, index_part_sources, cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_gather, cold_part_parse, cold_part_check, index_warm_rollover, registry_index_warm, index_warm_churned, index_cold, registry_check, index_warm_open} and a slow tier {ref_index_warm, ref_check} with a 558% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 4785.4x the fastest

Fastest lint_open_bare (113.38 us) to slowest ref_check (542.54 ms): 4785.4x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 7.8x its best-20%

lint_open_bare's best 20% of batches run at 51.09 us but its worst 20% at 396.35 us (7.8x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 113375.7 ns median (-99.7% vs baseline)
- 11 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 4785.37x (fastest 113375.7 ns, slowest 542544330.1 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04c923d759509 |
| Counter frequency | 2300289928 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 10908283ns | 10397946ns | 9706257ns | 10437900ns | 13521461ns | -72.88% |
| cold_part_close | 1464847ns | 1376592ns | 1141862ns | 1454518ns | 1818820ns | -96.36% |
| cold_part_config | 690670ns | 677773ns | 629861ns | 683786ns | 772133ns | -98.28% |
| cold_part_gather | 7832048ns | 7836862ns | 7707495ns | 7836555ns | 7943080ns | -80.53% |
| cold_part_parse | 9123860ns | 8040194ns | 7701318ns | 8823039ns | 11448866ns | -77.32% |
| cold_part_read | 344388ns | 321634ns | 255965ns | 328951ns | 479119ns | -99.14% |
| cold_part_view | 3620174ns | 3744852ns | 3074746ns | 3634927ns | 4121344ns | -91.00% |
| index_cold | 36304148ns | 35595767ns | 33883099ns | 35855887ns | 40069979ns | -9.74% |
| index_open | 3009892ns | 2772611ns | 2136971ns | 2927242ns | 4130765ns | -92.52% |
| index_part_sources | 216599ns | 225217ns | 146724ns | 215396ns | 290081ns | -99.46% |
| index_warm_churned | 36921625ns | 31946066ns | 24308367ns | 35427874ns | 54016134ns | -8.21% |
| index_warm_open | 37722746ns | 41182970ns | 26696623ns | 37541710ns | 49291975ns | -6.22% |
| index_warm_rollover | 29838041ns | 30211572ns | 26128940ns | 29389256ns | 34893498ns | -25.82% |
| lint_open_bare | 188994ns | 118362ns | 54678ns | 163434ns | 399992ns | -99.53% |
| ref_check | 535246793ns | 542565104ns | 469243780ns | 531719602ns | 611831378ns | +1230.68% |
| ref_index_warm | 265694315ns | 270758446ns | 222903944ns | 263694641ns | 314483709ns | +560.54% |
| registry_check | 40223671ns | 40089762ns | 29682951ns | 40444035ns | 50103297ns | base |
| registry_index_warm | 30455867ns | 30734195ns | 24895495ns | 30044660ns | 37249862ns | -24.28% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 10899245ns | 9698110ns | 13516845ns | -72.90% | 0.000 |
| cold_part_close | 1458738ns | 1135910ns | 1814140ns | -96.37% | 0.002 |
| cold_part_config | 688611ns | 629449ns | 767707ns | -98.29% | 0.004 |
| cold_part_gather | 7826156ns | 7704015ns | 7939264ns | -80.54% | 0.000 |
| cold_part_parse | 9118631ns | 7698535ns | 11441012ns | -77.33% | 0.000 |
| cold_part_read | 341489ns | 255294ns | 474975ns | -99.15% | 0.009 |
| cold_part_view | 3613187ns | 3070651ns | 4108553ns | -91.02% | 0.001 |
| index_cold | 36300136ns | 33879140ns | 40065847ns | -9.74% | 0.000 |
| index_open | 3005850ns | 2132844ns | 4126384ns | -92.53% | 0.001 |
| index_part_sources | 213761ns | 144291ns | 286764ns | -99.47% | 0.014 |
| index_warm_churned | 36917297ns | 24304537ns | 54010908ns | -8.21% | 0.000 |
| index_warm_open | 37718714ns | 26692471ns | 49287099ns | -6.21% | 0.000 |
| index_warm_rollover | 29834068ns | 26125045ns | 34888347ns | -25.82% | 0.000 |
| lint_open_bare | 184973ns | 51094ns | 396351ns | -99.54% | 0.016 |
| ref_check | 535239977ns | 469239487ns | 611824610ns | +1230.84% | 0.000 |
| ref_index_warm | 265690328ns | 222900048ns | 314478852ns | +560.62% | 0.000 |
| registry_check | 40218083ns | 29679550ns | 50097235ns | base | 0.000 |
| registry_index_warm | 30452049ns | 24892527ns | 37246001ns | -24.28% | 0.000 |

## Performance model

- Peak throughput: **0.059 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.5% |
| cold_part_close | 0.002 | 3.8% |
| cold_part_config | 0.004 | 7.6% |
| cold_part_gather | 0.000 | 0.7% |
| cold_part_parse | 0.000 | 0.6% |
| cold_part_read | 0.010 | 16.4% |
| cold_part_view | 0.001 | 1.4% |
| index_cold | 0.000 | 0.1% |
| index_open | 0.001 | 1.8% |
| index_part_sources | 0.013 | 23.0% |
| index_warm_churned | 0.000 | 0.2% |
| index_warm_open | 0.000 | 0.1% |
| index_warm_rollover | 0.000 | 0.2% |
| lint_open_bare | 0.026 | 45.1% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.1% |
| registry_index_warm | 0.000 | 0.2% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 10908283ns | 10908283ns | -72.88% |
| cold_part_close | 1464847ns | 1464847ns | -96.36% |
| cold_part_config | 690670ns | 690670ns | -98.28% |
| cold_part_gather | 7832048ns | 7832048ns | -80.53% |
| cold_part_parse | 9123860ns | 9123860ns | -77.32% |
| cold_part_read | 344388ns | 344388ns | -99.14% |
| cold_part_view | 3620174ns | 3620174ns | -91.00% |
| index_cold | 36304148ns | 36304148ns | -9.74% |
| index_open | 3009892ns | 3009892ns | -92.52% |
| index_part_sources | 216599ns | 216599ns | -99.46% |
| index_warm_churned | 36921625ns | 36921625ns | -8.21% |
| index_warm_open | 37722746ns | 37722746ns | -6.22% |
| index_warm_rollover | 29838041ns | 29838041ns | -25.82% |
| lint_open_bare | 188994ns | 188994ns | -99.53% |
| ref_check | 535246793ns | 535246793ns | +1230.68% |
| ref_index_warm | 265694315ns | 265694315ns | +560.54% |
| registry_check | 40223671ns | 40223671ns | base |
| registry_index_warm | 30455867ns | 30455867ns | -24.28% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 40085611ns | base | --- | [29736585, 48030438] | --- | --- | --- | --- |
| cold_part_check | 10392520ns | -29602128.1ns (-73.8%) | [-36492798, -22032528]ns | [10149555, 10553854] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 1361142ns | -38599144.8ns (-96.3%) | [-45558911, -30287708]ns | [1216245, 1764038] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 676089ns | -39423631.8ns (-98.3%) | [-46205824, -31149439]ns | [655527, 709357] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 7827168ns | -32363104.5ns (-80.7%) | [-39040620, -23986746]ns | [7774510, 7884199] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 8037437ns | -28746753.0ns (-71.7%) | [-39425321, -24479446]ns | [7760856, 11369102] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 311511ns | -39835021.9ns (-99.4%) | [-46696766, -32026688]ns | [261605, 403284] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 3741482ns | -36273156.1ns (-90.5%) | [-42812796, -27733382]ns | [3199886, 3821015] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 35592304ns | no significant difference | [-8265757, +3203162]ns | [34301260, 36682284] | no | 0.3206 | 0.3018 | 0 |
| index_open | 2767942ns | -37782950.9ns (-94.3%) | [-42489726, -29138898]ns | [2148083, 3575678] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 222482ns | -39937066.0ns (-99.6%) | [-46687376, -32155434]ns | [148545, 236321] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 31939999ns | no significant difference | [-14904930, +6157582]ns | [26217834, 51266581] | no | 0.6072 | 0.6072 | 0 |
| index_warm_open | 41178596ns | no significant difference | [-5578496, +1525032]ns | [27264161, 47776657] | no | 0.1343 | 0.1185 | 0 |
| index_warm_rollover | 30206717ns | -13402621.0ns (-33.4%) | [-18204147, -1722167]ns | [26381863, 31875713] | YES (adj: no) | 0.1343 | 0.1185 | 0 |
| lint_open_bare | 113376ns | -40032606.3ns (-99.9%) | [-46801805, -32079829]ns | [62004, 290598] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 542544330ns | +502890766.6ns (+1254.5%) | [+440219731, +527127905]ns | [491328869, 577476352] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 270755148ns | +231222110.5ns (+576.8%) | [+199226816, +244036106]ns | [233957053, 279996851] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 30730132ns | -12940769.1ns (-32.3%) | [-15452232, -3568078]ns | [25023847, 34105883] | YES | 0.0097 | 0.0074 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 40085611ns | -74.1% | -96.6% | -98.3% | -80.3% | -71.6% | -99.3% | -90.5% | -9.4% | -94.6% | -99.6% | -34.6% | +19.2% | -34.2% | -99.8% | +1125.7% | +483.6% | -37.6% |
| 1 | 2 | 48030438ns | -78.0% | -97.5% | -98.5% | -83.6% | -83.8% | -99.2% | -92.2% | -23.6% | -92.6% | -99.5% | +6.7% | -13.7% | -36.4% | -99.8% | +975.8% | +483.0% | -29.0% |
| 1 | 3 | 29736585ns | -65.9% | -94.1% | -97.8% | -73.9% | -73.4% | -98.8% | -89.2% | +15.4% | -88.4% | -99.2% | +31.4% | -8.3% | +7.2% | -99.0% | +1842.0% | +820.7% | -1.4% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.429 | moderate- |
| cold_part_close | -0.327 | moderate- |
| cold_part_config | -0.599 | HIGH- (thermal bounce) |
| cold_part_gather | -0.130 | ok |
| cold_part_parse | -0.190 | ok |
| cold_part_read | -0.445 | moderate- |
| cold_part_view | -0.104 | ok |
| index_cold | -0.254 | moderate- |
| index_open | -0.211 | moderate- |
| index_part_sources | -0.205 | moderate- |
| index_warm_churned | -0.491 | moderate- |
| index_warm_open | -0.031 | ok |
| index_warm_rollover | -0.053 | ok |
| lint_open_bare | -0.073 | ok |
| ref_check | -0.035 | ok |
| ref_index_warm | -0.243 | moderate- |
| registry_check | -0.455 | moderate- |
| registry_index_warm | -0.517 | HIGH- (thermal bounce) |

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
- **index_warm_churned**: won 1/3, lost 2/3
- **index_warm_open**: won 2/3, lost 1/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 29314731.0ns | 10899245.1ns | 269.0% | HIGH |
| cold_part_close | 20930191.6ns | 1458738.4ns | 1434.8% | HIGH |
| cold_part_config | 148804.0ns | 688611.0ns | 21.6% | HIGH |
| cold_part_gather | 12496542.9ns | 7826156.4ns | 159.7% | HIGH |
| cold_part_parse | 2565334.1ns | 9118631.3ns | 28.1% | HIGH |
| cold_part_read | 777695.8ns | 341489.1ns | 227.7% | HIGH |
| cold_part_view | 23112443.4ns | 3613187.4ns | 639.7% | HIGH |
| index_cold | 34996930.8ns | 36300136.3ns | 96.4% | HIGH |
| index_open | 61556678.6ns | 3005850.3ns | 2047.9% | HIGH |
| index_part_sources | 2438513.5ns | 213761.4ns | 1140.8% | HIGH |
| index_warm_churned | 462687438.1ns | 36917296.5ns | 1253.3% | HIGH |
| index_warm_open | 48540707.7ns | 37718713.9ns | 128.7% | HIGH |
| index_warm_rollover | 42892984.5ns | 29834067.6ns | 143.8% | HIGH |
| lint_open_bare | 81268688.2ns | 184973.3ns | 43935.4% | HIGH |
| ref_check | 1882.9ns | 535239976.5ns | 0.0% |  |
| ref_index_warm | 269222446.5ns | 265690328.4ns | 101.3% | HIGH |
| registry_check | 1674.4ns | 40218082.9ns | 0.0% |  |
| registry_index_warm | 28492971.7ns | 30452049.5ns | 93.6% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 9698109.6-13516845.0 ns)
  9698109.6 |##########
  9889046.3 |##########
  10079983.1 |##########
  10270919.9 |########################################
  10461856.6 |########################################
  10652793.4 |##########
  10843730.2 |
  11034667.0 |
  11225603.7 |
  11416540.5 |
  11607477.3 |
  11798414.0 |
  11989350.8 |
  12180287.6 |
  12371224.3 |
  12562161.1 |
  12753097.9 |
  12944034.7 |
  13134971.4 |
  13325908.2 |
  (1 below, 2 above range)

cold_part_close (n=15, range 1135909.6-1814139.6 ns)
  1135909.6 |
  1169821.1 |
  1203732.6 |#############
  1237644.1 |
  1271555.6 |
  1305467.1 |##########################
  1339378.6 |########################################
  1373290.1 |
  1407201.6 |
  1441113.1 |
  1475024.6 |#############
  1508936.1 |#############
  1542847.6 |
  1576759.1 |
  1610670.6 |#############
  1644582.1 |
  1678493.6 |#############
  1712405.1 |
  1746316.6 |#############
  1780228.1 |#############
  (2 below, 1 above range)

cold_part_config (n=15, range 629449.4-767706.7 ns)
  629449.4 |##########################
  636362.2 |
  643275.1 |
  650188.0 |#############
  657100.8 |##########################
  664013.7 |
  670926.6 |########################################
  677839.4 |
  684752.3 |
  691665.2 |
  698578.0 |#############
  705490.9 |#############
  712403.8 |#############
  719316.6 |
  726229.5 |
  733142.4 |#############
  740055.2 |#############
  746968.1 |
  753881.0 |
  760793.8 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 7704015.1-7939264.4 ns)
  7704015.1 |
  7715777.5 |####################
  7727540.0 |####################
  7739302.5 |
  7751064.9 |
  7762827.4 |####################
  7774589.9 |
  7786352.3 |
  7798114.8 |
  7809877.3 |####################
  7821639.7 |########################################
  7833402.2 |####################
  7845164.7 |
  7856927.1 |
  7868689.6 |####################
  7880452.1 |########################################
  7892214.5 |####################
  7903977.0 |####################
  7915739.5 |
  7927501.9 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 7698535.5-11441012.0 ns)
  7698535.5 |########################################
  7885659.3 |##############################
  8072783.1 |##########
  8259906.9 |
  8447030.8 |
  8634154.6 |
  8821278.4 |
  9008402.2 |##########
  9195526.1 |
  9382649.9 |
  9569773.7 |
  9756897.5 |
  9944021.4 |
  10131145.2 |
  10318269.0 |
  10505392.8 |
  10692516.7 |
  10879640.5 |
  11066764.3 |
  11253888.1 |########################################
  (1 below, 1 above range)

cold_part_read (n=15, range 255293.5-474974.7 ns)
  255293.5 |#############
  266277.6 |
  277261.6 |##########################
  288245.7 |
  299229.7 |#############
  310213.8 |##########################
  321197.8 |
  332181.9 |
  343166.0 |########################################
  354150.0 |
  365134.1 |
  376118.1 |
  387102.2 |
  398086.3 |#############
  409070.3 |
  420054.4 |#############
  431038.4 |
  442022.5 |#############
  453006.6 |
  463990.6 |
  (2 below, 1 above range)

cold_part_view (n=15, range 3070650.7-4108552.6 ns)
  3070650.7 |
  3122545.8 |####################
  3174440.9 |####################
  3226336.0 |####################
  3278231.1 |####################
  3330126.2 |####################
  3382021.3 |
  3433916.4 |
  3485811.5 |
  3537706.6 |
  3589601.7 |####################
  3641496.8 |
  3693391.9 |####################
  3745287.0 |####################
  3797182.1 |########################################
  3849077.1 |
  3900972.2 |####################
  3952867.3 |
  4004762.4 |
  4056657.5 |########################################
  (1 below, 1 above range)

index_cold (n=15, range 33879139.6-40065847.2 ns)
  33879139.6 |####################
  34188474.9 |####################
  34497810.3 |########################################
  34807145.7 |####################
  35116481.1 |####################
  35425816.5 |####################
  35735151.9 |####################
  36044487.2 |####################
  36353822.6 |
  36663158.0 |####################
  36972493.4 |
  37281828.8 |
  37591164.1 |
  37900499.5 |
  38209834.9 |
  38519170.3 |####################
  38828505.7 |
  39137841.1 |####################
  39447176.4 |####################
  39756511.8 |
  (1 below, 1 above range)

index_open (n=15, range 2132844.2-4126383.6 ns)
  2132844.2 |########################################
  2232521.2 |########################################
  2332198.1 |
  2431875.1 |
  2531552.1 |####################
  2631229.1 |####################
  2730906.0 |####################
  2830583.0 |
  2930260.0 |
  3029936.9 |
  3129613.9 |
  3229290.9 |####################
  3328967.9 |
  3428644.8 |########################################
  3528321.8 |####################
  3627998.8 |
  3727675.7 |
  3827352.7 |
  3927029.7 |########################################
  4026706.7 |
  (1 below, 1 above range)

index_part_sources (n=15, range 144290.8-286763.5 ns)
  144290.8 |####################
  151414.5 |####################
  158538.1 |####################
  165661.7 |
  172785.4 |
  179909.0 |
  187032.6 |
  194156.3 |
  201279.9 |
  208403.5 |####################
  215527.2 |########################################
  222650.8 |####################
  229774.4 |########################################
  236898.1 |
  244021.7 |####################
  251145.3 |####################
  258269.0 |
  265392.6 |####################
  272516.2 |
  279639.9 |
  (2 below, 1 above range)

index_warm_churned (n=15, range 24304537.0-54010908.1 ns)
  24304537.0 |####################
  25789855.6 |########################################
  27275174.1 |
  28760492.7 |
  30245811.2 |
  31731129.8 |##########
  33216448.4 |
  34701766.9 |
  36187085.5 |
  37672404.0 |##########
  39157722.6 |
  40643041.1 |##########
  42128359.7 |
  43613678.2 |
  45098996.8 |
  46584315.3 |
  48069633.9 |
  49554952.4 |##########
  51040271.0 |####################
  52525589.5 |
  (1 below, 2 above range)

index_warm_open (n=15, range 26692471.2-49287099.3 ns)
  26692471.2 |####################
  27822202.6 |####################
  28951934.0 |
  30081665.4 |
  31211396.8 |
  32341128.2 |
  33470859.6 |
  34600591.0 |##########
  35730322.4 |
  36860053.8 |
  37989785.2 |
  39119516.6 |##########
  40249248.0 |##########
  41378979.4 |########################################
  42508710.8 |
  43638442.3 |
  44768173.7 |
  45897905.1 |
  47027636.5 |##########
  48157367.9 |##########
  (1 below, 1 above range)

index_warm_rollover (n=15, range 26125044.9-34888347.3 ns)
  26125044.9 |########################################
  26563210.1 |####################
  27001375.2 |########################################
  27439540.3 |####################
  27877705.4 |
  28315870.5 |
  28754035.7 |
  29192200.8 |
  29630365.9 |
  30068531.0 |####################
  30506696.1 |########################################
  30944861.3 |
  31383026.4 |
  31821191.5 |########################################
  32259356.6 |
  32697521.7 |####################
  33135686.9 |
  33573852.0 |
  34012017.1 |
  34450182.2 |
  (1 below, 2 above range)

lint_open_bare (n=15, range 51094.0-396350.9 ns)
  51094.0 |########################################
  68356.8 |
  85619.7 |#############
  102882.5 |##########################
  120145.4 |#############
  137408.2 |
  154671.1 |
  171933.9 |
  189196.8 |
  206459.6 |
  223722.5 |
  240985.3 |
  258248.1 |
  275511.0 |########################################
  292773.8 |
  310036.7 |
  327299.5 |
  344562.4 |#############
  361825.2 |
  379088.1 |
  (2 below, 2 above range)

ref_check (n=15, range 469239486.7-611824609.6 ns)
  469239486.7 |
  476368742.9 |########################################
  483497999.0 |####################
  490627255.2 |####################
  497756511.3 |
  504885767.5 |
  512015023.6 |####################
  519144279.7 |####################
  526273535.9 |
  533402792.0 |
  540532048.2 |########################################
  547661304.3 |
  554790560.5 |########################################
  561919816.6 |####################
  569049072.8 |
  576178328.9 |####################
  583307585.1 |
  590436841.2 |####################
  597566097.3 |
  604695353.5 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 222900047.6-314478852.2 ns)
  222900047.6 |
  227478987.8 |
  232057928.1 |####################
  236636868.3 |########################################
  241215808.5 |
  245794748.8 |
  250373689.0 |####################
  254952629.2 |
  259531569.4 |####################
  264110509.7 |
  268689449.9 |####################
  273268390.1 |########################################
  277847330.4 |####################
  282426270.6 |####################
  287005210.8 |####################
  291584151.0 |
  296163091.3 |
  300742031.5 |####################
  305320971.7 |
  309899912.0 |
  (2 below, 1 above range)

registry_check (n=15, range 29679550.1-50097235.2 ns)
  29679550.1 |####################
  30700434.4 |
  31721318.6 |########################################
  32742202.9 |
  33763087.1 |
  34783971.4 |
  35804855.6 |
  36825739.9 |
  37846624.2 |
  38867508.4 |########################################
  39888392.7 |####################
  40909276.9 |####################
  41930161.2 |
  42951045.4 |
  43971929.7 |####################
  44992813.9 |
  46013698.2 |####################
  47034582.5 |########################################
  48055466.7 |####################
  49076351.0 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 24892527.3-37246001.1 ns)
  24892527.3 |########################################
  25510201.0 |#############
  26127874.7 |
  26745548.3 |
  27363222.0 |
  27980895.7 |#############
  28598569.4 |
  29216243.1 |#############
  29833916.8 |
  30451590.5 |##########################
  31069264.2 |
  31686937.9 |#############
  32304611.6 |
  32922285.3 |
  33539959.0 |#############
  34157632.7 |##########################
  34775306.4 |
  35392980.1 |
  36010653.7 |
  36628327.4 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=273.1% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=1539.1% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=21.7% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=157.9% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=29.7% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=23.6% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=230.2% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=618.5% of algo (FFI overhead may distort results)
- **index_cold**: bridge=96.5% of algo (FFI overhead may distort results)
- **index_open**: CV=25.0% (high variance, measurements may be unstable)
- **index_open**: bridge=2030.5% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=24.9% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=443.8% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=33.1% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1420.7% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=22.2% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=123.4% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=140.1% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=73.5% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 7.8x (possible bimodal distribution)
- **lint_open_bare**: bridge=75730.1% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=100.2% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=92.1% of algo (FFI overhead may distort results)
