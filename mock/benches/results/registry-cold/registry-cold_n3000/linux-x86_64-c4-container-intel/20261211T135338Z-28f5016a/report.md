# registry-cold: the registry check from nothing and through a warm index

16 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_read dominates: 143% faster than the next best (cold_part_config)

cold_part_read (283.00 us) leads cold_part_config (687.46 us) by 143%, a clear separation rather than a photo finish. CV 918.5%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_read beats baseline by 99% (significant)

cold_part_read is -32.41 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 1938.9x slower than the field

ref_check (548.71 ms) is 1938.9x the fastest (283.00 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_read is fastest but the noisiest (CV 918.5%)

cold_part_read wins on median (283.00 us) yet has the highest variance (CV 918.5%), while cold_part_gather is the steadiest (CV 4.2%, 8.25 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### cold_part_config shows alternating (throttle bounce) (autocorr -0.67)

cold_part_config's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_open, index_warm_churned, index_warm_rollover, index_cold, registry_check} vs {ref_index_warm, ref_check} (712% apart)

The field splits into a fast tier {cold_part_read, cold_part_config, cold_part_close, index_open, cold_part_view, cold_part_parse, cold_part_gather, cold_part_check, registry_index_warm, index_warm_open, index_warm_churned, index_warm_rollover, index_cold, registry_check} and a slow tier {ref_index_warm, ref_check} with a 712% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 1938.9x the fastest

Fastest cold_part_read (283.00 us) to slowest ref_check (548.71 ms): 1938.9x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_open is inconsistent: worst-20% is 22.2x its best-20%

index_open's best 20% of batches run at 1.12 ms but its worst 20% at 24.87 ms (22.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_read** at 282998.5 ns median (-99.1% vs baseline)
- 12 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 1938.90x (fastest 282998.5 ns, slowest 548705358.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f03813790aba23 |
| Counter frequency | 2300215174 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 23427356ns | 13099572ns | 8771687ns | 14120059ns | 66004914ns | -30.57% |
| cold_part_close | 1386362ns | 1179563ns | 895988ns | 1264831ns | 2241329ns | -95.89% |
| cold_part_config | 2350028ns | 690308ns | 631469ns | 778946ns | 8781837ns | -93.04% |
| cold_part_gather | 8274685ns | 8251316ns | 7911228ns | 8199770ns | 8862885ns | -75.48% |
| cold_part_parse | 7884607ns | 7744569ns | 7524274ns | 7771017ns | 8585710ns | -76.63% |
| cold_part_read | 1038064ns | 283648ns | 258718ns | 339560ns | 3912922ns | -96.92% |
| cold_part_view | 3186082ns | 2932318ns | 2292346ns | 2919384ns | 4879911ns | -90.56% |
| index_cold | 32936119ns | 32473854ns | 30063746ns | 32860010ns | 36036819ns | -2.39% |
| index_open | 6664841ns | 2368125ns | 1124133ns | 2443231ns | 24870380ns | -80.25% |
| index_warm_churned | 27993269ns | 27494004ns | 22178410ns | 27090166ns | 36517437ns | -17.04% |
| index_warm_open | 24953246ns | 24852481ns | 21025673ns | 24557301ns | 30068652ns | -26.05% |
| index_warm_rollover | 30940153ns | 28607863ns | 24970152ns | 29145947ns | 42292774ns | -8.31% |
| ref_check | 706508711ns | 548709045ns | 465207323ns | 585399509ns | 1311137704ns | +1993.80% |
| ref_index_warm | 325773575ns | 267124242ns | 234429068ns | 273075097ns | 575213514ns | +865.46% |
| registry_check | 33742845ns | 32893935ns | 28178614ns | 33537061ns | 39924428ns | base |
| registry_index_warm | 24492305ns | 24262041ns | 21910216ns | 24233092ns | 27852030ns | -27.41% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 23422138ns | 8766009ns | 66001292ns | -30.58% | 0.000 |
| cold_part_close | 1381150ns | 892808ns | 2231143ns | -95.91% | 0.002 |
| cold_part_config | 2347453ns | 631202ns | 8779935ns | -93.04% | 0.001 |
| cold_part_gather | 8269392ns | 7907431ns | 8857938ns | -75.49% | 0.000 |
| cold_part_parse | 7880370ns | 7521308ns | 8578628ns | -76.64% | 0.000 |
| cold_part_read | 1035773ns | 257750ns | 3908567ns | -96.93% | 0.003 |
| cold_part_view | 3181577ns | 2287924ns | 4876460ns | -90.57% | 0.001 |
| index_cold | 32933024ns | 30060776ns | 36034266ns | -2.39% | 0.000 |
| index_open | 6660793ns | 1120638ns | 24866458ns | -80.26% | 0.000 |
| index_warm_churned | 27989531ns | 22175576ns | 36514151ns | -17.04% | 0.000 |
| index_warm_open | 24949072ns | 21022841ns | 30064815ns | -26.05% | 0.000 |
| index_warm_rollover | 30936777ns | 24966357ns | 42290202ns | -8.30% | 0.000 |
| ref_check | 706503942ns | 465203723ns | 1311134208ns | +1994.08% | 0.000 |
| ref_index_warm | 325770097ns | 234425876ns | 575210067ns | +865.59% | 0.000 |
| registry_check | 33738095ns | 28175386ns | 39921576ns | base | 0.000 |
| registry_index_warm | 24489121ns | 21906899ns | 27847821ns | -27.41% | 0.000 |

## Performance model

- Peak throughput: **0.012 Gops/s** (cold_part_read; best 20% batches)
- Ops per call: 3000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 2.0% |
| cold_part_close | 0.003 | 22.0% |
| cold_part_config | 0.004 | 37.5% |
| cold_part_gather | 0.000 | 3.1% |
| cold_part_parse | 0.000 | 3.3% |
| cold_part_read | 0.011 | 91.1% |
| cold_part_view | 0.001 | 8.8% |
| index_cold | 0.000 | 0.8% |
| index_open | 0.001 | 10.9% |
| index_warm_churned | 0.000 | 0.9% |
| index_warm_open | 0.000 | 1.0% |
| index_warm_rollover | 0.000 | 0.9% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.1% |
| registry_check | 0.000 | 0.8% |
| registry_index_warm | 0.000 | 1.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 23427356ns | 23427356ns | -30.57% |
| cold_part_close | 1386362ns | 1386362ns | -95.89% |
| cold_part_config | 2350028ns | 2350028ns | -93.04% |
| cold_part_gather | 8274685ns | 8274685ns | -75.48% |
| cold_part_parse | 7884607ns | 7884607ns | -76.63% |
| cold_part_read | 1038064ns | 1038064ns | -96.92% |
| cold_part_view | 3186082ns | 3186082ns | -90.56% |
| index_cold | 32936119ns | 32936119ns | -2.39% |
| index_open | 6664841ns | 6664841ns | -80.25% |
| index_warm_churned | 27993269ns | 27993269ns | -17.04% |
| index_warm_open | 24953246ns | 24953246ns | -26.05% |
| index_warm_rollover | 30940153ns | 30940153ns | -8.31% |
| ref_check | 706508711ns | 706508711ns | +1993.80% |
| ref_index_warm | 325773575ns | 325773575ns | +865.46% |
| registry_check | 33742845ns | 33742845ns | base |
| registry_index_warm | 24492305ns | 24492305ns | -27.41% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 32883604ns | base | --- | [28962526, 36107053] | --- | --- | --- | --- |
| cold_part_check | 13096484ns | -19756736.1ns (-60.1%) | [-22481528, -4385910]ns | [9507307, 37541281] | YES | 0.0092 | 0.0074 | 0 |
| cold_part_close | 1172417ns | -31285325.5ns (-95.1%) | [-35313543, -29970222]ns | [945509, 1545887] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 687462ns | -31859500.4ns (-96.9%) | [-32920987, -28326215]ns | [661270, 3846677] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 8247751ns | -24909247.8ns (-75.7%) | [-27661618, -22940411]ns | [7960165, 8445435] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 7742982ns | -24757206.7ns (-75.3%) | [-29277903, -24109270]ns | [7623536, 7919485] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 282998ns | -32414853.9ns (-98.6%) | [-36611977, -30870350]ns | [265018, 468750] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 2928679ns | -30024898.8ns (-91.3%) | [-32799930, -26695589]ns | [2361349, 3305053] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 32471695ns | no significant difference | [-4034310, +2746141]ns | [31942224, 34728455] | no | 0.6072 | 0.6072 | 0 |
| index_open | 2363355ns | -30197316.5ns (-91.8%) | [-32434054, -25902497]ns | [1724987, 3312075] | YES | 0.0013 | 0.0010 | 0 |
| index_warm_churned | 27486592ns | -7257492.9ns (-22.1%) | [-8850395, -4157872]ns | [23205234, 28725604] | YES | 0.0377 | 0.0352 | 0 |
| index_warm_open | 24836957ns | -9566162.5ns (-29.1%) | [-10843576, -6310556]ns | [22373192, 28264323] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 28603041ns | -2729024.6ns (-8.3%) | [-8326389, -326233]ns | [25454088, 30224554] | YES | 0.0377 | 0.0352 | 0 |
| ref_check | 548705358ns | +510172441.0ns (+1551.4%) | [+467925529, +587742486]ns | [475031087, 865417214] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 267121641ns | +234168062.8ns (+712.1%) | [+222863286, +252395558]ns | [251959606, 288767590] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 24259407ns | -8611170.6ns (-26.2%) | [-11486722, -5074913]ns | [22679897, 25136857] | YES | 0.0013 | 0.0010 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_warm_churned | index_warm_open | index_warm_rollover | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 28962526ns | -67.2% | -96.0% | -97.7% | -72.5% | -72.7% | -98.4% | -91.8% | +10.3% | -91.8% | -19.9% | -20.8% | -12.1% | +1540.2% | +770.0% | -21.7% |
| 1 | 2 | 36107053ns | -63.5% | -97.4% | -89.3% | -76.6% | -78.6% | -99.3% | -91.7% | -10.1% | -95.2% | -27.2% | -21.7% | -16.3% | +1479.6% | +699.8% | -30.4% |
| 1 | 3 | 35746129ns | +5.0% | -95.7% | -98.2% | -76.8% | -78.7% | -99.3% | -90.8% | -2.8% | -90.7% | -19.6% | -37.4% | -17.9% | +2321.0% | +639.1% | -34.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.102 | ok |
| cold_part_close | -0.414 | moderate- |
| cold_part_config | -0.667 | HIGH- (thermal bounce) |
| cold_part_gather | -0.350 | moderate- |
| cold_part_parse | -0.008 | ok |
| cold_part_read | -0.168 | ok |
| cold_part_view | -0.026 | ok |
| index_cold | -0.076 | ok |
| index_open | -0.431 | moderate- |
| index_warm_churned | -0.003 | ok |
| index_warm_open | -0.662 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.273 | moderate- |
| ref_check | -0.054 | ok |
| ref_index_warm | -0.596 | HIGH- (thermal bounce) |
| registry_check | -0.193 | ok |
| registry_index_warm | -0.598 | HIGH- (thermal bounce) |

**Consistency summary:**

- **cold_part_check**: won 2/3, lost 1/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 2/3, lost 1/3
- **index_open**: won 3/3, lost 0/3
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 61738365.1ns | 23422137.6ns | 263.6% | HIGH |
| cold_part_close | 26010319.8ns | 1381149.6ns | 1883.2% | HIGH |
| cold_part_config | 185442.0ns | 2347452.6ns | 7.9% | HIGH |
| cold_part_gather | 13426163.6ns | 8269391.9ns | 162.4% | HIGH |
| cold_part_parse | 2217813.3ns | 7880370.0ns | 28.1% | HIGH |
| cold_part_read | 805908.6ns | 1035772.6ns | 77.8% | HIGH |
| cold_part_view | 24982582.5ns | 3181576.9ns | 785.2% | HIGH |
| index_cold | 30493823.5ns | 32933023.5ns | 92.6% | HIGH |
| index_open | 91132877.4ns | 6660792.7ns | 1368.2% | HIGH |
| index_warm_churned | 429153269.8ns | 27989531.2ns | 1533.3% | HIGH |
| index_warm_open | 31401830.2ns | 24949072.4ns | 125.9% | HIGH |
| index_warm_rollover | 44009103.7ns | 30936777.1ns | 142.3% | HIGH |
| ref_check | 1393.6ns | 706503942.4ns | 0.0% |  |
| ref_index_warm | 322379338.1ns | 325770097.4ns | 99.0% | HIGH |
| registry_check | 1678.0ns | 33738095.1ns | 0.0% |  |
| registry_index_warm | 25145125.4ns | 24489121.2ns | 102.7% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 8766009.0-66001291.6 ns)
  8766009.0 |########################################
  11627773.1 |########################################
  14489537.3 |
  17351301.4 |##########
  20213065.5 |
  23074829.6 |
  25936593.8 |##########
  28798357.9 |
  31660122.0 |
  34521886.2 |
  37383650.3 |##########
  40245414.4 |
  43107178.5 |
  45968942.7 |##########
  48830706.8 |
  51692470.9 |
  54554235.1 |
  57415999.2 |
  60277763.3 |
  63139527.4 |
  (2 below, 1 above range)

cold_part_close (n=15, range 892807.9-2231143.0 ns)
  892807.9 |#############
  959724.7 |
  1026641.4 |##########################
  1093558.2 |#############
  1160474.9 |########################################
  1227391.7 |
  1294308.4 |
  1361225.2 |
  1428141.9 |#############
  1495058.7 |##########################
  1561975.4 |##########################
  1628892.2 |
  1695808.9 |
  1762725.7 |
  1829642.4 |
  1896559.2 |
  1963476.0 |
  2030392.7 |
  2097309.5 |
  2164226.2 |
  (2 below, 1 above range)

cold_part_config (n=15, range 631202.4-8779934.8 ns)
  631202.4 |########################################
  1038639.1 |####
  1446075.7 |
  1853512.3 |
  2260948.9 |
  2668385.5 |
  3075822.2 |
  3483258.8 |####
  3890695.4 |
  4298132.0 |
  4705568.6 |
  5113005.3 |
  5520441.9 |
  5927878.5 |
  6335315.1 |####
  6742751.7 |
  7150188.4 |
  7557625.0 |
  7965061.6 |
  8372498.2 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 7907430.7-8857937.9 ns)
  7907430.7 |
  7954956.0 |########################################
  8002481.4 |#############
  8050006.8 |#############
  8097532.1 |
  8145057.5 |
  8192582.8 |
  8240108.2 |##########################
  8287633.6 |#############
  8335158.9 |
  8382684.3 |
  8430209.7 |##########################
  8477735.0 |
  8525260.4 |
  8572785.8 |
  8620311.1 |
  8667836.5 |#############
  8715361.8 |
  8762887.2 |
  8810412.6 |
  (2 below, 2 above range)

cold_part_parse (n=15, range 7521307.7-8578628.4 ns)
  7521307.7 |#############
  7574173.8 |########################################
  7627039.8 |
  7679905.8 |##########################
  7732771.9 |#############
  7785637.9 |#############
  7838503.9 |#############
  7891370.0 |##########################
  7944236.0 |#############
  7997102.0 |
  8049968.1 |
  8102834.1 |#############
  8155700.2 |
  8208566.2 |
  8261432.2 |
  8314298.3 |
  8367164.3 |
  8420030.3 |
  8472896.4 |
  8525762.4 |
  (1 below, 1 above range)

cold_part_read (n=15, range 257750.1-3908567.3 ns)
  257750.1 |########################################
  440290.9 |#################
  622831.8 |
  805372.6 |
  987913.5 |
  1170454.4 |
  1352995.2 |
  1535536.1 |
  1718076.9 |
  1900617.8 |
  2083158.7 |
  2265699.5 |
  2448240.4 |
  2630781.2 |
  2813322.1 |
  2995863.0 |
  3178403.8 |
  3360944.7 |
  3543485.5 |
  3726026.4 |
  (1 below, 1 above range)

cold_part_view (n=15, range 2287923.8-4876460.0 ns)
  2287923.8 |#############
  2417350.6 |#############
  2546777.4 |
  2676204.2 |#############
  2805631.0 |########################################
  2935057.9 |#############
  3064484.7 |########################################
  3193911.5 |#############
  3323338.3 |
  3452765.1 |
  3582191.9 |
  3711618.7 |
  3841045.5 |
  3970472.4 |#############
  4099899.2 |
  4229326.0 |
  4358752.8 |
  4488179.6 |
  4617606.4 |
  4747033.2 |
  (2 below, 1 above range)

index_cold (n=15, range 30060775.6-36034265.9 ns)
  30060775.6 |########################################
  30359450.1 |
  30658124.7 |####################
  30956799.2 |
  31255473.7 |
  31554148.2 |####################
  31852822.7 |####################
  32151497.2 |####################
  32450171.7 |####################
  32748846.3 |
  33047520.8 |####################
  33346195.3 |
  33644869.8 |####################
  33943544.3 |
  34242218.8 |
  34540893.3 |########################################
  34839567.8 |
  35138242.4 |########################################
  35436916.9 |
  35735591.4 |
  (1 below, 1 above range)

index_open (n=15, range 1120638.3-24866458.1 ns)
  1120638.3 |########################################
  2307929.3 |########################################
  3495220.3 |
  4682511.3 |
  5869802.3 |
  7057093.3 |
  8244384.2 |
  9431675.2 |
  10618966.2 |######
  11806257.2 |
  12993548.2 |
  14180839.2 |
  15368130.2 |
  16555421.2 |
  17742712.2 |
  18930003.2 |
  20117294.2 |
  21304585.2 |
  22491876.2 |
  23679167.1 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 22175575.7-36514151.1 ns)
  22175575.7 |
  22892504.5 |####################
  23609433.2 |####################
  24326362.0 |####################
  25043290.8 |####################
  25760219.5 |####################
  26477148.3 |
  27194077.1 |########################################
  27911005.8 |
  28627934.6 |########################################
  29344863.4 |
  30061792.2 |####################
  30778720.9 |
  31495649.7 |
  32212578.5 |
  32929507.2 |
  33646436.0 |
  34363364.8 |####################
  35080293.5 |
  35797222.3 |
  (2 below, 2 above range)

index_warm_open (n=15, range 21022841.1-30064814.7 ns)
  21022841.1 |
  21474939.8 |########################################
  21927038.4 |####################
  22379137.1 |
  22831235.8 |####################
  23283334.5 |####################
  23735433.2 |
  24187531.9 |
  24639630.5 |########################################
  25091729.2 |
  25543827.9 |
  25995926.6 |########################################
  26448025.3 |
  26900124.0 |
  27352222.6 |
  27804321.3 |
  28256420.0 |########################################
  28708518.7 |
  29160617.4 |####################
  29612716.1 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 24966357.1-42290202.1 ns)
  24966357.1 |####################
  25832549.4 |########################################
  26698741.6 |####################
  27564933.9 |####################
  28431126.1 |####################
  29297318.4 |####################
  30163510.6 |########################################
  31029702.9 |
  31895895.1 |
  32762087.4 |
  33628279.6 |
  34494471.9 |
  35360664.1 |########################################
  36226856.4 |
  37093048.6 |
  37959240.9 |
  38825433.1 |
  39691625.4 |
  40557817.6 |
  41424009.9 |
  (2 below, 2 above range)

ref_check (n=15, range 465203722.7-1311134207.6 ns)
  465203722.7 |########################################
  507500246.9 |##############################
  549796771.2 |##########
  592093295.4 |####################
  634389819.7 |
  676686343.9 |
  718982868.1 |
  761279392.4 |
  803575916.6 |
  845872440.9 |##########
  888168965.1 |
  930465489.4 |
  972762013.6 |##########
  1015058537.9 |
  1057355062.1 |
  1099651586.4 |
  1141948110.6 |
  1184244634.9 |
  1226541159.1 |
  1268837683.4 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 234425875.9-575210067.3 ns)
  234425875.9 |######
  251465085.5 |########################################
  268504295.1 |######
  285543504.6 |#############
  302582714.2 |######
  319621923.8 |
  336661133.3 |
  353700342.9 |######
  370739552.5 |
  387778762.0 |
  404817971.6 |
  421857181.2 |
  438896390.7 |
  455935600.3 |
  472974809.9 |
  490014019.4 |
  507053229.0 |######
  524092438.6 |
  541131648.1 |
  558170857.7 |
  (1 below, 1 above range)

registry_check (n=15, range 28175386.0-39921575.8 ns)
  28175386.0 |####################
  28762695.5 |####################
  29350005.0 |
  29937314.4 |
  30524623.9 |
  31111933.4 |########################################
  31699242.9 |####################
  32286552.4 |####################
  32873861.9 |########################################
  33461171.4 |
  34048480.9 |
  34635790.4 |
  35223099.9 |####################
  35810409.4 |####################
  36397718.9 |####################
  36985028.4 |
  37572337.9 |
  38159647.4 |####################
  38746956.8 |####################
  39334266.3 |
  (1 below, 1 above range)

registry_index_warm (n=15, range 21906899.2-27847820.7 ns)
  21906899.2 |
  22203945.2 |####################
  22500991.3 |####################
  22798037.4 |####################
  23095083.5 |
  23392129.6 |####################
  23689175.6 |####################
  23986221.7 |####################
  24283267.8 |
  24580313.9 |####################
  24877360.0 |########################################
  25174406.0 |
  25471452.1 |####################
  25768498.2 |
  26065544.3 |
  26362590.3 |
  26659636.4 |####################
  26956682.5 |
  27253728.6 |
  27550774.7 |####################
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: CV=113.8% (high variance, measurements may be unstable)
- **cold_part_check**: worst_20/best_20 = 7.5x (possible bimodal distribution)
- **cold_part_check**: bridge=263.2% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=45.2% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1988.8% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=170.1% (high variance, measurements may be unstable)
- **cold_part_config**: worst_20/best_20 = 13.9x (possible bimodal distribution)
- **cold_part_config**: bridge=23.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=162.3% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=27.0% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=251.0% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 15.2x (possible bimodal distribution)
- **cold_part_read**: bridge=242.3% of algo (FFI overhead may distort results)
- **cold_part_view**: CV=36.9% (high variance, measurements may be unstable)
- **cold_part_view**: bridge=847.0% of algo (FFI overhead may distort results)
- **index_cold**: bridge=91.0% of algo (FFI overhead may distort results)
- **index_open**: CV=217.0% (high variance, measurements may be unstable)
- **index_open**: worst_20/best_20 = 22.2x (possible bimodal distribution)
- **index_open**: bridge=2160.2% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1301.2% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=128.3% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=21.3% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=134.3% of algo (FFI overhead may distort results)
- **ref_check**: CV=47.0% (high variance, measurements may be unstable)
- **ref_index_warm**: CV=47.4% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=102.7% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=102.0% of algo (FFI overhead may distort results)
