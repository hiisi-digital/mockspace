# registry-cold: the registry check from nothing and through a warm index

14 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### cold_part_close dominates: 198% faster than the next best (cold_part_read)

cold_part_close (17.81 us) leads cold_part_read (53.09 us) by 198%, a clear separation rather than a photo finish. CV 22.9%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_close beats baseline by 99% (significant)

cold_part_close is -1.67 ms (99%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### index_cold is an outlier: 791.6x slower than the field

index_cold (14.10 ms) is 791.6x the fastest (17.81 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### cold_part_close shows alternating (throttle bounce) (autocorr -0.67)

cold_part_close's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 791.6x the fastest

Fastest cold_part_close (17.81 us) to slowest index_cold (14.10 ms): 791.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### cold_part_gather is inconsistent: worst-20% is 18.5x its best-20%

cold_part_gather's best 20% of batches run at 223.36 us but its worst 20% at 4.13 ms (18.5x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: cold_part_close** at 17814.0 ns median (-98.9% vs baseline)
- 9 variants significantly faster than baseline
- 4 variants significantly slower than baseline
- Spread: 791.60x (fastest 17814.0 ns, slowest 14101520.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ef6ee4e4f4d7e5 |
| Counter frequency | 2100433268 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 557219ns | 534825ns | 488802ns | 538350ns | 682240ns | -76.85% |
| cold_part_close | 20093ns | 18722ns | 14046ns | 18691ns | 30347ns | -99.17% |
| cold_part_config | 391913ns | 348187ns | 299834ns | 355083ns | 594479ns | -83.72% |
| cold_part_gather | 1042218ns | 283859ns | 230709ns | 281467ns | 4135982ns | -56.69% |
| cold_part_parse | 270598ns | 241913ns | 226699ns | 244100ns | 393992ns | -88.76% |
| cold_part_read | 61351ns | 54474ns | 48895ns | 58093ns | 83579ns | -97.45% |
| cold_part_view | 105045ns | 94398ns | 90512ns | 100044ns | 134581ns | -95.64% |
| index_cold | 14457550ns | 14104574ns | 12770707ns | 14210343ns | 16886014ns | +500.73% |
| index_part_sources | 7996438ns | 7776223ns | 6119160ns | 7666335ns | 10864027ns | +232.26% |
| index_warm_open | 10415829ns | 9983738ns | 9041747ns | 10109156ns | 12709931ns | +332.79% |
| lint_open_bare | 76618ns | 74815ns | 58536ns | 72968ns | 105650ns | -96.82% |
| lint_open_index | 185308ns | 169846ns | 140104ns | 180454ns | 245070ns | -92.30% |
| registry_check | 2406659ns | 1683086ns | 1331894ns | 1861163ns | 5117912ns | base |
| registry_index_warm | 11019061ns | 10015195ns | 9646762ns | 10427880ns | 14164905ns | +357.86% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 554601ns | 484715ns | 680765ns | -76.94% | 0.000 |
| cold_part_close | 17990ns | 13580ns | 24434ns | -99.25% | 0.006 |
| cold_part_config | 387597ns | 299474ns | 590469ns | -83.88% | 0.000 |
| cold_part_gather | 1038106ns | 223359ns | 4133401ns | -56.83% | 0.000 |
| cold_part_parse | 268863ns | 226336ns | 390321ns | -88.82% | 0.000 |
| cold_part_read | 59917ns | 48263ns | 83254ns | -97.51% | 0.002 |
| cold_part_view | 102674ns | 89178ns | 129536ns | -95.73% | 0.001 |
| index_cold | 14454210ns | 12767907ns | 16880730ns | +501.09% | 0.000 |
| index_part_sources | 7984737ns | 6117141ns | 10860194ns | +232.05% | 0.000 |
| index_warm_open | 10413054ns | 9039356ns | 12707092ns | +333.03% | 0.000 |
| lint_open_bare | 73529ns | 55799ns | 102703ns | -96.94% | 0.001 |
| lint_open_index | 182388ns | 137232ns | 242078ns | -92.42% | 0.001 |
| registry_check | 2404673ns | 1331091ns | 5116154ns | base | 0.000 |
| registry_index_warm | 11016124ns | 9643585ns | 14162224ns | +358.11% | 0.000 |

## Performance model

- Peak throughput: **0.007 Gops/s** (cold_part_close; best 20% batches)
- Ops per call: 100

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 2.5% |
| cold_part_close | 0.006 | 76.2% |
| cold_part_config | 0.000 | 4.1% |
| cold_part_gather | 0.000 | 4.8% |
| cold_part_parse | 0.000 | 5.7% |
| cold_part_read | 0.002 | 25.6% |
| cold_part_view | 0.001 | 14.6% |
| index_cold | 0.000 | 0.1% |
| index_part_sources | 0.000 | 0.2% |
| index_warm_open | 0.000 | 0.1% |
| lint_open_bare | 0.001 | 19.5% |
| lint_open_index | 0.001 | 8.1% |
| registry_check | 0.000 | 0.8% |
| registry_index_warm | 0.000 | 0.1% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 557219ns | 557219ns | -76.85% |
| cold_part_close | 20093ns | 20093ns | -99.17% |
| cold_part_config | 391913ns | 391913ns | -83.72% |
| cold_part_gather | 1042218ns | 1042218ns | -56.69% |
| cold_part_parse | 270598ns | 270598ns | -88.76% |
| cold_part_read | 61351ns | 61351ns | -97.45% |
| cold_part_view | 105045ns | 105045ns | -95.64% |
| index_cold | 14457550ns | 14457550ns | +500.73% |
| index_part_sources | 7996438ns | 7996438ns | +232.26% |
| index_warm_open | 10415829ns | 10415829ns | +332.79% |
| lint_open_bare | 76618ns | 76618ns | -96.82% |
| lint_open_index | 185308ns | 185308ns | -92.30% |
| registry_check | 2406659ns | 2406659ns | base |
| registry_index_warm | 11019061ns | 11019061ns | +357.86% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 1681520ns | base | --- | [1428628, 1832807] | --- | --- | --- | --- |
| cold_part_check | 533414ns | -1122358.6ns (-66.7%) | [-1239166, -865857]ns | [510239, 559162] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 17814ns | -1668069.7ns (-99.2%) | [-3541699, -1369835]ns | [14005, 18924] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 332882ns | -1384831.5ns (-82.4%) | [-1517744, -909072]ns | [326817, 460754] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 282942ns | -1458931.4ns (-86.8%) | [-1595114, -1060653]ns | [255140, 290560] | YES | 0.0010 | 0.0010 | 0 |
| cold_part_parse | 237964ns | -1441201.8ns (-85.7%) | [-3335732, -1145816]ns | [230194, 273293] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 53086ns | -1627128.3ns (-96.8%) | [-3521486, -1376148]ns | [49267, 68350] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 93280ns | -1556062.0ns (-92.5%) | [-1741754, -1299004]ns | [90399, 117048] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 14101520ns | +12049511.9ns (+716.6%) | [+10531443, +14122362]ns | [13182576, 14648058] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 7773384ns | +5561485.0ns (+330.7%) | [+5086247, +6503848]ns | [6874689, 8351921] | YES | 0.0010 | 0.0010 | 0 |
| index_warm_open | 9980736ns | +8108681.4ns (+482.2%) | [+7585386, +8233433]ns | [9623178, 10798818] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_bare | 69719ns | -1617468.1ns (-96.2%) | [-3438933, -1327506]ns | [61221, 78054] | YES | 0.0001 | 0.0001 | 0 |
| lint_open_index | 166808ns | -1467128.8ns (-87.3%) | [-3405747, -1243163]ns | [162732, 208371] | YES | 0.0001 | 0.0001 | 0 |
| registry_index_warm | 10013040ns | +8333908.2ns (+495.6%) | [+7902971, +9772052]ns | [9751339, 11964371] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_part_sources | index_warm_open | lint_open_bare | lint_open_index | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 4756221ns | -89.2% | -99.6% | -93.1% | -94.2% | -95.0% | -98.9% | -97.6% | +196.5% | +37.6% | +134.5% | -98.6% | -96.6% | +105.0% |
| 1 | 2 | 1681520ns | -68.3% | -99.2% | -80.6% | -85.9% | -85.9% | -95.9% | -93.8% | +716.3% | +362.3% | +472.3% | -95.9% | -87.5% | +553.6% |
| 1 | 3 | 1376010ns | -60.8% | -98.6% | -62.2% | -79.0% | -77.3% | -96.4% | -93.4% | +1026.3% | +501.3% | +640.9% | -94.6% | -87.9% | +877.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.062 | ok |
| cold_part_close | -0.667 | HIGH- (thermal bounce) |
| cold_part_config | -0.169 | ok |
| cold_part_gather | -0.634 | HIGH- (thermal bounce) |
| cold_part_parse | -0.177 | ok |
| cold_part_read | -0.648 | HIGH- (thermal bounce) |
| cold_part_view | -0.026 | ok |
| index_cold | -0.293 | moderate- |
| index_part_sources | -0.037 | ok |
| index_warm_open | -0.410 | moderate- |
| lint_open_bare | -0.001 | ok |
| lint_open_index | -0.663 | HIGH- (thermal bounce) |
| registry_check | -0.122 | ok |
| registry_index_warm | -0.024 | ok |

**Consistency summary:**

- **cold_part_check**: won 3/3, lost 0/3
- **cold_part_close**: won 3/3, lost 0/3
- **cold_part_config**: won 3/3, lost 0/3
- **cold_part_gather**: won 3/3, lost 0/3
- **cold_part_parse**: won 3/3, lost 0/3
- **cold_part_read**: won 3/3, lost 0/3
- **cold_part_view**: won 3/3, lost 0/3
- **index_cold**: won 0/3, lost 3/3
- **index_part_sources**: won 0/3, lost 3/3
- **index_warm_open**: won 0/3, lost 3/3
- **lint_open_bare**: won 3/3, lost 0/3
- **lint_open_index**: won 3/3, lost 0/3
- **registry_index_warm**: won 0/3, lost 3/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 2040267.9ns | 554600.7ns | 367.9% | HIGH |
| cold_part_close | 5123498.4ns | 17990.4ns | 28479.1% | HIGH |
| cold_part_config | 62688.8ns | 387597.0ns | 16.2% | HIGH |
| cold_part_gather | 836522.0ns | 1038105.6ns | 80.6% | HIGH |
| cold_part_parse | 452093.9ns | 268862.9ns | 168.2% | HIGH |
| cold_part_read | 340351.5ns | 59917.0ns | 568.0% | HIGH |
| cold_part_view | 4715826.7ns | 102673.7ns | 4593.0% | HIGH |
| index_cold | 12284577.3ns | 14454210.4ns | 85.0% | HIGH |
| index_part_sources | 432045.2ns | 7984737.0ns | 5.4% | HIGH |
| index_warm_open | 11669345.5ns | 10413054.1ns | 112.1% | HIGH |
| lint_open_bare | 15419581.2ns | 73528.7ns | 20970.8% | HIGH |
| lint_open_index | 22065150.6ns | 182387.5ns | 12098.0% | HIGH |
| registry_check | 453.5ns | 2404672.9ns | 0.0% |  |
| registry_index_warm | 12570730.3ns | 11016124.4ns | 114.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 484715.3-680764.6 ns)
  484715.3 |##########
  494517.8 |
  504320.3 |########################################
  514122.7 |
  523925.2 |####################
  533727.6 |####################
  543530.1 |
  553332.6 |##########
  563135.0 |
  572937.5 |##########
  582740.0 |
  592542.4 |
  602344.9 |##########
  612147.3 |
  621949.8 |
  631752.3 |
  641554.7 |
  651357.2 |
  661159.6 |
  670962.1 |
  (1 below, 2 above range)

cold_part_close (n=15, range 13579.6-24434.1 ns)
  13579.6 |########################################
  14122.3 |
  14665.0 |
  15207.7 |
  15750.5 |
  16293.2 |
  16835.9 |#############
  17378.7 |########################################
  17921.4 |
  18464.1 |##########################
  19006.8 |
  19549.6 |#############
  20092.3 |#############
  20635.0 |
  21177.7 |
  21720.5 |
  22263.2 |
  22805.9 |
  23348.6 |
  23891.4 |
  (2 below, 2 above range)

cold_part_config (n=15, range 299474.1-590468.9 ns)
  299474.1 |
  314023.9 |########################################
  328573.6 |########
  343123.4 |########################
  357673.1 |
  372222.8 |
  386772.6 |
  401322.3 |
  415872.1 |
  430421.8 |
  444971.5 |
  459521.3 |########
  474071.0 |
  488620.8 |
  503170.5 |
  517720.2 |########
  532270.0 |
  546819.7 |########
  561369.5 |
  575919.2 |
  (2 below, 1 above range)

cold_part_gather (n=15, range 223358.5-4133401.0 ns)
  223358.5 |########################################
  418860.7 |
  614362.8 |
  809864.9 |
  1005367.0 |
  1200869.1 |
  1396371.3 |
  1591873.4 |
  1787375.5 |
  1982877.6 |
  2178379.8 |
  2373881.9 |
  2569384.0 |
  2764886.1 |
  2960388.2 |
  3155890.4 |
  3351392.5 |
  3546894.6 |
  3742396.7 |
  3937898.8 |
  (2 below, 1 above range)

cold_part_parse (n=15, range 226336.4-390320.8 ns)
  226336.4 |########################################
  234535.6 |####################
  242734.8 |####################
  250934.0 |##########
  259133.3 |
  267332.5 |##########
  275531.7 |
  283730.9 |
  291930.1 |
  300129.4 |
  308328.6 |##########
  316527.8 |##########
  324727.0 |
  332926.2 |
  341125.5 |
  349324.7 |
  357523.9 |
  365723.1 |
  373922.4 |
  382121.6 |
  (2 below, 1 above range)

cold_part_read (n=15, range 48263.4-83254.0 ns)
  48263.4 |########################################
  50012.9 |#############
  51762.4 |##########################
  53512.0 |##########################
  55261.5 |
  57011.0 |
  58760.6 |
  60510.1 |
  62259.6 |
  64009.2 |
  65758.7 |
  67508.2 |#############
  69257.8 |
  71007.3 |
  72756.8 |#############
  74506.4 |#############
  76255.9 |
  78005.4 |
  79755.0 |
  81504.5 |
  (2 below, 2 above range)

cold_part_view (n=15, range 89177.6-129535.8 ns)
  89177.6 |########################################
  91195.5 |########
  93213.4 |################
  95231.3 |
  97249.2 |
  99267.1 |
  101285.0 |
  103302.9 |########
  105320.9 |
  107338.8 |
  109356.7 |
  111374.6 |########
  113392.5 |
  115410.4 |########
  117428.3 |
  119446.2 |
  121464.2 |########
  123482.1 |
  125500.0 |########
  127517.9 |
  (1 below, 1 above range)

index_cold (n=15, range 12767907.4-16880730.4 ns)
  12767907.4 |########################################
  12973548.6 |
  13179189.7 |####################
  13384830.9 |
  13590472.0 |########################################
  13796113.2 |
  14001754.3 |########################################
  14207395.5 |####################
  14413036.6 |####################
  14618677.8 |####################
  14824318.9 |
  15029960.1 |
  15235601.2 |
  15441242.4 |####################
  15646883.5 |
  15852524.7 |
  16058165.8 |####################
  16263807.0 |
  16469448.1 |####################
  16675089.3 |
  (1 below, 1 above range)

index_part_sources (n=15, range 6117141.0-10860194.2 ns)
  6117141.0 |#############
  6354293.6 |#############
  6591446.3 |
  6828599.0 |########################################
  7065751.6 |#############
  7302904.3 |
  7540056.9 |#############
  7777209.6 |
  8014362.3 |#############
  8251514.9 |########################################
  8488667.6 |#############
  8725820.3 |
  8962972.9 |
  9200125.6 |
  9437278.3 |
  9674430.9 |
  9911583.6 |#############
  10148736.2 |
  10385888.9 |
  10623041.6 |
  (1 below, 1 above range)

index_warm_open (n=15, range 9039356.4-12707091.5 ns)
  9039356.4 |
  9222743.1 |########################################
  9406129.9 |####################
  9589516.6 |########################################
  9772903.4 |####################
  9956290.2 |########################################
  10139676.9 |####################
  10323063.7 |
  10506450.4 |
  10689837.2 |####################
  10873223.9 |
  11056610.7 |####################
  11239997.5 |
  11423384.2 |
  11606771.0 |
  11790157.7 |
  11973544.5 |########################################
  12156931.3 |
  12340318.0 |
  12523704.8 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 55798.5-102703.4 ns)
  55798.5 |
  58143.8 |########################################
  60489.0 |####################
  62834.3 |
  65179.5 |####################
  67524.7 |########################################
  69870.0 |####################
  72215.2 |####################
  74560.5 |
  76905.7 |########################################
  79250.9 |
  81596.2 |
  83941.4 |####################
  86286.7 |
  88631.9 |
  90977.2 |####################
  93322.4 |
  95667.6 |
  98012.9 |
  100358.1 |
  (2 below, 1 above range)

lint_open_index (n=15, range 137231.6-242078.1 ns)
  137231.6 |
  142474.0 |#############
  147716.3 |
  152958.6 |
  158200.9 |##########################
  163443.2 |########################################
  168685.6 |#############
  173927.9 |
  179170.2 |
  184412.5 |
  189654.9 |#############
  194897.2 |
  200139.5 |
  205381.8 |##########################
  210624.2 |
  215866.5 |
  221108.8 |
  226351.1 |
  231593.5 |
  236835.8 |#############
  (2 below, 2 above range)

registry_check (n=15, range 1331091.0-5116154.3 ns)
  1331091.0 |########################################
  1520344.2 |########################################
  1709597.4 |########################################
  1898850.5 |
  2088103.7 |
  2277356.9 |
  2466610.0 |
  2655863.2 |
  2845116.4 |
  3034369.5 |
  3223622.7 |
  3412875.8 |#############
  3602129.0 |
  3791382.2 |
  3980635.3 |
  4169888.5 |
  4359141.7 |
  4548394.8 |
  4737648.0 |##########################
  4926901.2 |
  (2 below, 1 above range)

registry_index_warm (n=15, range 9643584.5-14162224.2 ns)
  9643584.5 |########################################
  9869516.5 |################
  10095448.5 |########
  10321380.5 |
  10547312.5 |
  10773244.5 |########
  10999176.4 |
  11225108.4 |
  11451040.4 |########
  11676972.4 |
  11902904.4 |########
  12128836.4 |
  12354768.4 |
  12580700.3 |
  12806632.3 |
  13032564.3 |
  13258496.3 |########
  13484428.3 |
  13710360.3 |
  13936292.2 |########
  (1 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: bridge=358.4% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=22.7% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=5565.6% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=29.3% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=14.6% of algo (FFI overhead may distort results)
- **cold_part_gather**: CV=276.2% (high variance, measurements may be unstable)
- **cold_part_gather**: worst_20/best_20 = 18.5x (possible bimodal distribution)
- **cold_part_gather**: bridge=239.2% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=28.8% (high variance, measurements may be unstable)
- **cold_part_parse**: bridge=175.2% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=23.1% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=614.0% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=1160.8% of algo (FFI overhead may distort results)
- **index_cold**: bridge=83.4% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=24.1% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=110.4% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=25.3% (high variance, measurements may be unstable)
- **lint_open_bare**: bridge=21272.0% of algo (FFI overhead may distort results)
- **lint_open_index**: CV=20.2% (high variance, measurements may be unstable)
- **lint_open_index**: bridge=12849.1% of algo (FFI overhead may distort results)
- **registry_check**: CV=61.2% (high variance, measurements may be unstable)
- **registry_check**: worst_20/best_20 = 3.8x (possible bimodal distribution)
- **registry_index_warm**: bridge=101.2% of algo (FFI overhead may distort results)
