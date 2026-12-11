# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_close dominates: 52% faster than the next best (index_part_sources)

cold_part_close (14.63 us) leads index_part_sources (22.26 us) by 52%, a clear separation rather than a photo finish. CV 95.7%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_close beats baseline by 99% (significant)

cold_part_close is -1.30 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 3381.8x slower than the field

ref_check (49.46 ms) is 3381.8x the fastest (14.63 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### index_part_sources shows alternating (throttle bounce) (autocorr -0.67)

index_part_sources's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_close, index_part_sources, cold_part_read, lint_open_bare, cold_part_view, index_open, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, registry_index_warm, index_warm_churned, registry_check, index_warm_rollover, index_cold} vs {ref_index_warm, ref_check} (2597% apart)

The field splits into a fast tier {cold_part_close, index_part_sources, cold_part_read, lint_open_bare, cold_part_view, index_open, cold_part_parse, cold_part_gather, cold_part_config, cold_part_check, index_warm_open, registry_index_warm, index_warm_churned, registry_check, index_warm_rollover, index_cold} and a slow tier {ref_index_warm, ref_check} with a 2597% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3381.8x the fastest

Fastest cold_part_close (14.63 us) to slowest ref_check (49.46 ms): 3381.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### registry_index_warm is inconsistent: worst-20% is 41.2x its best-20%

registry_index_warm's best 20% of batches run at 1.16 ms but its worst 20% at 47.80 ms (41.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_close** at 14625.4 ns median (-98.9% vs baseline)
- 12 variants significantly faster than baseline
- 4 variants significantly slower than baseline
- Spread: 3381.78x (fastest 14625.4 ns, slowest 49459814.2 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04e9f7b57fb39 |
| Counter frequency | 2300214458 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 464582ns | 439277ns | 408266ns | 442113ns | 588305ns | -66.06% |
| cold_part_close | 22520ns | 15446ns | 14118ns | 16334ns | 49478ns | -98.36% |
| cold_part_config | 263931ns | 267286ns | 242072ns | 262777ns | 289250ns | -80.72% |
| cold_part_gather | 234083ns | 234482ns | 219179ns | 232233ns | 254535ns | -82.90% |
| cold_part_parse | 246063ns | 220478ns | 201781ns | 218595ns | 372753ns | -82.03% |
| cold_part_read | 29945ns | 28944ns | 25742ns | 28992ns | 37006ns | -97.81% |
| cold_part_view | 90389ns | 84144ns | 77901ns | 86355ns | 114980ns | -93.40% |
| index_cold | 1543024ns | 1465646ns | 1380012ns | 1457834ns | 1961606ns | +12.71% |
| index_open | 86464ns | 84618ns | 63236ns | 86713ns | 108944ns | -93.68% |
| index_part_sources | 28907ns | 23025ns | 20774ns | 27084ns | 42510ns | -97.89% |
| index_warm_churned | 1318127ns | 1276019ns | 1251534ns | 1280425ns | 1497826ns | -3.72% |
| index_warm_open | 1132605ns | 1123597ns | 1093045ns | 1127468ns | 1187579ns | -17.27% |
| index_warm_rollover | 1900324ns | 1464776ns | 1253169ns | 1638639ns | 3332535ns | +38.81% |
| lint_open_bare | 53432ns | 49577ns | 39656ns | 50809ns | 75079ns | -96.10% |
| ref_check | 50114036ns | 49463318ns | 46590155ns | 49599165ns | 55182531ns | +3560.54% |
| ref_index_warm | 40219413ns | 39492221ns | 35468411ns | 39315607ns | 47681837ns | +2837.80% |
| registry_check | 1369033ns | 1325278ns | 1282200ns | 1334671ns | 1558954ns | base |
| registry_index_warm | 10607892ns | 1209652ns | 1160588ns | 1357962ns | 47804987ns | +674.85% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 462587ns | 407759ns | 585367ns | -66.16% | 0.000 |
| cold_part_close | 20932ns | 13848ns | 46572ns | -98.47% | 0.005 |
| cold_part_config | 262097ns | 241795ns | 285023ns | -80.83% | 0.000 |
| cold_part_gather | 232395ns | 217557ns | 251045ns | -83.00% | 0.000 |
| cold_part_parse | 244203ns | 200960ns | 368724ns | -82.14% | 0.000 |
| cold_part_read | 28701ns | 25564ns | 34372ns | -97.90% | 0.003 |
| cold_part_view | 88142ns | 76938ns | 113237ns | -93.55% | 0.001 |
| index_cold | 1541883ns | 1379276ns | 1960176ns | +12.78% | 0.000 |
| index_open | 85361ns | 62117ns | 107348ns | -93.76% | 0.001 |
| index_part_sources | 27485ns | 20590ns | 39957ns | -97.99% | 0.004 |
| index_warm_churned | 1315536ns | 1249135ns | 1494456ns | -3.78% | 0.000 |
| index_warm_open | 1131468ns | 1091957ns | 1186347ns | -17.24% | 0.000 |
| index_warm_rollover | 1898261ns | 1251585ns | 3330051ns | +38.85% | 0.000 |
| lint_open_bare | 51921ns | 38285ns | 73270ns | -96.20% | 0.002 |
| ref_check | 50110165ns | 46587268ns | 55178303ns | +3565.31% | 0.000 |
| ref_index_warm | 40216103ns | 35465623ns | 47677619ns | +2841.61% | 0.000 |
| registry_check | 1367148ns | 1281549ns | 1553706ns | base | 0.000 |
| registry_index_warm | 10606139ns | 1159797ns | 47801586ns | +675.79% | 0.000 |

## Performance model

- Peak throughput: **0.007 Gops/s** (cold_part_close; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 3.2% |
| cold_part_close | 0.007 | 94.7% |
| cold_part_config | 0.000 | 5.3% |
| cold_part_gather | 0.000 | 5.9% |
| cold_part_parse | 0.000 | 6.3% |
| cold_part_read | 0.004 | 49.7% |
| cold_part_view | 0.001 | 17.6% |
| index_cold | 0.000 | 0.9% |
| index_open | 0.001 | 16.6% |
| index_part_sources | 0.004 | 62.2% |
| index_warm_churned | 0.000 | 1.1% |
| index_warm_open | 0.000 | 1.2% |
| index_warm_rollover | 0.000 | 0.9% |
| lint_open_bare | 0.002 | 29.1% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 1.0% |
| registry_index_warm | 0.000 | 1.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 464582ns | 464582ns | -66.06% |
| cold_part_close | 22520ns | 22520ns | -98.36% |
| cold_part_config | 263931ns | 263931ns | -80.72% |
| cold_part_gather | 234083ns | 234083ns | -82.90% |
| cold_part_parse | 246063ns | 246063ns | -82.03% |
| cold_part_read | 29945ns | 29945ns | -97.81% |
| cold_part_view | 90389ns | 90389ns | -93.40% |
| index_cold | 1543024ns | 1543024ns | +12.71% |
| index_open | 86464ns | 86464ns | -93.68% |
| index_part_sources | 28907ns | 28907ns | -97.89% |
| index_warm_churned | 1318127ns | 1318127ns | -3.72% |
| index_warm_open | 1132605ns | 1132605ns | -17.27% |
| index_warm_rollover | 1900324ns | 1900324ns | +38.81% |
| lint_open_bare | 53432ns | 53432ns | -96.10% |
| ref_check | 50114036ns | 50114036ns | +3560.54% |
| ref_index_warm | 40219413ns | 40219413ns | +2837.80% |
| registry_check | 1369033ns | 1369033ns | base |
| registry_index_warm | 10607892ns | 10607892ns | +674.85% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1324329ns | base | --- | [1315373, 1372108] | --- | --- | --- | --- |
| cold_part_check | 432936ns | -896390.1ns (-67.7%) | [-957640, -832850]ns | [426191, 456145] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 14625ns | -1304526.2ns (-98.5%) | [-1370213, -1268638]ns | [14432, 15034] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 262935ns | -1070920.9ns (-80.9%) | [-1104259, -1047747]ns | [246594, 273424] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 234157ns | -1090981.3ns (-82.4%) | [-1149194, -1070779]ns | [219925, 237074] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 218300ns | -1102254.6ns (-83.2%) | [-1166914, -1065993]ns | [202213, 325892] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 27866ns | -1294713.8ns (-97.8%) | [-1358562, -1280179]ns | [26652, 29616] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 78508ns | -1238804.1ns (-93.5%) | [-1296762, -1209464]ns | [78097, 98315] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 1464291ns | +99082.3ns (+7.5%) | [+57012, +177845]ns | [1396819, 1483569] | YES | 0.0001 | 0.0001 | 0 |
| index_open | 83511ns | -1246782.2ns (-94.1%) | [-1277638, -1209048]ns | [72671, 84288] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 22261ns | -1295571.8ns (-97.8%) | [-1333100, -1281921]ns | [21736, 37358] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 1272679ns | -54517.0ns (-4.1%) | [-70686, -15658]ns | [1267812, 1274689] | YES | 0.0084 | 0.0074 | 0 |
| index_warm_open | 1123008ns | -196243.1ns (-14.8%) | [-265275, -167579]ns | [1115855, 1138130] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 1463193ns | no significant difference | [-52548, +715750]ns | [1362973, 2092548] | no | 0.1185 | 0.1185 | 0 |
| lint_open_bare | 47639ns | -1276690.4ns (-96.4%) | [-1327528, -1250106]ns | [39403, 61117] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 49459814ns | +48164830.1ns (+3636.9%) | [+46874791, +49724743]ns | [46617885, 51040942] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 39489084ns | +38198379.8ns (+2884.4%) | [+36308932, +41343148]ns | [36376000, 42658522] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 1209014ns | no significant difference | [-178339, +925428]ns | [1181384, 34966498] | no | 0.1185 | 0.1185 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 1324329ns | -67.8% | -98.9% | -79.4% | -82.1% | -84.7% | -97.8% | -94.1% | +11.3% | -93.6% | -98.4% | -3.9% | -15.7% | +58.0% | -95.4% | +3754.1% | +2646.7% | -2.8% |
| 1 | 2 | 1372108ns | -68.5% | -98.9% | -80.5% | -83.6% | -84.1% | -98.1% | -94.3% | +8.1% | -94.7% | -97.3% | -7.1% | -18.4% | +6.4% | -96.6% | +3297.5% | +2856.0% | -13.9% |
| 1 | 3 | 1315373ns | -65.3% | -98.9% | -81.3% | -83.3% | -75.2% | -97.9% | -92.5% | +6.2% | -93.7% | -98.3% | -3.6% | -13.5% | +3.6% | -97.0% | +3616.5% | +3143.1% | +2558.3% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.079 | ok |
| cold_part_close | -0.171 | ok |
| cold_part_config | -0.058 | ok |
| cold_part_gather | -0.027 | ok |
| cold_part_parse | -0.103 | ok |
| cold_part_read | -0.437 | moderate- |
| cold_part_view | -0.174 | ok |
| index_cold | -0.228 | moderate- |
| index_open | -0.664 | HIGH- (thermal bounce) |
| index_part_sources | -0.666 | HIGH- (thermal bounce) |
| index_warm_churned | -0.351 | moderate- |
| index_warm_open | -0.079 | ok |
| index_warm_rollover | -0.101 | ok |
| lint_open_bare | -0.016 | ok |
| ref_check | -0.508 | HIGH- (thermal bounce) |
| ref_index_warm | -0.024 | ok |
| registry_check | -0.652 | HIGH- (thermal bounce) |
| registry_index_warm | -0.168 | ok |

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
- **index_warm_churned**: won 3/3, lost 0/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 0/3, lost 3/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 1527920.0ns | 462586.5ns | 330.3% | HIGH |
| cold_part_close | 854985.7ns | 20932.4ns | 4084.5% | HIGH |
| cold_part_config | 24029.0ns | 262096.6ns | 9.2% | HIGH |
| cold_part_gather | 594404.2ns | 232394.6ns | 255.8% | HIGH |
| cold_part_parse | 374126.8ns | 244202.6ns | 153.2% | HIGH |
| cold_part_read | 273343.4ns | 28701.2ns | 952.4% | HIGH |
| cold_part_view | 1075386.8ns | 88141.6ns | 1220.1% | HIGH |
| index_cold | 2221348.1ns | 1541883.2ns | 144.1% | HIGH |
| index_open | 2533362.8ns | 85360.6ns | 2967.8% | HIGH |
| index_part_sources | 307364.7ns | 27484.8ns | 1118.3% | HIGH |
| index_warm_churned | 19619441.5ns | 1315535.8ns | 1491.4% | HIGH |
| index_warm_open | 2076928.3ns | 1131468.3ns | 183.6% | HIGH |
| index_warm_rollover | 2703951.7ns | 1898261.5ns | 142.4% | HIGH |
| lint_open_bare | 3384604.9ns | 51920.8ns | 6518.8% | HIGH |
| ref_check | 1549.6ns | 50110165.2ns | 0.0% |  |
| ref_index_warm | 40767206.2ns | 40216102.5ns | 101.4% | HIGH |
| registry_check | 304.5ns | 1367147.5ns | 0.0% |  |
| registry_index_warm | 1536379.9ns | 10606139.1ns | 14.5% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 407758.6-585366.7 ns)
  407758.6 |#############
  416639.0 |##########################
  425519.4 |########################################
  434399.8 |
  443280.2 |##########################
  452160.6 |#############
  461041.0 |#############
  469921.4 |#############
  478801.8 |
  487682.2 |#############
  496562.7 |
  505443.1 |
  514323.5 |
  523203.9 |
  532084.3 |
  540964.7 |
  549845.1 |
  558725.5 |
  567605.9 |
  576486.3 |
  (2 below, 1 above range)

cold_part_close (n=15, range 13848.1-46572.3 ns)
  13848.1 |########################################
  15484.3 |####
  17120.5 |
  18756.7 |
  20392.9 |
  22029.1 |
  23665.3 |
  25301.6 |
  26937.8 |
  28574.0 |
  30210.2 |####
  31846.4 |
  33482.6 |
  35118.8 |
  36755.1 |
  38391.3 |
  40027.5 |
  41663.7 |
  43299.9 |
  44936.1 |
  (1 below, 2 above range)

cold_part_config (n=15, range 241794.8-285023.3 ns)
  241794.8 |####################
  243956.3 |####################
  246117.7 |########################################
  248279.1 |
  250440.5 |####################
  252602.0 |
  254763.4 |
  256924.8 |
  259086.2 |
  261247.6 |########################################
  263409.1 |
  265570.5 |####################
  267731.9 |####################
  269893.3 |
  272054.8 |########################################
  274216.2 |
  276377.6 |
  278539.0 |
  280700.5 |########################################
  282861.9 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 217556.9-251045.4 ns)
  217556.9 |
  219231.3 |#############
  220905.7 |#############
  222580.2 |#############
  224254.6 |#############
  225929.0 |
  227603.4 |
  229277.9 |
  230952.3 |#############
  232626.7 |#############
  234301.1 |#############
  235975.6 |########################################
  237650.0 |
  239324.4 |
  240998.8 |#############
  242673.2 |
  244347.7 |
  246022.1 |
  247696.5 |
  249370.9 |#############
  (2 below, 1 above range)

cold_part_parse (n=15, range 200960.1-368723.9 ns)
  200960.1 |########################################
  209348.3 |####################
  217736.5 |########################################
  226124.7 |##########
  234512.9 |
  242901.1 |
  251289.3 |
  259677.5 |
  268065.7 |
  276453.8 |
  284842.0 |
  293230.2 |
  301618.4 |
  310006.6 |
  318394.8 |##########
  326783.0 |
  335171.2 |
  343559.4 |
  351947.6 |
  360335.7 |
  (1 below, 2 above range)

cold_part_read (n=15, range 25564.5-34372.4 ns)
  25564.5 |
  26004.9 |########################################
  26445.3 |#############
  26885.7 |
  27326.1 |
  27766.4 |##########################
  28206.8 |#############
  28647.2 |#############
  29087.6 |#############
  29528.0 |#############
  29968.4 |
  30408.8 |
  30849.2 |
  31289.6 |
  31730.0 |#############
  32170.4 |
  32610.8 |
  33051.2 |
  33491.6 |
  33932.0 |
  (2 below, 2 above range)

cold_part_view (n=15, range 76937.5-113236.8 ns)
  76937.5 |########################################
  78752.5 |#####
  80567.5 |
  82382.4 |#####
  84197.4 |
  86012.4 |
  87827.3 |
  89642.3 |
  91457.3 |
  93272.2 |
  95087.2 |
  96902.1 |###########
  98717.1 |
  100532.1 |
  102347.0 |
  104162.0 |
  105977.0 |
  107791.9 |
  109606.9 |#####
  111421.9 |
  (1 below, 2 above range)

index_cold (n=15, range 1379275.5-1960176.5 ns)
  1379275.5 |##########
  1408320.6 |####################
  1437365.6 |########################################
  1466410.7 |########################################
  1495455.7 |
  1524500.8 |##########
  1553545.8 |
  1582590.9 |
  1611635.9 |
  1640681.0 |
  1669726.0 |
  1698771.0 |
  1727816.1 |
  1756861.1 |
  1785906.2 |
  1814951.2 |
  1843996.3 |
  1873041.3 |
  1902086.4 |
  1931131.4 |
  (2 below, 1 above range)

index_open (n=15, range 62117.0-107348.4 ns)
  62117.0 |
  64378.6 |
  66640.1 |####################
  68901.7 |
  71163.3 |####################
  73424.9 |
  75686.4 |########################################
  77948.0 |####################
  80209.6 |####################
  82471.1 |########################################
  84732.7 |
  86994.3 |
  89255.9 |
  91517.4 |
  93779.0 |########################################
  96040.6 |
  98302.1 |####################
  100563.7 |
  102825.3 |####################
  105086.9 |
  (1 below, 2 above range)

index_part_sources (n=15, range 20590.1-39957.2 ns)
  20590.1 |########
  21558.5 |########################################
  22526.8 |########
  23495.2 |
  24463.5 |########
  25431.9 |
  26400.2 |
  27368.6 |
  28336.9 |
  29305.3 |
  30273.7 |
  31242.0 |
  32210.4 |
  33178.7 |
  34147.1 |
  35115.4 |########
  36083.8 |########
  37052.1 |########
  38020.5 |
  38988.8 |########
  (2 below, 1 above range)

index_warm_churned (n=15, range 1249135.2-1494456.0 ns)
  1249135.2 |################
  1261401.2 |########################################
  1273667.3 |########################
  1285933.3 |
  1298199.3 |
  1310465.4 |################
  1322731.4 |########
  1334997.5 |
  1347263.5 |
  1359529.6 |
  1371795.6 |
  1384061.6 |
  1396327.7 |
  1408593.7 |
  1420859.8 |
  1433125.8 |
  1445391.9 |
  1457657.9 |
  1469923.9 |
  1482190.0 |
  (1 below, 1 above range)

index_warm_open (n=15, range 1091957.2-1186346.6 ns)
  1091957.2 |########################################
  1096676.7 |####################
  1101396.2 |
  1106115.6 |
  1110835.1 |####################
  1115554.6 |########################################
  1120274.1 |####################
  1124993.5 |
  1129713.0 |####################
  1134432.5 |####################
  1139151.9 |
  1143871.4 |########################################
  1148590.9 |
  1153310.3 |
  1158029.8 |
  1162749.3 |####################
  1167468.8 |####################
  1172188.2 |
  1176907.7 |
  1181627.2 |
  (1 below, 1 above range)

index_warm_rollover (n=15, range 1251585.2-3330051.5 ns)
  1251585.2 |##########################
  1355508.5 |##########################
  1459431.8 |########################################
  1563355.1 |
  1667278.4 |
  1771201.7 |
  1875125.1 |
  1979048.4 |#############
  2082971.7 |##########################
  2186895.0 |#############
  2290818.3 |#############
  2394741.6 |
  2498664.9 |
  2602588.3 |
  2706511.6 |
  2810434.9 |
  2914358.2 |
  3018281.5 |
  3122204.8 |
  3226128.2 |
  (2 below, 1 above range)

lint_open_bare (n=15, range 38284.6-73269.8 ns)
  38284.6 |##########################
  40033.8 |#############
  41783.1 |
  43532.4 |#############
  45281.6 |#############
  47030.9 |########################################
  48780.1 |
  50529.4 |#############
  52278.7 |
  54027.9 |
  55777.2 |
  57526.5 |#############
  59275.7 |
  61025.0 |#############
  62774.3 |
  64523.5 |#############
  66272.8 |#############
  68022.0 |
  69771.3 |
  71520.6 |
  (1 below, 1 above range)

ref_check (n=15, range 46587268.5-55178302.9 ns)
  46587268.5 |########################################
  47016820.2 |
  47446371.9 |
  47875923.7 |####################
  48305475.4 |########################################
  48735027.1 |####################
  49164578.8 |####################
  49594130.6 |####################
  50023682.3 |
  50453234.0 |####################
  50882785.7 |########################################
  51312337.4 |########################################
  51741889.2 |
  52171440.9 |
  52600992.6 |
  53030544.3 |
  53460096.0 |
  53889647.8 |
  54319199.5 |
  54748751.2 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 35465623.4-47677618.5 ns)
  35465623.4 |
  36076223.1 |########################################
  36686822.9 |
  37297422.6 |####################
  37908022.4 |########################################
  38518622.2 |
  39129221.9 |####################
  39739821.7 |####################
  40350421.4 |########################################
  40961021.2 |
  41571621.0 |
  42182220.7 |####################
  42792820.5 |
  43403420.2 |
  44014020.0 |####################
  44624619.7 |
  45235219.5 |
  45845819.3 |
  46456419.0 |
  47067018.8 |
  (2 below, 2 above range)

registry_check (n=15, range 1281549.1-1553705.5 ns)
  1281549.1 |########################################
  1295156.9 |
  1308764.7 |########################################
  1322372.6 |##########################
  1335980.4 |
  1349588.2 |#############
  1363196.0 |#############
  1376803.9 |#############
  1390411.7 |#############
  1404019.5 |
  1417627.3 |
  1431235.1 |
  1444843.0 |
  1458450.8 |
  1472058.6 |#############
  1485666.4 |
  1499274.2 |
  1512882.1 |
  1526489.9 |
  1540097.7 |
  (1 below, 1 above range)

registry_index_warm (n=15, range 1159797.0-47801586.0 ns)
  1159797.0 |########################################
  3491886.4 |
  5823975.9 |
  8156065.3 |
  10488154.8 |
  12820244.2 |
  15152333.7 |
  17484423.1 |
  19816512.6 |
  22148602.0 |
  24480691.5 |
  26812780.9 |
  29144870.4 |
  31476959.8 |
  33809049.3 |####
  36141138.7 |
  38473228.2 |
  40805317.6 |####
  43137407.1 |
  45469496.5 |
  (2 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=343.2% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=66.8% (high variance, measurements may be unstable)
- **cold_part_close**: worst_20/best_20 = 3.4x (possible bimodal distribution)
- **cold_part_close**: bridge=5500.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=254.6% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=26.4% (high variance, measurements may be unstable)
- **cold_part_parse**: bridge=151.2% of algo (FFI overhead may distort results)
- **cold_part_read**: bridge=986.2% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=1159.8% of algo (FFI overhead may distort results)
- **index_cold**: CV=22.8% (high variance, measurements may be unstable)
- **index_cold**: bridge=143.8% of algo (FFI overhead may distort results)
- **index_open**: bridge=2802.5% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=29.1% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=1214.4% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1492.8% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=169.2% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=53.6% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=165.5% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=25.5% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=6323.5% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=100.7% of algo (FFI overhead may distort results)
- **registry_index_warm**: CV=183.8% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 41.2x (possible bimodal distribution)
- **registry_index_warm**: bridge=109.6% of algo (FFI overhead may distort results)
