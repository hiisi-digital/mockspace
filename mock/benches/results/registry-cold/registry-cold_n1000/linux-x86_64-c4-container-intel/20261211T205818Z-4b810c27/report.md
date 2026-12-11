# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### index_part_sources dominates: 21% faster than the next best (lint_open_bare)

index_part_sources (41.83 us) leads lint_open_bare (50.77 us) by 21%, a clear separation rather than a photo finish. CV 3.6%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### index_part_sources beats baseline by 100% (significant)

index_part_sources is -8.93 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 2965.4x slower than the field

ref_check (124.04 ms) is 2965.4x the fastest (41.83 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_open shows alternating (throttle bounce) (autocorr -0.67)

index_open's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 2965.4x the fastest

Fastest index_part_sources (41.83 us) to slowest ref_check (124.04 ms): 2965.4x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_config is inconsistent: worst-20% is 1.7x its best-20%

cold_part_config's best 20% of batches run at 245.65 us but its worst 20% at 425.87 us (1.7x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: index_part_sources** at 41828.0 ns median (-99.5% vs baseline)
- 14 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 2965.38x (fastest 41828.0 ns, slowest 124036086.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04ef641a9f80f |
| Counter frequency | 2300214458 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 3085506ns | 2948067ns | 2718136ns | 2975316ns | 3783445ns | -66.83% |
| cold_part_close | 235479ns | 224225ns | 189757ns | 226462ns | 308252ns | -97.47% |
| cold_part_config | 300916ns | 267443ns | 245813ns | 276642ns | 428840ns | -96.76% |
| cold_part_gather | 2598073ns | 2587511ns | 2555925ns | 2586136ns | 2676033ns | -72.07% |
| cold_part_parse | 2406220ns | 2413672ns | 2310306ns | 2408078ns | 2496563ns | -74.13% |
| cold_part_read | 82922ns | 78928ns | 71967ns | 79609ns | 103817ns | -99.11% |
| cold_part_view | 731435ns | 716185ns | 696424ns | 725842ns | 783225ns | -92.14% |
| index_cold | 9458444ns | 9356118ns | 9067340ns | 9413598ns | 9984085ns | +1.69% |
| index_open | 584850ns | 608547ns | 459799ns | 585659ns | 707470ns | -93.71% |
| index_part_sources | 43472ns | 42045ns | 40576ns | 42371ns | 49672ns | -99.53% |
| index_warm_churned | 8097398ns | 7892454ns | 7471639ns | 7914898ns | 9270656ns | -12.95% |
| index_warm_open | 6834929ns | 6814922ns | 6717576ns | 6814457ns | 7013700ns | -26.52% |
| index_warm_rollover | 7778845ns | 7438792ns | 7174745ns | 7635118ns | 8814127ns | -16.37% |
| lint_open_bare | 55938ns | 53580ns | 44547ns | 54079ns | 72904ns | -99.40% |
| ref_check | 126788554ns | 124039834ns | 109600130ns | 125034409ns | 149239410ns | +1263.09% |
| ref_index_warm | 45600773ns | 45433364ns | 41585296ns | 45096124ns | 51130198ns | +390.25% |
| registry_check | 9301560ns | 8970266ns | 8803390ns | 9233402ns | 10004205ns | base |
| registry_index_warm | 8031550ns | 7860871ns | 6987608ns | 7822690ns | 9702073ns | -13.65% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 3080842ns | 2715974ns | 3776395ns | -66.86% | 0.000 |
| cold_part_close | 229871ns | 187937ns | 294172ns | -97.53% | 0.004 |
| cold_part_config | 299009ns | 245646ns | 425868ns | -96.78% | 0.003 |
| cold_part_gather | 2595506ns | 2552797ns | 2672214ns | -72.08% | 0.000 |
| cold_part_parse | 2403683ns | 2309380ns | 2493680ns | -74.15% | 0.000 |
| cold_part_read | 81331ns | 71775ns | 98272ns | -99.13% | 0.012 |
| cold_part_view | 728186ns | 692293ns | 780588ns | -92.17% | 0.001 |
| index_cold | 9455618ns | 9065043ns | 9980898ns | +1.70% | 0.000 |
| index_open | 580949ns | 456201ns | 702685ns | -93.75% | 0.002 |
| index_part_sources | 42262ns | 40403ns | 44411ns | -99.55% | 0.024 |
| index_warm_churned | 8093545ns | 7468424ns | 9266320ns | -12.95% | 0.000 |
| index_warm_open | 6832596ns | 6715646ns | 7010357ns | -26.51% | 0.000 |
| index_warm_rollover | 7776087ns | 7172265ns | 8811439ns | -16.36% | 0.000 |
| lint_open_bare | 53076ns | 42304ns | 69610ns | -99.43% | 0.019 |
| ref_check | 126783907ns | 109595717ns | 149233751ns | +1263.62% | 0.000 |
| ref_index_warm | 45597463ns | 41581808ns | 51126638ns | +390.42% | 0.000 |
| registry_check | 9297579ns | 8801587ns | 9997029ns | base | 0.000 |
| registry_index_warm | 8028514ns | 6985187ns | 9698936ns | -13.65% | 0.000 |

## Performance model

- Peak throughput: **0.025 Gops/s** (index_part_sources; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 1.4% |
| cold_part_close | 0.005 | 18.4% |
| cold_part_config | 0.004 | 15.3% |
| cold_part_gather | 0.000 | 1.6% |
| cold_part_parse | 0.000 | 1.7% |
| cold_part_read | 0.013 | 51.4% |
| cold_part_view | 0.001 | 5.7% |
| index_cold | 0.000 | 0.4% |
| index_open | 0.002 | 6.7% |
| index_part_sources | 0.024 | 96.6% |
| index_warm_churned | 0.000 | 0.5% |
| index_warm_open | 0.000 | 0.6% |
| index_warm_rollover | 0.000 | 0.5% |
| lint_open_bare | 0.020 | 79.6% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.5% |
| registry_index_warm | 0.000 | 0.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 3085506ns | 3085506ns | -66.83% |
| cold_part_close | 235479ns | 235479ns | -97.47% |
| cold_part_config | 300916ns | 300916ns | -96.76% |
| cold_part_gather | 2598073ns | 2598073ns | -72.07% |
| cold_part_parse | 2406220ns | 2406220ns | -74.13% |
| cold_part_read | 82922ns | 82922ns | -99.11% |
| cold_part_view | 731435ns | 731435ns | -92.14% |
| index_cold | 9458444ns | 9458444ns | +1.69% |
| index_open | 584850ns | 584850ns | -93.71% |
| index_part_sources | 43472ns | 43472ns | -99.53% |
| index_warm_churned | 8097398ns | 8097398ns | -12.95% |
| index_warm_open | 6834929ns | 6834929ns | -26.52% |
| index_warm_rollover | 7778845ns | 7778845ns | -16.37% |
| lint_open_bare | 55938ns | 55938ns | -99.40% |
| ref_check | 126788554ns | 126788554ns | +1263.09% |
| ref_index_warm | 45600773ns | 45600773ns | +390.25% |
| registry_check | 9301560ns | 9301560ns | base |
| registry_index_warm | 8031550ns | 8031550ns | -13.65% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 8968962ns | base | --- | [8880110, 9900128] | --- | --- | --- | --- |
| cold_part_check | 2945918ns | -5987473.8ns (-66.8%) | [-6463461, -5906159]ns | [2736686, 3062802] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 219548ns | -8762132.1ns (-97.7%) | [-9529832, -8621826]ns | [206829, 235609] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 263844ns | -8726641.4ns (-97.3%) | [-9404472, -8620997]ns | [258770, 286668] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 2586005ns | -6392206.7ns (-71.3%) | [-7091443, -6326327]ns | [2584520, 2586226] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 2411667ns | -6654457.4ns (-74.2%) | [-7359169, -6582858]ns | [2324073, 2461497] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 78572ns | -8897949.1ns (-99.2%) | [-9684736, -8832849]ns | [74082, 79979] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 714971ns | -8280879.1ns (-92.3%) | [-8952416, -8174177]ns | [705910, 761834] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 9354264ns | no significant difference | [-301726, +598536]ns | [9287791, 9581984] | no | 0.6072 | 0.6072 | 0 |
| index_open | 604118ns | -8479967.4ns (-94.5%) | [-9051873, -8442233]ns | [484149, 630798] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 41828ns | -8928284.6ns (-99.5%) | [-9613206, -8866159]ns | [40772, 42784] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 7889665ns | -1334348.2ns (-14.9%) | [-1555352, -1045285]ns | [7572583, 8278644] | YES | 0.0011 | 0.0010 | 0 |
| index_warm_open | 6813156ns | -2244918.4ns (-25.0%) | [-3018654, -1935380]ns | [6738402, 6924865] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 7436362ns | -1621690.3ns (-18.1%) | [-1867660, -1576838]ns | [7243619, 8240460] | YES | 0.0011 | 0.0010 | 0 |
| lint_open_bare | 50774ns | -8915802.3ns (-99.4%) | [-9615334, -8855970]ns | [48836, 57615] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 124036086ns | +114053247.8ns (+1271.6%) | [+103063695, +132284734]ns | [119370687, 128961298] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 45429709ns | +36060835.5ns (+402.1%) | [+33740188, +39087906]ns | [41954068, 47968017] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 7857254ns | -1734202.7ns (-19.3%) | [-1998996, -620331]ns | [7002428, 8321124] | YES | 0.0078 | 0.0074 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 9900128ns | -70.4% | -97.8% | -97.4% | -73.9% | -75.1% | -99.2% | -92.3% | -5.5% | -93.7% | -99.6% | -16.4% | -31.9% | -16.8% | -99.4% | +1105.7% | +361.8% | -20.0% |
| 1 | 2 | 8962618ns | -65.8% | -97.7% | -96.8% | -71.2% | -74.1% | -99.2% | -92.0% | +6.9% | -94.6% | -99.5% | -15.5% | -24.0% | -19.2% | -99.5% | +1338.9% | +368.1% | -21.9% |
| 1 | 3 | 8880110ns | -69.2% | -97.3% | -97.0% | -70.9% | -72.6% | -99.1% | -92.1% | +4.6% | -92.9% | -99.5% | -8.6% | -22.0% | -16.3% | -99.4% | +1347.0% | +440.2% | -6.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.433 | moderate- |
| cold_part_close | -0.524 | HIGH- (thermal bounce) |
| cold_part_config | -0.647 | HIGH- (thermal bounce) |
| cold_part_gather | -0.657 | HIGH- (thermal bounce) |
| cold_part_parse | -0.642 | HIGH- (thermal bounce) |
| cold_part_read | -0.223 | moderate- |
| cold_part_view | -0.088 | ok |
| index_cold | -0.636 | HIGH- (thermal bounce) |
| index_open | -0.667 | HIGH- (thermal bounce) |
| index_part_sources | -0.548 | HIGH- (thermal bounce) |
| index_warm_churned | -0.635 | HIGH- (thermal bounce) |
| index_warm_open | -0.009 | ok |
| index_warm_rollover | -0.281 | moderate- |
| lint_open_bare | -0.300 | moderate- |
| ref_check | -0.192 | ok |
| ref_index_warm | -0.575 | HIGH- (thermal bounce) |
| registry_check | -0.127 | ok |
| registry_index_warm | -0.609 | HIGH- (thermal bounce) |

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
- **index_part_sources**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 8543987.0ns | 3080841.6ns | 277.3% | HIGH |
| cold_part_close | 6256060.4ns | 229871.0ns | 2721.6% | HIGH |
| cold_part_config | 54930.3ns | 299008.9ns | 18.4% | HIGH |
| cold_part_gather | 3472702.5ns | 2595505.9ns | 133.8% | HIGH |
| cold_part_parse | 641148.4ns | 2403682.9ns | 26.7% | HIGH |
| cold_part_read | 268826.1ns | 81330.8ns | 330.5% | HIGH |
| cold_part_view | 6308249.8ns | 728186.0ns | 866.3% | HIGH |
| index_cold | 9163190.7ns | 9455617.5ns | 96.9% | HIGH |
| index_open | 14913369.9ns | 580948.6ns | 2567.1% | HIGH |
| index_part_sources | 262656.1ns | 42262.3ns | 621.5% | HIGH |
| index_warm_churned | 101275407.1ns | 8093545.0ns | 1251.3% | HIGH |
| index_warm_open | 8650152.3ns | 6832596.4ns | 126.6% | HIGH |
| index_warm_rollover | 10998676.2ns | 7776086.6ns | 141.4% | HIGH |
| lint_open_bare | 15792543.7ns | 53075.7ns | 29754.8% | HIGH |
| ref_check | 1584.5ns | 126783906.8ns | 0.0% |  |
| ref_index_warm | 45779365.1ns | 45597462.8ns | 100.4% | HIGH |
| registry_check | 1083.0ns | 9297578.7ns | 0.0% |  |
| registry_index_warm | 8255470.1ns | 8028513.8ns | 102.8% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 2715974.2-3776394.6 ns)
  2715974.2 |##########################
  2768995.2 |
  2822016.2 |
  2875037.2 |##########################
  2928058.3 |########################################
  2981079.3 |##########################
  3034100.3 |########################################
  3087121.3 |
  3140142.4 |
  3193163.4 |
  3246184.4 |
  3299205.4 |
  3352226.4 |
  3405247.5 |
  3458268.5 |
  3511289.5 |
  3564310.5 |
  3617331.6 |
  3670352.6 |
  3723373.6 |
  (1 below, 2 above range)

cold_part_close (n=15, range 187937.1-294172.4 ns)
  187937.1 |
  193248.8 |#############
  198560.6 |#############
  203872.4 |#############
  209184.1 |
  214495.9 |########################################
  219807.7 |#############
  225119.4 |#############
  230431.2 |#############
  235743.0 |
  241054.7 |
  246366.5 |
  251678.3 |#############
  256990.0 |
  262301.8 |#############
  267613.6 |
  272925.3 |#############
  278237.1 |
  283548.9 |
  288860.6 |
  (2 below, 1 above range)

cold_part_config (n=15, range 245645.6-425867.8 ns)
  245645.6 |########################################
  254656.7 |########################################
  263667.9 |########################################
  272679.0 |####################
  281690.1 |####################
  290701.2 |####################
  299712.3 |
  308723.4 |####################
  317734.5 |
  326745.6 |
  335756.7 |####################
  344767.8 |
  353779.0 |
  362790.1 |
  371801.2 |
  380812.3 |
  389823.4 |
  398834.5 |
  407845.6 |
  416856.7 |
  (2 below, 2 above range)

cold_part_gather (n=15, range 2552797.0-2672213.7 ns)
  2552797.0 |##########################
  2558767.8 |##########################
  2564738.7 |#############
  2570709.5 |
  2576680.3 |
  2582651.2 |########################################
  2588622.0 |
  2594592.8 |##########################
  2600563.7 |
  2606534.5 |#############
  2612505.3 |#############
  2618476.2 |
  2624447.0 |
  2630417.9 |
  2636388.7 |
  2642359.5 |
  2648330.4 |
  2654301.2 |
  2660272.0 |
  2666242.9 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 2309380.5-2493679.9 ns)
  2309380.5 |
  2318595.4 |####################
  2327810.4 |####################
  2337025.4 |
  2346240.4 |####################
  2355455.3 |
  2364670.3 |
  2373885.3 |
  2383100.3 |
  2392315.2 |####################
  2401530.2 |####################
  2410745.2 |########################################
  2419960.1 |
  2429175.1 |########################################
  2438390.1 |
  2447605.1 |
  2456820.0 |####################
  2466035.0 |####################
  2475250.0 |####################
  2484465.0 |
  (2 below, 1 above range)

cold_part_read (n=15, range 71775.0-98272.1 ns)
  71775.0 |##########################
  73099.9 |########################################
  74424.7 |#############
  75749.6 |
  77074.4 |
  78399.3 |##########################
  79724.1 |#############
  81049.0 |
  82373.9 |
  83698.7 |
  85023.6 |
  86348.4 |#############
  87673.3 |#############
  88998.1 |
  90323.0 |
  91647.9 |#############
  92972.7 |
  94297.6 |
  95622.4 |
  96947.3 |
  (1 below, 2 above range)

cold_part_view (n=15, range 692292.8-780588.4 ns)
  692292.8 |
  696707.6 |####################
  701122.4 |########################################
  705537.1 |########################################
  709951.9 |
  714366.7 |####################
  718781.5 |########################################
  723196.2 |
  727611.0 |
  732025.8 |
  736440.6 |
  740855.4 |
  745270.1 |
  749684.9 |
  754099.7 |
  758514.5 |####################
  762929.3 |####################
  767344.0 |####################
  771758.8 |
  776173.6 |
  (2 below, 2 above range)

index_cold (n=15, range 9065042.9-9980897.8 ns)
  9065042.9 |####################
  9110835.6 |####################
  9156628.4 |####################
  9202421.1 |
  9248213.9 |########################################
  9294006.6 |####################
  9339799.4 |####################
  9385592.1 |
  9431384.9 |####################
  9477177.6 |
  9522970.3 |####################
  9568763.1 |####################
  9614555.8 |
  9660348.6 |########################################
  9706141.3 |
  9751934.1 |
  9797726.8 |####################
  9843519.6 |
  9889312.3 |
  9935105.1 |
  (1 below, 1 above range)

index_open (n=15, range 456201.4-702685.0 ns)
  456201.4 |
  468525.6 |
  480849.8 |########################################
  493173.9 |####################
  505498.1 |
  517822.3 |
  530146.5 |
  542470.7 |####################
  554794.9 |
  567119.0 |
  579443.2 |
  591767.4 |####################
  604091.6 |########################################
  616415.8 |####################
  628739.9 |########################################
  641064.1 |
  653388.3 |
  665712.5 |
  678036.7 |
  690360.9 |########################################
  (2 below, 1 above range)

index_part_sources (n=15, range 40402.7-44411.4 ns)
  40402.7 |
  40603.2 |########################################
  40803.6 |####################
  41004.0 |####################
  41204.5 |
  41404.9 |####################
  41605.3 |####################
  41805.8 |########################################
  42006.2 |
  42206.6 |
  42407.1 |
  42607.5 |####################
  42807.9 |
  43008.4 |
  43208.8 |####################
  43409.2 |
  43609.7 |
  43810.1 |
  44010.5 |####################
  44211.0 |########################################
  (1 below, 1 above range)

index_warm_churned (n=15, range 7468424.3-9266320.4 ns)
  7468424.3 |##########
  7558319.1 |########################################
  7648213.9 |##########
  7738108.7 |
  7828003.5 |##########
  7917898.3 |
  8007793.1 |
  8097687.9 |##########
  8187582.7 |####################
  8277477.5 |##########
  8367372.3 |
  8457267.1 |
  8547161.9 |
  8637056.8 |
  8726951.6 |
  8816846.4 |
  8906741.2 |##########
  8996636.0 |
  9086530.8 |
  9176425.6 |
  (1 below, 2 above range)

index_warm_open (n=15, range 6715645.9-7010357.4 ns)
  6715645.9 |########################################
  6730381.5 |########################################
  6745117.0 |
  6759852.6 |####################
  6774588.2 |
  6789323.8 |####################
  6804059.3 |########################################
  6818794.9 |####################
  6833530.5 |
  6848266.1 |
  6863001.6 |
  6877737.2 |
  6892472.8 |####################
  6907208.4 |####################
  6921943.9 |####################
  6936679.5 |####################
  6951415.1 |
  6966150.6 |
  6980886.2 |
  6995621.8 |
  (1 below, 1 above range)

index_warm_rollover (n=15, range 7172265.4-8811439.3 ns)
  7172265.4 |########################################
  7254224.1 |########################################
  7336182.8 |########################################
  7418141.5 |####################
  7500100.2 |####################
  7582058.9 |
  7664017.6 |
  7745976.3 |
  7827935.0 |
  7909893.7 |
  7991852.3 |####################
  8073811.0 |####################
  8155769.7 |
  8237728.4 |########################################
  8319687.1 |
  8401645.8 |
  8483604.5 |
  8565563.2 |####################
  8647521.9 |
  8729480.6 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 42303.7-69610.3 ns)
  42303.7 |
  43669.1 |####################
  45034.4 |
  46399.7 |####################
  47765.1 |####################
  49130.4 |########################################
  50495.7 |########################################
  51861.0 |####################
  53226.4 |####################
  54591.7 |
  55957.0 |
  57322.4 |####################
  58687.7 |
  60053.0 |
  61418.4 |
  62783.7 |
  64149.0 |
  65514.3 |
  66879.7 |####################
  68245.0 |
  (2 below, 2 above range)

ref_check (n=15, range 109595717.2-149233750.7 ns)
  109595717.2 |########################################
  111577618.8 |####################
  113559520.5 |
  115541422.2 |####################
  117523323.9 |########################################
  119505225.6 |
  121487127.2 |
  123469028.9 |####################
  125450930.6 |
  127432832.3 |########################################
  129414733.9 |
  131396635.6 |
  133378537.3 |####################
  135360439.0 |
  137342340.6 |
  139324242.3 |####################
  141306144.0 |
  143288045.7 |####################
  145269947.3 |
  147251849.0 |####################
  (1 below, 1 above range)

ref_index_warm (n=15, range 41581808.5-51126637.9 ns)
  41581808.5 |########################################
  42059050.0 |
  42536291.4 |#############
  43013532.9 |#############
  43490774.4 |
  43968015.9 |#############
  44445257.3 |
  44922498.8 |
  45399740.3 |##########################
  45876981.7 |
  46354223.2 |
  46831464.7 |#############
  47308706.1 |#############
  47785947.6 |#############
  48263189.1 |
  48740430.5 |
  49217672.0 |##########################
  49694913.5 |
  50172155.0 |
  50649396.4 |
  (1 below, 1 above range)

registry_check (n=15, range 8801587.0-9997028.9 ns)
  8801587.0 |
  8861359.1 |########################################
  8921131.2 |########################################
  8980903.3 |
  9040675.4 |
  9100447.5 |
  9160219.6 |
  9219991.7 |
  9279763.8 |
  9339535.9 |#############
  9399307.9 |
  9459080.0 |
  9518852.1 |
  9578624.2 |#############
  9638396.3 |#############
  9698168.4 |#############
  9757940.5 |
  9817712.6 |
  9877484.7 |#############
  9937256.8 |#############
  (2 below, 1 above range)

registry_index_warm (n=15, range 6985186.6-9698936.4 ns)
  6985186.6 |#############
  7120874.1 |#############
  7256561.6 |#############
  7392249.0 |
  7527936.5 |
  7663624.0 |#############
  7799311.5 |########################################
  7934999.0 |#############
  8070686.5 |
  8206374.0 |########################################
  8342061.5 |
  8477749.0 |
  8613436.5 |
  8749124.0 |
  8884811.5 |
  9020499.0 |
  9156186.5 |
  9291874.0 |
  9427561.4 |#############
  9563248.9 |
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=271.9% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=2783.7% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=24.4% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=17.5% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=132.2% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=27.1% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=340.3% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=865.3% of algo (FFI overhead may distort results)
- **index_cold**: bridge=98.6% of algo (FFI overhead may distort results)
- **index_open**: bridge=2511.6% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=613.5% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1269.0% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=125.5% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=143.2% of algo (FFI overhead may distort results)
- **lint_open_bare**: bridge=30155.4% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=99.4% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=99.5% of algo (FFI overhead may distort results)
