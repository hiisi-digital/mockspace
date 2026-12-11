# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 22% faster than the next best (index_part_sources)

lint_open_bare (53.49 us) leads index_part_sources (65.27 us) by 22%, a clear separation rather than a photo finish. CV 63.0%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### index_part_sources beats baseline by 99% (significant)

index_part_sources is -10.30 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 2593.2x slower than the field

ref_check (138.72 ms) is 2593.2x the fastest (53.49 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_parse shows alternating (throttle bounce) (autocorr -0.67)

cold_part_parse's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 2593.2x the fastest

Fastest lint_open_bare (53.49 us) to slowest ref_check (138.72 ms): 2593.2x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_parse is inconsistent: worst-20% is 11.9x its best-20%

cold_part_parse's best 20% of batches run at 3.07 ms but its worst 20% at 36.57 ms (11.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 53493.3 ns median (-99.5% vs baseline)
- 12 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 2593.18x (fastest 53493.3 ns, slowest 138717543.5 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04934c135f409 |
| Counter frequency | 2300229154 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 3551212ns | 3071253ns | 2714874ns | 3238888ns | 5324526ns | -66.00% |
| cold_part_close | 322224ns | 253761ns | 197726ns | 296506ns | 523874ns | -96.92% |
| cold_part_config | 288123ns | 287481ns | 242596ns | 284265ns | 345224ns | -97.24% |
| cold_part_gather | 3040404ns | 2761303ns | 2596726ns | 2909681ns | 3876254ns | -70.89% |
| cold_part_parse | 11356292ns | 3516411ns | 3069366ns | 5710577ns | 36580366ns | +8.72% |
| cold_part_read | 90272ns | 86790ns | 75824ns | 86760ns | 115257ns | -99.14% |
| cold_part_view | 1097351ns | 1169759ns | 721831ns | 1122358ns | 1397849ns | -89.49% |
| index_cold | 12046844ns | 12138517ns | 9374704ns | 11527763ns | 16276226ns | +15.33% |
| index_open | 575423ns | 587632ns | 402268ns | 577413ns | 742608ns | -94.49% |
| index_part_sources | 62281ns | 65604ns | 41503ns | 62703ns | 81792ns | -99.40% |
| index_warm_churned | 10016431ns | 8274264ns | 7485838ns | 8281014ns | 17753275ns | -4.11% |
| index_warm_open | 7942333ns | 6919435ns | 6700183ns | 7408938ns | 10784665ns | -23.96% |
| index_warm_rollover | 7782144ns | 7631148ns | 7409727ns | 7684985ns | 8446040ns | -25.50% |
| lint_open_bare | 74028ns | 56190ns | 46050ns | 62900ns | 135388ns | -99.29% |
| ref_check | 137447483ns | 138721456ns | 116222931ns | 137179089ns | 159477218ns | +1215.86% |
| ref_index_warm | 58171003ns | 52624978ns | 47678762ns | 55038837ns | 78059743ns | +456.90% |
| registry_check | 10445452ns | 10370655ns | 9221535ns | 10287484ns | 12143271ns | base |
| registry_index_warm | 19864564ns | 8218892ns | 7263500ns | 9067850ns | 64855773ns | +90.17% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 3546232ns | 2711682ns | 5320312ns | -66.03% | 0.000 |
| cold_part_close | 316001ns | 194777ns | 517492ns | -96.97% | 0.003 |
| cold_part_config | 286432ns | 242284ns | 343290ns | -97.26% | 0.003 |
| cold_part_gather | 3033581ns | 2594119ns | 3870115ns | -70.94% | 0.000 |
| cold_part_parse | 11351190ns | 3066706ns | 36571412ns | +8.74% | 0.000 |
| cold_part_read | 88448ns | 75587ns | 111515ns | -99.15% | 0.011 |
| cold_part_view | 1092072ns | 715651ns | 1394141ns | -89.54% | 0.001 |
| index_cold | 12040623ns | 9371127ns | 16271865ns | +15.34% | 0.000 |
| index_open | 572120ns | 399262ns | 739836ns | -94.52% | 0.002 |
| index_part_sources | 60416ns | 41322ns | 75497ns | -99.42% | 0.017 |
| index_warm_churned | 10012202ns | 7482304ns | 17748147ns | -4.09% | 0.000 |
| index_warm_open | 7938755ns | 6698142ns | 10779608ns | -23.95% | 0.000 |
| index_warm_rollover | 7779129ns | 7406761ns | 8443090ns | -25.48% | 0.000 |
| lint_open_bare | 70748ns | 43684ns | 131521ns | -99.32% | 0.014 |
| ref_check | 137442873ns | 116215503ns | 159471359ns | +1216.61% | 0.000 |
| ref_index_warm | 58166591ns | 47675156ns | 78054410ns | +457.20% | 0.000 |
| registry_check | 10439124ns | 9218657ns | 12133380ns | base | 0.000 |
| registry_index_warm | 19860777ns | 7260532ns | 64851423ns | +90.25% | 0.000 |

## Performance model

- Peak throughput: **0.024 Gops/s** (index_part_sources; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 1.3% |
| cold_part_close | 0.004 | 16.5% |
| cold_part_config | 0.003 | 14.4% |
| cold_part_gather | 0.000 | 1.5% |
| cold_part_parse | 0.000 | 1.2% |
| cold_part_read | 0.012 | 47.9% |
| cold_part_view | 0.001 | 3.5% |
| index_cold | 0.000 | 0.3% |
| index_open | 0.002 | 7.1% |
| index_part_sources | 0.015 | 63.3% |
| index_warm_churned | 0.000 | 0.5% |
| index_warm_open | 0.000 | 0.6% |
| index_warm_rollover | 0.000 | 0.5% |
| lint_open_bare | 0.019 | 77.2% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.4% |
| registry_index_warm | 0.000 | 0.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 3551212ns | 3551212ns | -66.00% |
| cold_part_close | 322224ns | 322224ns | -96.92% |
| cold_part_config | 288123ns | 288123ns | -97.24% |
| cold_part_gather | 3040404ns | 3040404ns | -70.89% |
| cold_part_parse | 11356292ns | 11356292ns | +8.72% |
| cold_part_read | 90272ns | 90272ns | -99.14% |
| cold_part_view | 1097351ns | 1097351ns | -89.49% |
| index_cold | 12046844ns | 12046844ns | +15.33% |
| index_open | 575423ns | 575423ns | -94.49% |
| index_part_sources | 62281ns | 62281ns | -99.40% |
| index_warm_churned | 10016431ns | 10016431ns | -4.11% |
| index_warm_open | 7942333ns | 7942333ns | -23.96% |
| index_warm_rollover | 7782144ns | 7782144ns | -25.50% |
| lint_open_bare | 74028ns | 74028ns | -99.29% |
| ref_check | 137447483ns | 137447483ns | +1215.86% |
| ref_index_warm | 58171003ns | 58171003ns | +456.90% |
| registry_check | 10445452ns | 10445452ns | base |
| registry_index_warm | 19864564ns | 19864564ns | +90.17% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 10366586ns | base | --- | [9492894, 11674293] | --- | --- | --- | --- |
| cold_part_check | 3067553ns | -6598963.7ns (-63.7%) | [-7759661, -5474842]ns | [2925418, 5278710] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 250444ns | -9885801.2ns (-95.4%) | [-10520102, -9288298]ns | [230366, 480785] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 287319ns | -10077303.5ns (-97.2%) | [-10428449, -9257840]ns | [264895, 324326] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 2755887ns | -7302983.5ns (-70.4%) | [-8052529, -6464263]ns | [2665477, 3862124] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 3512000ns | -6074345.1ns (-58.6%) | [-7057435, -5752660]ns | [3366883, 27868349] | YES (adj: no) | 0.1343 | 0.1185 | 0 |
| cold_part_read | 86202ns | -10283376.0ns (-99.2%) | [-10895031, -9473656]ns | [80956, 93312] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 1166905ns | -9216596.4ns (-88.9%) | [-9781321, -8516095]ns | [741344, 1391803] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 12133171ns | no significant difference | [-152302, +2715397]ns | [9390888, 13063408] | no | 0.3018 | 0.3018 | 0 |
| index_open | 583560ns | -9783026.3ns (-94.4%) | [-10036071, -9011624]ns | [506317, 653710] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 65266ns | -10300530.6ns (-99.4%) | [-10710731, -9501993]ns | [42449, 69543] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 8269577ns | -1901038.4ns (-18.3%) | [-2873891, -1160380]ns | [7931310, 8899500] | YES | 0.0090 | 0.0074 | 0 |
| index_warm_open | 6916891ns | -2814299.7ns (-27.1%) | [-3490849, -2157435]ns | [6764552, 8876270] | YES | 0.0013 | 0.0010 | 0 |
| index_warm_rollover | 7626206ns | -2677309.7ns (-25.8%) | [-3355027, -2015337]ns | [7437974, 8421896] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 53493ns | -10271683.2ns (-99.1%) | [-10646569, -9494908]ns | [44031, 114329] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 138717544ns | +128818294.6ns (+1242.6%) | [+111785865, +143415189]ns | [123261625, 153781775] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 52620744ns | +43194003.7ns (+416.7%) | [+39660911, +52098555]ns | [49844942, 65763473] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 8215155ns | no significant difference | [-2347549, +3912056]ns | [7310699, 22655086] | no | 0.3018 | 0.3018 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 10437541ns | -49.4% | -95.4% | -97.2% | -73.6% | -64.4% | -99.2% | -88.8% | +25.2% | -94.3% | -99.3% | -18.2% | -34.7% | -26.9% | -98.9% | +1373.4% | +377.6% | -21.3% |
| 1 | 2 | 11674293ns | -73.7% | -98.0% | -97.7% | -77.2% | +138.7% | -99.2% | -88.1% | +10.6% | -95.7% | -99.4% | -23.8% | -24.0% | -27.9% | -99.5% | +967.8% | +463.3% | +94.1% |
| 1 | 3 | 9492894ns | -69.2% | -97.4% | -96.6% | -59.3% | -64.5% | -99.1% | -92.2% | -1.1% | -93.1% | -99.6% | -16.5% | -28.7% | -21.6% | -99.5% | +1198.5% | +450.6% | -23.0% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.137 | ok |
| cold_part_close | -0.196 | ok |
| cold_part_config | -0.437 | moderate- |
| cold_part_gather | -0.207 | moderate- |
| cold_part_parse | -0.667 | HIGH- (thermal bounce) |
| cold_part_read | -0.647 | HIGH- (thermal bounce) |
| cold_part_view | -0.390 | moderate- |
| index_cold | -0.146 | ok |
| index_open | -0.550 | HIGH- (thermal bounce) |
| index_part_sources | -0.158 | ok |
| index_warm_churned | -0.412 | moderate- |
| index_warm_open | -0.666 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.645 | HIGH- (thermal bounce) |
| lint_open_bare | -0.101 | ok |
| ref_check | -0.144 | ok |
| ref_index_warm | -0.653 | HIGH- (thermal bounce) |
| registry_check | -0.542 | HIGH- (thermal bounce) |
| registry_index_warm | -0.665 | HIGH- (thermal bounce) |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 2/3, lost 1/3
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
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 9346104.4ns | 3546232.3ns | 263.6% | HIGH |
| cold_part_close | 7461258.6ns | 316001.5ns | 2361.1% | HIGH |
| cold_part_config | 51360.1ns | 286432.4ns | 17.9% | HIGH |
| cold_part_gather | 4120759.0ns | 3033580.7ns | 135.8% | HIGH |
| cold_part_parse | 5139272.9ns | 11351190.2ns | 45.3% | HIGH |
| cold_part_read | 287843.4ns | 88447.6ns | 325.4% | HIGH |
| cold_part_view | 8762108.0ns | 1092072.1ns | 802.3% | HIGH |
| index_cold | 11223722.7ns | 12040622.7ns | 93.2% | HIGH |
| index_open | 17620854.3ns | 572119.8ns | 3079.9% | HIGH |
| index_part_sources | 352103.7ns | 60416.0ns | 582.8% | HIGH |
| index_warm_churned | 154803443.5ns | 10012201.9ns | 1546.1% | HIGH |
| index_warm_open | 9444900.4ns | 7938754.6ns | 119.0% | HIGH |
| index_warm_rollover | 11796465.1ns | 7779129.1ns | 151.6% | HIGH |
| lint_open_bare | 20688126.1ns | 70748.5ns | 29241.8% | HIGH |
| ref_check | 1471.8ns | 137442872.7ns | 0.0% |  |
| ref_index_warm | 57371345.7ns | 58166590.5ns | 98.6% | HIGH |
| registry_check | 1529.1ns | 10439123.8ns | 0.0% |  |
| registry_index_warm | 23901787.0ns | 19860777.1ns | 120.3% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 2711681.7-5320311.9 ns)
  2711681.7 |##########
  2842113.2 |########################################
  2972544.7 |##############################
  3102976.3 |##########
  3233407.8 |
  3363839.3 |
  3494270.8 |
  3624702.3 |
  3755133.8 |
  3885565.3 |
  4015996.8 |
  4146428.3 |
  4276859.8 |
  4407291.3 |
  4537722.8 |
  4668154.3 |
  4798585.8 |
  4929017.3 |##########
  5059448.9 |
  5189880.4 |####################
  (2 below, 1 above range)

cold_part_close (n=15, range 194776.6-517492.4 ns)
  194776.6 |########################################
  210912.4 |####################
  227048.2 |########################################
  243184.0 |########################################
  259319.8 |########################################
  275455.6 |
  291591.4 |
  307727.2 |
  323863.0 |
  339998.7 |
  356134.5 |
  372270.3 |
  388406.1 |
  404541.9 |
  420677.7 |####################
  436813.5 |
  452949.3 |####################
  469085.1 |####################
  485220.9 |
  501356.6 |
  (1 below, 2 above range)

cold_part_config (n=15, range 242284.4-343290.2 ns)
  242284.4 |########################################
  247334.7 |####################
  252385.0 |
  257435.3 |
  262485.6 |####################
  267535.8 |########################################
  272586.1 |
  277636.4 |
  282686.7 |####################
  287737.0 |########################################
  292787.3 |####################
  297837.6 |
  302887.9 |
  307938.1 |
  312988.4 |
  318038.7 |
  323089.0 |####################
  328139.3 |
  333189.6 |
  338239.9 |########################################
  (1 below, 1 above range)

cold_part_gather (n=15, range 2594118.6-3870115.0 ns)
  2594118.6 |##########################
  2657918.4 |########################################
  2721718.2 |########################################
  2785518.1 |
  2849317.9 |#############
  2913117.7 |
  2976917.5 |#############
  3040717.4 |
  3104517.2 |
  3168317.0 |
  3232116.8 |
  3295916.6 |
  3359716.5 |
  3423516.3 |
  3487316.1 |
  3551115.9 |
  3614915.7 |
  3678715.6 |
  3742515.4 |
  3806315.2 |########################################
  (1 below, 1 above range)

cold_part_parse (n=15, range 3066705.8-36571411.5 ns)
  3066705.8 |########################################
  4741941.1 |
  6417176.4 |
  8092411.7 |
  9767646.9 |
  11442882.2 |
  13118117.5 |
  14793352.8 |
  16468588.1 |
  18143823.4 |
  19819058.6 |
  21494293.9 |####
  23169529.2 |
  24844764.5 |
  26519999.8 |####
  28195235.1 |
  29870470.4 |
  31545705.6 |
  33220940.9 |
  34896176.2 |
  (1 below, 2 above range)

cold_part_read (n=15, range 75587.1-111515.1 ns)
  75587.1 |
  77383.5 |#############
  79179.9 |#############
  80976.3 |##########################
  82772.7 |#############
  84569.1 |#############
  86365.5 |########################################
  88161.9 |#############
  89958.3 |
  91754.7 |#############
  93551.1 |
  95347.5 |
  97143.9 |
  98940.3 |
  100736.7 |
  102533.1 |
  104329.5 |
  106125.9 |
  107922.3 |
  109718.7 |
  (2 below, 2 above range)

cold_part_view (n=15, range 715651.4-1394140.9 ns)
  715651.4 |##########################
  749575.9 |##########################
  783500.4 |
  817424.9 |
  851349.3 |
  885273.8 |
  919198.3 |
  953122.8 |
  987047.2 |
  1020971.7 |
  1054896.2 |
  1088820.7 |
  1122745.1 |#############
  1156669.6 |##########################
  1190594.1 |##########################
  1224518.6 |#############
  1258443.0 |
  1292367.5 |
  1326292.0 |
  1360216.5 |########################################
  (1 below, 1 above range)

index_cold (n=15, range 9371127.3-16271864.7 ns)
  9371127.3 |########################################
  9716164.1 |
  10061201.0 |####################
  10406237.9 |
  10751274.8 |
  11096311.6 |
  11441348.5 |
  11786385.4 |
  12131422.3 |##########
  12476459.1 |##########
  12821496.0 |####################
  13166532.9 |##########
  13511569.7 |##########
  13856606.6 |
  14201643.5 |##########
  14546680.4 |
  14891717.2 |
  15236754.1 |
  15581791.0 |
  15926827.9 |
  (1 below, 1 above range)

index_open (n=15, range 399261.6-739836.2 ns)
  399261.6 |
  416290.4 |
  433319.1 |
  450347.8 |####################
  467376.5 |
  484405.3 |####################
  501434.0 |####################
  518462.7 |########################################
  535491.4 |####################
  552520.2 |
  569548.9 |####################
  586577.6 |########################################
  603606.4 |
  620635.1 |
  637663.8 |########################################
  654692.5 |
  671721.3 |
  688750.0 |####################
  705778.7 |
  722807.4 |####################
  (1 below, 1 above range)

index_part_sources (n=15, range 41321.7-75497.5 ns)
  41321.7 |####################
  43030.5 |####################
  44739.3 |####################
  46448.1 |
  48156.9 |
  49865.7 |
  51574.5 |
  53283.2 |
  54992.0 |
  56700.8 |
  58409.6 |
  60118.4 |
  61827.2 |########################################
  63536.0 |
  65244.7 |########################################
  66953.5 |
  68662.3 |########################################
  70371.1 |####################
  72079.9 |####################
  73788.7 |
  (2 below, 2 above range)

index_warm_churned (n=15, range 7482303.6-17748146.7 ns)
  7482303.6 |########################################
  7995595.7 |##############################
  8508887.9 |########################################
  9022180.0 |
  9535472.2 |
  10048764.3 |
  10562056.5 |
  11075348.7 |
  11588640.8 |
  12101933.0 |
  12615225.1 |##########
  13128517.3 |
  13641809.4 |
  14155101.6 |
  14668393.7 |
  15181685.9 |
  15694978.0 |
  16208270.2 |
  16721562.4 |
  17234854.5 |
  (2 below, 1 above range)

index_warm_open (n=15, range 6698142.1-10779608.3 ns)
  6698142.1 |########################################
  6902215.4 |########
  7106288.7 |
  7310362.1 |########
  7514435.4 |
  7718508.7 |########
  7922582.0 |
  8126655.3 |
  8330728.6 |
  8534801.9 |########
  8738875.2 |########
  8942948.5 |
  9147021.8 |
  9351095.1 |########
  9555168.4 |
  9759241.8 |
  9963315.1 |########
  10167388.4 |
  10371461.7 |
  10575535.0 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 7406760.8-8443089.6 ns)
  7406760.8 |########################################
  7458577.2 |##########################
  7510393.7 |#############
  7562210.1 |
  7614026.6 |#############
  7665843.0 |#############
  7717659.4 |
  7769475.9 |#############
  7821292.3 |
  7873108.7 |
  7924925.2 |#############
  7976741.6 |
  8028558.1 |
  8080374.5 |
  8132190.9 |#############
  8184007.4 |
  8235823.8 |
  8287640.3 |
  8339456.7 |
  8391273.1 |##########################
  (1 below, 1 above range)

lint_open_bare (n=15, range 43683.9-131521.4 ns)
  43683.9 |########################################
  48075.7 |####################
  52467.6 |##########
  56859.5 |##########
  61251.4 |##########
  65643.2 |##########
  70035.1 |
  74427.0 |
  78818.9 |
  83210.7 |
  87602.6 |
  91994.5 |##########
  96386.4 |
  100778.2 |
  105170.1 |
  109562.0 |
  113953.9 |##########
  118345.7 |
  122737.6 |##########
  127129.5 |
  (1 below, 1 above range)

ref_check (n=15, range 116215502.9-159471359.5 ns)
  116215502.9 |####################
  118378295.7 |
  120541088.5 |########################################
  122703881.4 |########################################
  124866674.2 |
  127029467.0 |
  129192259.8 |####################
  131355052.7 |
  133517845.5 |
  135680638.3 |
  137843431.2 |####################
  140006224.0 |
  142169016.8 |####################
  144331809.7 |
  146494602.5 |####################
  148657395.3 |
  150820188.1 |####################
  152982981.0 |########################################
  155145773.8 |####################
  157308566.6 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 47675155.5-78054410.3 ns)
  47675155.5 |
  49194118.3 |########################################
  50713081.0 |#############
  52232043.7 |##########################
  53751006.5 |#############
  55269969.2 |
  56788932.0 |
  58307894.7 |
  59826857.4 |#############
  61345820.2 |##########################
  62864782.9 |
  64383745.7 |#############
  65902708.4 |
  67421671.1 |
  68940633.9 |
  70459596.6 |
  71978559.3 |
  73497522.1 |
  75016484.8 |
  76535447.6 |#############
  (2 below, 1 above range)

registry_check (n=15, range 9218656.5-12133379.7 ns)
  9218656.5 |
  9364392.7 |####################
  9510128.8 |########################################
  9655865.0 |
  9801601.2 |####################
  9947337.3 |
  10093073.5 |
  10238809.6 |########################################
  10384545.8 |####################
  10530281.9 |####################
  10676018.1 |####################
  10821754.3 |
  10967490.4 |####################
  11113226.6 |
  11258962.7 |
  11404698.9 |
  11550435.0 |####################
  11696171.2 |
  11841907.4 |####################
  11987643.5 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 7260532.2-64851422.9 ns)
  7260532.2 |########################################
  10140076.7 |####
  13019621.3 |####
  15899165.8 |
  18778710.3 |
  21658254.9 |####
  24537799.4 |
  27417343.9 |
  30296888.5 |
  33176433.0 |
  36055977.6 |
  38935522.1 |
  41815066.6 |
  44694611.2 |
  47574155.7 |
  50453700.2 |
  53333244.8 |
  56212789.3 |
  59092333.8 |
  61971878.4 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: CV=29.2% (high variance, measurements may be unstable)
- **cold_part_check**: bridge=259.2% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=39.8% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=2518.5% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=17.1% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=136.7% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=121.5% (high variance, measurements may be unstable)
- **cold_part_parse**: worst_20/best_20 = 11.9x (possible bimodal distribution)
- **cold_part_parse**: bridge=33.2% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=315.1% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=24.3% (high variance, measurements may be unstable)
- **cold_part_view**: bridge=814.1% of algo (FFI overhead may distort results)
- **index_cold**: CV=24.4% (high variance, measurements may be unstable)
- **index_cold**: bridge=84.8% of algo (FFI overhead may distort results)
- **index_open**: CV=21.7% (high variance, measurements may be unstable)
- **index_open**: bridge=2580.1% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=22.0% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=593.5% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=58.5% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1319.4% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=21.3% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=129.1% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=150.7% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=47.6% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 3.0x (possible bimodal distribution)
- **lint_open_bare**: bridge=31567.3% of algo (FFI overhead may distort results)
- **ref_index_warm**: CV=20.6% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=99.2% of algo (FFI overhead may distort results)
- **registry_index_warm**: CV=133.0% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 8.9x (possible bimodal distribution)
- **registry_index_warm**: bridge=103.7% of algo (FFI overhead may distort results)
