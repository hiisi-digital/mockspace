# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_close dominates: 13% faster than the next best (index_part_sources)

cold_part_close (20.61 us) leads index_part_sources (23.31 us) by 13%, a clear separation rather than a photo finish. CV 18.2%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_close beats baseline by 98% (significant)

cold_part_close is -1.35 ms (98%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 3172.8x slower than the field

ref_check (65.41 ms) is 3172.8x the fastest (20.61 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### registry_check shows alternating (throttle bounce) (autocorr -0.66)

registry_check's per-pass series has lag-1 autocorrelation -0.66, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {cold_part_close, index_part_sources, cold_part_read, lint_open_bare, cold_part_view, index_open, cold_part_gather, cold_part_parse, cold_part_config, cold_part_check, index_warm_open, index_warm_rollover, index_warm_churned, registry_check, index_cold, registry_index_warm} vs {ref_index_warm, ref_check} (2469% apart)

The field splits into a fast tier {cold_part_close, index_part_sources, cold_part_read, lint_open_bare, cold_part_view, index_open, cold_part_gather, cold_part_parse, cold_part_config, cold_part_check, index_warm_open, index_warm_rollover, index_warm_churned, registry_check, index_cold, registry_index_warm} and a slow tier {ref_index_warm, ref_check} with a 2469% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3172.8x the fastest

Fastest cold_part_close (20.61 us) to slowest ref_check (65.41 ms): 3172.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### index_warm_rollover is inconsistent: worst-20% is 16.2x its best-20%

index_warm_rollover's best 20% of batches run at 1.24 ms but its worst 20% at 20.01 ms (16.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_close** at 20614.3 ns median (-98.5% vs baseline)
- 11 variants significantly faster than baseline
- 3 variants significantly slower than baseline
- Spread: 3172.84x (fastest 20614.3 ns, slowest 65405840.2 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f048dc9c38d83b |
| Counter frequency | 2300229154 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 578326ns | 572879ns | 471471ns | 572702ns | 702055ns | -63.26% |
| cold_part_close | 21940ns | 22138ns | 14486ns | 21492ns | 30737ns | -98.61% |
| cold_part_config | 953143ns | 352595ns | 257586ns | 352680ns | 3450089ns | -39.44% |
| cold_part_gather | 279708ns | 247933ns | 229893ns | 263187ns | 379087ns | -82.23% |
| cold_part_parse | 325636ns | 319304ns | 225346ns | 317200ns | 451234ns | -79.31% |
| cold_part_read | 47149ns | 36793ns | 29632ns | 35962ns | 98227ns | -97.00% |
| cold_part_view | 126757ns | 79307ns | 77208ns | 81771ns | 311265ns | -91.95% |
| index_cold | 2689589ns | 1753452ns | 1490636ns | 1966302ns | 6058404ns | +70.88% |
| index_open | 174241ns | 175627ns | 84029ns | 165876ns | 289547ns | -88.93% |
| index_part_sources | 25502ns | 23703ns | 21926ns | 24744ns | 31352ns | -98.38% |
| index_warm_churned | 2856340ns | 1350012ns | 1241468ns | 1376686ns | 8910173ns | +81.47% |
| index_warm_open | 1127731ns | 1121201ns | 1094392ns | 1120507ns | 1182741ns | -28.35% |
| index_warm_rollover | 5100907ns | 1347826ns | 1240021ns | 1418171ns | 20010002ns | +224.08% |
| lint_open_bare | 76326ns | 72047ns | 47712ns | 67808ns | 130492ns | -95.15% |
| ref_check | 69413526ns | 65410384ns | 61605665ns | 67787363ns | 82099875ns | +4310.07% |
| ref_index_warm | 48610863ns | 46895291ns | 44793221ns | 47860560ns | 54679416ns | +2988.41% |
| registry_check | 1573976ns | 1375030ns | 1291666ns | 1513121ns | 2038853ns | base |
| registry_index_warm | 4482836ns | 1827352ns | 1222556ns | 1701077ns | 16088393ns | +184.81% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 575401ns | 468486ns | 695298ns | -63.39% | 0.000 |
| cold_part_close | 19236ns | 14145ns | 24010ns | -98.78% | 0.005 |
| cold_part_config | 950509ns | 257226ns | 3444299ns | -39.52% | 0.000 |
| cold_part_gather | 277070ns | 227790ns | 374711ns | -82.37% | 0.000 |
| cold_part_parse | 323306ns | 222368ns | 448157ns | -79.43% | 0.000 |
| cold_part_read | 45308ns | 29314ns | 95587ns | -97.12% | 0.002 |
| cold_part_view | 81872ns | 76413ns | 95431ns | -94.79% | 0.001 |
| index_cold | 2685819ns | 1487920ns | 6049805ns | +70.89% | 0.000 |
| index_open | 171228ns | 83382ns | 284557ns | -89.11% | 0.001 |
| index_part_sources | 24114ns | 21711ns | 28890ns | -98.47% | 0.004 |
| index_warm_churned | 2853194ns | 1239513ns | 8906240ns | +81.54% | 0.000 |
| index_warm_open | 1126738ns | 1093839ns | 1181985ns | -28.31% | 0.000 |
| index_warm_rollover | 5098688ns | 1238714ns | 20007437ns | +224.42% | 0.000 |
| lint_open_bare | 74313ns | 45991ns | 128259ns | -95.27% | 0.001 |
| ref_check | 69408394ns | 61600084ns | 82093569ns | +4316.31% | 0.000 |
| ref_index_warm | 48605950ns | 44789139ns | 54675916ns | +2992.69% | 0.000 |
| registry_check | 1571638ns | 1290946ns | 2035108ns | base | 0.000 |
| registry_index_warm | 4478987ns | 1214620ns | 16084204ns | +184.99% | 0.000 |

## Performance model

- Peak throughput: **0.007 Gops/s** (cold_part_close; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 2.5% |
| cold_part_close | 0.005 | 68.6% |
| cold_part_config | 0.000 | 4.0% |
| cold_part_gather | 0.000 | 5.7% |
| cold_part_parse | 0.000 | 4.5% |
| cold_part_read | 0.003 | 42.5% |
| cold_part_view | 0.001 | 18.0% |
| index_cold | 0.000 | 0.8% |
| index_open | 0.001 | 8.2% |
| index_part_sources | 0.004 | 60.7% |
| index_warm_churned | 0.000 | 1.0% |
| index_warm_open | 0.000 | 1.3% |
| index_warm_rollover | 0.000 | 1.1% |
| lint_open_bare | 0.001 | 20.2% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 1.0% |
| registry_index_warm | 0.000 | 0.8% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 578326ns | 578326ns | -63.26% |
| cold_part_close | 21940ns | 21940ns | -98.61% |
| cold_part_config | 953143ns | 953143ns | -39.44% |
| cold_part_gather | 279708ns | 279708ns | -82.23% |
| cold_part_parse | 325636ns | 325636ns | -79.31% |
| cold_part_read | 47149ns | 47149ns | -97.00% |
| cold_part_view | 126757ns | 126757ns | -91.95% |
| index_cold | 2689589ns | 2689589ns | +70.88% |
| index_open | 174241ns | 174241ns | -88.93% |
| index_part_sources | 25502ns | 25502ns | -98.38% |
| index_warm_churned | 2856340ns | 2856340ns | +81.47% |
| index_warm_open | 1127731ns | 1127731ns | -28.35% |
| index_warm_rollover | 5100907ns | 5100907ns | +224.08% |
| lint_open_bare | 76326ns | 76326ns | -95.15% |
| ref_check | 69413526ns | 69413526ns | +4310.07% |
| ref_index_warm | 48610863ns | 48610863ns | +2988.41% |
| registry_check | 1573976ns | 1573976ns | base |
| registry_index_warm | 4482836ns | 4482836ns | +184.81% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1369524ns | base | --- | [1314120, 1983953] | --- | --- | --- | --- |
| cold_part_check | 570413ns | -844465.6ns (-61.7%) | [-1366880, -674109]ns | [504659, 673850] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 20614ns | -1348029.5ns (-98.4%) | [-1969233, -1291628]ns | [14294, 22492] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 351218ns | -1048181.1ns (-76.5%) | [-1262902, -946263]ns | [301191, 395220] | YES | 0.0013 | 0.0010 | 0 |
| cold_part_gather | 247502ns | -1139604.3ns (-83.2%) | [-1572606, -1057311]ns | [232578, 348008] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 312740ns | -1072628.2ns (-78.3%) | [-1659508, -1026061]ns | [237514, 415929] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 33254ns | -1339373.2ns (-97.8%) | [-1950273, -1306835]ns | [29630, 40575] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 78754ns | -1288306.3ns (-94.1%) | [-1901093, -1235366]ns | [78592, 81370] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 1752405ns | +470986.5ns (+34.4%) | [+118749, +1095851]ns | [1504744, 2477727] | YES | 0.0427 | 0.0352 | 0 |
| index_open | 173008ns | -1261149.9ns (-92.1%) | [-1782631, -1173827]ns | [87974, 243152] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 23315ns | -1346209.1ns (-98.3%) | [-1959187, -1317962]ns | [22723, 24870] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 1348465ns | no significant difference | [-203415, +256412]ns | [1285577, 1448753] | no | 0.6072 | 0.6072 | 0 |
| index_warm_open | 1120859ns | -242064.2ns (-17.7%) | [-840665, -198059]ns | [1114586, 1125660] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_rollover | 1344789ns | -127143.1ns (-9.3%) | [-584441, -4336]ns | [1254160, 10355144] | YES (adj: no) | 0.1343 | 0.1185 | 0 |
| lint_open_bare | 70184ns | -1322666.1ns (-96.6%) | [-1882370, -1278064]ns | [46858, 75022] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 65405840ns | +64099969.5ns (+4680.5%) | [+60935107, +74153365]ns | [62216525, 75787094] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 46890936ns | +45300437.2ns (+3307.8%) | [+44665308, +49383759]ns | [46606308, 48453858] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 1825299ns | no significant difference | [-158228, +669235]ns | [1234558, 8544803] | no | 0.6072 | 0.6072 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 1369524ns | -50.8% | -98.5% | -78.0% | -83.0% | -69.6% | -97.8% | -94.1% | +80.9% | -82.2% | -98.3% | -6.1% | -17.8% | -8.4% | -96.6% | +4675.8% | +3303.1% | +523.9% |
| 1 | 2 | 1983953ns | -74.3% | -99.3% | -80.1% | -82.5% | -84.2% | -98.3% | -96.0% | -13.1% | -91.3% | -98.8% | -27.0% | -43.4% | -31.6% | -96.2% | +3720.0% | +2263.5% | -7.7% |
| 1 | 3 | 1314120ns | -61.6% | -98.3% | -72.6% | -81.3% | -81.9% | -96.9% | -94.0% | +14.5% | -93.3% | -98.1% | +2.6% | -15.2% | +688.0% | -94.4% | +4634.5% | +3587.2% | -6.1% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.152 | ok |
| cold_part_close | -0.642 | HIGH- (thermal bounce) |
| cold_part_config | -0.406 | moderate- |
| cold_part_gather | -0.660 | HIGH- (thermal bounce) |
| cold_part_parse | -0.005 | ok |
| cold_part_read | -0.024 | ok |
| cold_part_view | -0.198 | ok |
| index_cold | -0.061 | ok |
| index_open | -0.002 | ok |
| index_part_sources | -0.016 | ok |
| index_warm_churned | -0.569 | HIGH- (thermal bounce) |
| index_warm_open | -0.086 | ok |
| index_warm_rollover | -0.161 | ok |
| lint_open_bare | -0.183 | ok |
| ref_check | -0.633 | HIGH- (thermal bounce) |
| ref_index_warm | -0.092 | ok |
| registry_check | -0.663 | HIGH- (thermal bounce) |
| registry_index_warm | -0.126 | ok |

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
- **index_warm_churned**: won 2/3, lost 1/3
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 0/3, lost 3/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 2254770.1ns | 575401.1ns | 391.9% | HIGH |
| cold_part_close | 1134186.5ns | 19236.2ns | 5896.1% | HIGH |
| cold_part_config | 47883.6ns | 950508.9ns | 5.0% | HIGH |
| cold_part_gather | 708139.7ns | 277069.6ns | 255.6% | HIGH |
| cold_part_parse | 514777.4ns | 323306.0ns | 159.2% | HIGH |
| cold_part_read | 317764.0ns | 45308.4ns | 701.3% | HIGH |
| cold_part_view | 1936164.8ns | 81872.0ns | 2364.9% | HIGH |
| index_cold | 11488733.6ns | 2685818.6ns | 427.8% | HIGH |
| index_open | 4097968.5ns | 171228.3ns | 2393.3% | HIGH |
| index_part_sources | 270135.3ns | 24113.8ns | 1120.3% | HIGH |
| index_warm_churned | 33406926.6ns | 2853193.9ns | 1170.9% | HIGH |
| index_warm_open | 2037392.7ns | 1126737.6ns | 180.8% | HIGH |
| index_warm_rollover | 8981486.8ns | 5098687.5ns | 176.2% | HIGH |
| lint_open_bare | 4569737.0ns | 74312.7ns | 6149.3% | HIGH |
| ref_check | 2879.5ns | 69408394.2ns | 0.0% |  |
| ref_index_warm | 47984832.4ns | 48605949.6ns | 98.7% | HIGH |
| registry_check | 356.6ns | 1571637.6ns | 0.0% |  |
| registry_index_warm | 3095484.8ns | 4478987.1ns | 69.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 468485.5-695298.1 ns)
  468485.5 |
  479826.1 |##########
  491166.8 |
  502507.4 |########################################
  513848.0 |
  525188.7 |
  536529.3 |
  547869.9 |
  559210.6 |##########
  570551.2 |##########
  581891.8 |
  593232.4 |
  604573.1 |
  615913.7 |##########
  627254.3 |
  638595.0 |
  649935.6 |
  661276.2 |##########
  672616.9 |####################
  683957.5 |##########
  (2 below, 1 above range)

cold_part_close (n=15, range 14145.3-24009.6 ns)
  14145.3 |##########################
  14638.5 |
  15131.8 |#############
  15625.0 |
  16118.2 |
  16611.4 |
  17104.6 |
  17597.8 |
  18091.0 |#############
  18584.2 |
  19077.5 |#############
  19570.7 |
  20063.9 |
  20557.1 |########################################
  21050.3 |#############
  21543.5 |
  22036.7 |#############
  22529.9 |#############
  23023.1 |#############
  23516.4 |
  (2 below, 1 above range)

cold_part_config (n=15, range 257225.6-3444298.9 ns)
  257225.6 |########################################
  416579.2 |########
  575932.9 |
  735286.6 |####
  894640.2 |
  1053993.9 |
  1213347.6 |
  1372701.2 |
  1532054.9 |
  1691408.6 |
  1850762.2 |
  2010115.9 |
  2169469.5 |
  2328823.2 |
  2488176.9 |
  2647530.5 |
  2806884.2 |
  2966237.9 |
  3125591.5 |
  3284945.2 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 227789.9-374710.5 ns)
  227789.9 |########################################
  235135.9 |##########
  242482.0 |####################
  249828.0 |
  257174.0 |
  264520.1 |##########
  271866.1 |####################
  279212.1 |
  286558.2 |
  293904.2 |
  301250.2 |
  308596.2 |
  315942.3 |
  323288.3 |
  330634.3 |##########
  337980.4 |
  345326.4 |##########
  352672.4 |
  360018.5 |
  367364.5 |##########
  (1 below, 1 above range)

cold_part_parse (n=15, range 222368.1-448157.2 ns)
  222368.1 |####################
  233657.6 |####################
  244947.0 |
  256236.5 |####################
  267525.9 |
  278815.4 |####################
  290104.8 |########################################
  301394.3 |
  312683.7 |########################################
  323973.2 |####################
  335262.7 |####################
  346552.1 |
  357841.6 |
  369131.0 |
  380420.5 |
  391709.9 |####################
  402999.4 |
  414288.8 |####################
  425578.3 |
  436867.7 |
  (1 below, 2 above range)

cold_part_read (n=15, range 29314.1-95587.1 ns)
  29314.1 |########################################
  32627.7 |#############
  35941.4 |#############
  39255.0 |####################
  42568.7 |
  45882.3 |
  49196.0 |
  52509.6 |
  55823.3 |
  59136.9 |
  62450.6 |
  65764.2 |
  69077.9 |
  72391.5 |
  75705.2 |
  79018.8 |
  82332.5 |
  85646.1 |
  88959.8 |
  92273.4 |
  (1 below, 1 above range)

cold_part_view (n=15, range 76412.6-95431.5 ns)
  76412.6 |########################################
  77363.6 |##########################
  78314.5 |########################################
  79265.5 |#############
  80216.4 |
  81167.3 |#############
  82118.3 |#############
  83069.2 |
  84020.2 |
  84971.1 |
  85922.1 |
  86873.0 |
  87823.9 |#############
  88774.9 |
  89725.8 |
  90676.8 |
  91627.7 |
  92578.6 |
  93529.6 |#############
  94480.5 |
  (1 below, 1 above range)

index_cold (n=15, range 1487919.5-6049805.0 ns)
  1487919.5 |########################################
  1716013.8 |####################
  1944108.1 |##########
  2172202.3 |##########
  2400296.6 |####################
  2628390.9 |
  2856485.1 |##########
  3084579.4 |
  3312673.7 |
  3540768.0 |
  3768862.2 |
  3996956.5 |
  4225050.8 |
  4453145.1 |
  4681239.3 |
  4909333.6 |
  5137427.9 |
  5365522.2 |
  5593616.4 |
  5821710.7 |
  (2 below, 2 above range)

index_open (n=15, range 83381.9-284557.2 ns)
  83381.9 |####################
  93440.7 |####################
  103499.5 |####################
  113558.2 |
  123617.0 |
  133675.8 |########################################
  143734.5 |
  153793.3 |
  163852.1 |####################
  173910.8 |####################
  183969.6 |####################
  194028.3 |
  204087.1 |####################
  214145.9 |
  224204.6 |####################
  234263.4 |####################
  244322.2 |
  254380.9 |
  264439.7 |
  274498.5 |
  (2 below, 2 above range)

index_part_sources (n=15, range 21711.1-28889.7 ns)
  21711.1 |####################
  22070.0 |########################################
  22429.0 |########################################
  22787.9 |####################
  23146.8 |########################################
  23505.7 |####################
  23864.7 |
  24223.6 |####################
  24582.5 |####################
  24941.5 |
  25300.4 |####################
  25659.3 |
  26018.2 |
  26377.2 |
  26736.1 |
  27095.0 |
  27454.0 |
  27812.9 |
  28171.8 |
  28530.7 |
  (1 below, 2 above range)

index_warm_churned (n=15, range 1239512.7-8906240.1 ns)
  1239512.7 |########################################
  1622849.1 |####
  2006185.5 |####
  2389521.8 |
  2772858.2 |
  3156194.6 |
  3539531.0 |
  3922867.3 |
  4306203.7 |
  4689540.1 |####
  5072876.4 |
  5456212.8 |
  5839549.2 |
  6222885.5 |
  6606221.9 |
  6989558.3 |
  7372894.7 |
  7756231.0 |
  8139567.4 |
  8522903.8 |
  (2 below, 1 above range)

index_warm_open (n=15, range 1093838.7-1181984.5 ns)
  1093838.7 |########################################
  1098246.0 |####################
  1102653.3 |####################
  1107060.6 |####################
  1111467.9 |####################
  1115875.2 |
  1120282.5 |########################################
  1124689.8 |####################
  1129097.1 |####################
  1133504.3 |
  1137911.6 |
  1142318.9 |####################
  1146726.2 |
  1151133.5 |
  1155540.8 |
  1159948.1 |
  1164355.4 |####################
  1168762.7 |
  1173170.0 |####################
  1177577.2 |
  (1 below, 1 above range)

index_warm_rollover (n=15, range 1238713.8-20007437.4 ns)
  1238713.8 |########################################
  2177150.0 |
  3115586.2 |
  4054022.3 |
  4992458.5 |
  5930894.7 |
  6869330.9 |
  7807767.0 |
  8746203.2 |
  9684639.4 |###
  10623075.6 |
  11561511.8 |
  12499947.9 |
  13438384.1 |
  14376820.3 |
  15315256.5 |
  16253692.7 |
  17192128.8 |
  18130565.0 |
  19069001.2 |
  (1 below, 2 above range)

lint_open_bare (n=15, range 45991.3-128259.1 ns)
  45991.3 |########################################
  50104.7 |#############
  54218.1 |
  58331.5 |##########################
  62444.9 |
  66558.3 |#############
  70671.7 |##########################
  74785.1 |#############
  78898.5 |#############
  83011.8 |
  87125.2 |
  91238.6 |
  95352.0 |#############
  99465.4 |
  103578.8 |
  107692.2 |
  111805.6 |
  115919.0 |
  120032.4 |
  124145.7 |
  (1 below, 2 above range)

ref_check (n=15, range 61600083.8-82093568.7 ns)
  61600083.8 |########################################
  62624758.1 |##########################
  63649432.3 |
  64674106.6 |##########################
  65698780.8 |
  66723455.1 |
  67748129.3 |
  68772803.5 |##########################
  69797477.8 |
  70822152.0 |
  71846826.3 |
  72871500.5 |
  73896174.8 |
  74920849.0 |#############
  75945523.2 |#############
  76970197.5 |
  77994871.7 |#############
  79019546.0 |
  80044220.2 |
  81068894.5 |
  (1 below, 2 above range)

ref_index_warm (n=15, range 44789138.8-54675916.4 ns)
  44789138.8 |##########################
  45283477.7 |
  45777816.6 |#############
  46272155.5 |########################################
  46766494.4 |#############
  47260833.2 |
  47755172.1 |#############
  48249511.0 |#############
  48743849.9 |
  49238188.8 |
  49732527.6 |
  50226866.5 |
  50721205.4 |#############
  51215544.3 |#############
  51709883.2 |
  52204222.0 |
  52698560.9 |
  53192899.8 |
  53687238.7 |##########################
  54181577.6 |
  (1 below, 1 above range)

registry_check (n=15, range 1290946.5-2035108.1 ns)
  1290946.5 |####################
  1328154.5 |##########
  1365362.6 |########################################
  1402570.7 |
  1439778.8 |##########
  1476986.9 |
  1514194.9 |
  1551403.0 |
  1588611.1 |
  1625819.2 |
  1663027.3 |
  1700235.3 |
  1737443.4 |
  1774651.5 |
  1811859.6 |
  1849067.7 |
  1886275.7 |
  1923483.8 |
  1960691.9 |##############################
  1997900.0 |##########
  (2 below, 1 above range)

registry_index_warm (n=15, range 1214619.9-16084203.5 ns)
  1214619.9 |########################################
  1958099.1 |####
  2701578.2 |
  3445057.4 |
  4188536.6 |
  4932015.8 |
  5675495.0 |
  6418974.2 |
  7162453.3 |
  7905932.5 |####
  8649411.7 |
  9392890.9 |
  10136370.1 |
  10879849.2 |
  11623328.4 |
  12366807.6 |
  13110286.8 |
  13853766.0 |
  14597245.2 |
  15340724.4 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=336.7% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=5752.7% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=224.9% (high variance, measurements may be unstable)
- **cold_part_config**: worst_20/best_20 = 13.4x (possible bimodal distribution)
- **cold_part_config**: bridge=12.0% of algo (FFI overhead may distort results)
- **cold_part_gather**: CV=20.5% (high variance, measurements may be unstable)
- **cold_part_gather**: bridge=275.5% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=24.2% (high variance, measurements may be unstable)
- **cold_part_parse**: bridge=173.7% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=94.1% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 3.3x (possible bimodal distribution)
- **cold_part_read**: bridge=917.4% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=1120.3% of algo (FFI overhead may distort results)
- **index_cold**: CV=74.2% (high variance, measurements may be unstable)
- **index_cold**: worst_20/best_20 = 4.1x (possible bimodal distribution)
- **index_cold**: bridge=207.3% of algo (FFI overhead may distort results)
- **index_open**: CV=42.7% (high variance, measurements may be unstable)
- **index_open**: worst_20/best_20 = 3.4x (possible bimodal distribution)
- **index_open**: bridge=2468.7% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=1120.3% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=161.0% (high variance, measurements may be unstable)
- **index_warm_churned**: worst_20/best_20 = 7.2x (possible bimodal distribution)
- **index_warm_churned**: bridge=1543.3% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=169.2% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=158.5% (high variance, measurements may be unstable)
- **index_warm_rollover**: worst_20/best_20 = 16.2x (possible bimodal distribution)
- **index_warm_rollover**: bridge=165.6% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=41.4% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=6128.1% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=100.7% of algo (FFI overhead may distort results)
- **registry_check**: CV=20.2% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=141.3% (high variance, measurements may be unstable)
- **registry_index_warm**: worst_20/best_20 = 13.2x (possible bimodal distribution)
- **registry_index_warm**: bridge=94.8% of algo (FFI overhead may distort results)
