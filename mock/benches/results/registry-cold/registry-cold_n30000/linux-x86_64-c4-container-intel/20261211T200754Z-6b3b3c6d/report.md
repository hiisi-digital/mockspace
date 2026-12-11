# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 315% faster than the next best (cold_part_config)

lint_open_bare (65.25 us) leads cold_part_config (270.87 us) by 315%, a clear separation rather than a photo finish. CV 418.2%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -461.90 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 40126.8x slower than the field

ref_check (2618.35 ms) is 40126.8x the fastest (65.25 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_bare is fastest but the noisiest (CV 418.2%)

lint_open_bare wins on median (65.25 us) yet has the highest variance (CV 418.2%), while cold_part_parse is the steadiest (CV 6.3%, 79.21 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### index_cold shows alternating (throttle bounce) (autocorr -0.63)

index_cold's per-pass series has lag-1 autocorrelation -0.63, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 40126.8x the fastest

Fastest lint_open_bare (65.25 us) to slowest ref_check (2618.35 ms): 40126.8x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 8.2x its best-20%

lint_open_bare's best 20% of batches run at 55.21 us but its worst 20% at 453.59 us (8.2x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 65252.0 ns median (-100.0% vs baseline)
- 14 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 40126.79x (fastest 65252.0 ns, slowest 2618353125.4 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04d84ee3c32b9 |
| Counter frequency | 2300289928 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 134374024ns | 134249015ns | 122380443ns | 132030948ns | 153396831ns | -72.05% |
| cold_part_close | 14409380ns | 12681116ns | 11292686ns | 13041407ns | 21629991ns | -97.00% |
| cold_part_config | 292789ns | 279476ns | 256364ns | 281101ns | 364278ns | -99.94% |
| cold_part_gather | 113689172ns | 106016803ns | 96641099ns | 109367942ns | 143700932ns | -76.35% |
| cold_part_parse | 81430054ns | 79225910ns | 77361881ns | 79878216ns | 90153741ns | -83.06% |
| cold_part_read | 3444378ns | 3008177ns | 2811019ns | 3205565ns | 4794174ns | -99.28% |
| cold_part_view | 55539935ns | 58252604ns | 46962681ns | 55091731ns | 65461800ns | -88.45% |
| index_cold | 493338658ns | 462632614ns | 406036827ns | 482711470ns | 612522052ns | +2.63% |
| index_open | 6819583ns | 6426082ns | 6004883ns | 6618954ns | 8236168ns | -98.58% |
| index_part_sources | 1066728ns | 1064322ns | 784646ns | 1055746ns | 1381758ns | -99.78% |
| index_warm_churned | 342186932ns | 321561802ns | 306505946ns | 322180771ns | 437886402ns | -28.81% |
| index_warm_open | 359672749ns | 318431541ns | 294067250ns | 323467330ns | 533894507ns | -25.17% |
| index_warm_rollover | 369250394ns | 357570105ns | 328102215ns | 356411478ns | 448915322ns | -23.18% |
| lint_open_bare | 145860ns | 70052ns | 59704ns | 70542ns | 457971ns | -99.97% |
| ref_check | 2666867121ns | 2618355270ns | 2389606849ns | 2657354484ns | 2972665305ns | +454.81% |
| ref_index_warm | 425011408ns | 394483544ns | 345584100ns | 412181177ns | 542929410ns | -11.58% |
| registry_check | 480680476ns | 461970551ns | 400300876ns | 469703864ns | 593989912ns | base |
| registry_index_warm | 381784175ns | 374210674ns | 328544464ns | 368221540ns | 475711793ns | -20.57% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 134366392ns | 122376835ns | 153385383ns | -72.05% | 0.000 |
| cold_part_close | 14402930ns | 11284774ns | 21625492ns | -97.00% | 0.002 |
| cold_part_config | 290465ns | 256074ns | 359518ns | -99.94% | 0.103 |
| cold_part_gather | 113679996ns | 96636679ns | 143696783ns | -76.35% | 0.000 |
| cold_part_parse | 81423769ns | 77354961ns | 90150487ns | -83.06% | 0.000 |
| cold_part_read | 3439835ns | 2808343ns | 4787902ns | -99.28% | 0.009 |
| cold_part_view | 55531810ns | 46952880ns | 65456615ns | -88.45% | 0.001 |
| index_cold | 493335362ns | 406034008ns | 612518686ns | +2.63% | 0.000 |
| index_open | 6815383ns | 6001015ns | 8231937ns | -98.58% | 0.004 |
| index_part_sources | 1063734ns | 784169ns | 1377138ns | -99.78% | 0.028 |
| index_warm_churned | 342183017ns | 306501792ns | 437882138ns | -28.81% | 0.000 |
| index_warm_open | 359669009ns | 294063944ns | 533890407ns | -25.17% | 0.000 |
| index_warm_rollover | 369246467ns | 328098825ns | 448910556ns | -23.18% | 0.000 |
| lint_open_bare | 141389ns | 55215ns | 453586ns | -99.97% | 0.212 |
| ref_check | 2666860384ns | 2389602890ns | 2972661041ns | +454.82% | 0.000 |
| ref_index_warm | 425007183ns | 345580535ns | 542925564ns | -11.58% | 0.000 |
| registry_check | 480672792ns | 400291693ns | 593980011ns | base | 0.000 |
| registry_index_warm | 381779195ns | 328539643ns | 475706498ns | -20.57% | 0.000 |

## Performance model

- Peak throughput: **0.543 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.0% |
| cold_part_close | 0.002 | 0.4% |
| cold_part_config | 0.111 | 20.4% |
| cold_part_gather | 0.000 | 0.1% |
| cold_part_parse | 0.000 | 0.1% |
| cold_part_read | 0.010 | 1.8% |
| cold_part_view | 0.001 | 0.1% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.005 | 0.9% |
| index_part_sources | 0.028 | 5.2% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.460 | 84.6% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 134374024ns | 134374024ns | -72.05% |
| cold_part_close | 14409380ns | 14409380ns | -97.00% |
| cold_part_config | 292789ns | 292789ns | -99.94% |
| cold_part_gather | 113689172ns | 113689172ns | -76.35% |
| cold_part_parse | 81430054ns | 81430054ns | -83.06% |
| cold_part_read | 3444378ns | 3444378ns | -99.28% |
| cold_part_view | 55539935ns | 55539935ns | -88.45% |
| index_cold | 493338658ns | 493338658ns | +2.63% |
| index_open | 6819583ns | 6819583ns | -98.58% |
| index_part_sources | 1066728ns | 1066728ns | -99.78% |
| index_warm_churned | 342186932ns | 342186932ns | -28.81% |
| index_warm_open | 359672749ns | 359672749ns | -25.17% |
| index_warm_rollover | 369250394ns | 369250394ns | -23.18% |
| lint_open_bare | 145860ns | 145860ns | -99.97% |
| ref_check | 2666867121ns | 2666867121ns | +454.81% |
| ref_index_warm | 425011408ns | 425011408ns | -11.58% |
| registry_check | 480680476ns | 480680476ns | base |
| registry_index_warm | 381784175ns | 381784175ns | -20.57% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 461967182ns | base | --- | [404779718, 550443812] | --- | --- | --- | --- |
| cold_part_check | 134227776ns | -336226396.3ns (-72.8%) | [-404155063, -274944895]ns | [123484320, 138384221] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 12678462ns | -438894408.3ns (-95.0%) | [-539185391, -397772022]ns | [11835611, 20307121] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 270872ns | -461663951.0ns (-99.9%) | [-525030008, -410156947]ns | [257845, 311864] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 106011219ns | -358869512.9ns (-77.7%) | [-384663092, -303002834]ns | [102526734, 120833184] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 79212366ns | -382309436.0ns (-82.8%) | [-466402628, -330867811]ns | [78986108, 84041184] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 3006096ns | -457223159.9ns (-99.0%) | [-547520852, -408186316]ns | [2998808, 3560615] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 58249709ns | -403223055.3ns (-87.3%) | [-460125974, -352200775]ns | [49908337, 65215898] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 462627311ns | no significant difference | [-66954175, +162902094]ns | [415089646, 604689926] | no | 1.0000 | 1.0000 | 0 |
| index_open | 6422726ns | -455544455.6ns (-98.6%) | [-517566139, -404971186]ns | [6149202, 7006584] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 1056024ns | -460893180.1ns (-99.8%) | [-524279083, -409673921]ns | [809761, 1090750] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 321558020ns | -101935207.1ns (-22.1%) | [-234709448, -61717200]ns | [309930268, 346932365] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_open | 318426824ns | -151393169.8ns (-32.8%) | [-206264424, -92896171]ns | [307433850, 337898841] | YES | 0.0011 | 0.0010 | 0 |
| index_warm_rollover | 357566815ns | -117831603.8ns (-25.5%) | [-213380507, -51480365]ns | [337063306, 368455401] | YES | 0.0011 | 0.0010 | 0 |
| lint_open_bare | 65252ns | -461899151.7ns (-100.0%) | [-525219467, -410951485]ns | [57068, 68030] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 2618353125ns | +2122598815.2ns (+459.5%) | [+2051215441, +2449300745]ns | [2430628264, 2860317278] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 394481047ns | no significant difference | [-120977690, +44520633]ns | [350880559, 468766990] | no | 0.3206 | 0.3018 | 0 |
| registry_index_warm | 374205216ns | -82485642.1ns (-17.9%) | [-149991689, -36811318]ns | [338762164, 379481540] | YES | 0.0011 | 0.0010 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 486485026ns | -74.6% | -95.8% | -99.9% | -78.8% | -83.8% | -99.3% | -86.6% | -4.9% | -98.7% | -99.8% | -28.7% | -36.8% | -24.3% | -100.0% | +448.2% | -3.6% | -22.0% |
| 1 | 2 | 404779718ns | -66.8% | -96.9% | -99.9% | -74.7% | -80.4% | -99.3% | -85.5% | +49.4% | -98.3% | -99.7% | -20.4% | -21.5% | -11.2% | -100.0% | +606.6% | +0.5% | -7.6% |
| 1 | 3 | 550443812ns | -74.9% | -97.8% | -100.0% | -78.0% | -84.7% | -99.5% | -90.9% | -24.6% | -98.8% | -99.9% | -43.7% | -38.6% | -38.8% | -100.0% | +341.6% | -36.3% | -38.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.041 | ok |
| cold_part_close | -0.122 | ok |
| cold_part_config | -0.055 | ok |
| cold_part_gather | -0.183 | ok |
| cold_part_parse | -0.144 | ok |
| cold_part_read | -0.160 | ok |
| cold_part_view | -0.006 | ok |
| index_cold | -0.628 | HIGH- (thermal bounce) |
| index_open | -0.404 | moderate- |
| index_part_sources | -0.106 | ok |
| index_warm_churned | -0.025 | ok |
| index_warm_open | -0.024 | ok |
| index_warm_rollover | -0.039 | ok |
| lint_open_bare | -0.043 | ok |
| ref_check | -0.466 | moderate- |
| ref_index_warm | -0.001 | ok |
| registry_check | -0.539 | HIGH- (thermal bounce) |
| registry_index_warm | -0.103 | ok |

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
- **index_warm_open**: won 3/3, lost 0/3
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 2/3, lost 1/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 310259395.7ns | 134366391.7ns | 230.9% | HIGH |
| cold_part_close | 234701290.5ns | 14402930.1ns | 1629.5% | HIGH |
| cold_part_config | 853087.5ns | 290465.0ns | 293.7% | HIGH |
| cold_part_gather | 167365606.4ns | 113679996.3ns | 147.2% | HIGH |
| cold_part_parse | 28981450.3ns | 81423768.9ns | 35.6% | HIGH |
| cold_part_read | 439346.1ns | 3439835.4ns | 12.8% | HIGH |
| cold_part_view | 320238874.2ns | 55531809.8ns | 576.7% | HIGH |
| index_cold | 395037977.8ns | 493335362.0ns | 80.1% | HIGH |
| index_open | 684486981.9ns | 6815382.6ns | 10043.3% | HIGH |
| index_part_sources | 428157.8ns | 1063734.4ns | 40.3% | HIGH |
| index_warm_churned | 4258150858.2ns | 342183017.1ns | 1244.4% | HIGH |
| index_warm_open | 389726886.8ns | 359669009.3ns | 108.4% | HIGH |
| index_warm_rollover | 462013958.6ns | 369246467.5ns | 125.1% | HIGH |
| lint_open_bare | 735351845.0ns | 141389.2ns | 520090.7% | HIGH |
| ref_check | 1693.8ns | 2666860384.0ns | 0.0% |  |
| ref_index_warm | 443666722.9ns | 425007182.8ns | 104.4% | HIGH |
| registry_check | 2039.4ns | 480672792.1ns | 0.0% |  |
| registry_index_warm | 397279571.1ns | 381779194.8ns | 104.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 122376835.4-153385383.0 ns)
  122376835.4 |########################################
  123927262.8 |#############
  125477690.1 |#############
  127028117.5 |
  128578544.9 |#############
  130128972.3 |
  131679399.7 |
  133229827.0 |#############
  134780254.4 |#############
  136330681.8 |#############
  137881109.2 |##########################
  139431536.6 |
  140981964.0 |
  142532391.3 |
  144082818.7 |
  145633246.1 |
  147183673.5 |#############
  148734100.9 |
  150284528.3 |
  151834955.7 |#############
  (1 below, 1 above range)

cold_part_close (n=15, range 11284774.3-21625491.6 ns)
  11284774.3 |##########################
  11801810.2 |##########################
  12318846.1 |########################################
  12835881.9 |##########################
  13352917.8 |
  13869953.7 |
  14386989.5 |
  14904025.4 |
  15421061.2 |
  15938097.1 |
  16455133.0 |
  16972168.8 |
  17489204.7 |#############
  18006240.6 |
  18523276.4 |
  19040312.3 |
  19557348.1 |
  20074384.0 |#############
  20591419.9 |
  21108455.7 |#############
  (2 below, 1 above range)

cold_part_config (n=15, range 256073.8-359518.3 ns)
  256073.8 |########################################
  261246.0 |##########################
  266418.2 |##########################
  271590.5 |
  276762.7 |#############
  281934.9 |
  287107.1 |
  292279.4 |#############
  297451.6 |
  302623.8 |#############
  307796.0 |##########################
  312968.3 |
  318140.5 |
  323312.7 |
  328484.9 |
  333657.2 |
  338829.4 |
  344001.6 |#############
  349173.8 |
  354346.0 |
  (1 below, 1 above range)

cold_part_gather (n=15, range 96636678.6-143696782.8 ns)
  96636678.6 |
  98989683.8 |##########
  101342689.0 |########################################
  103695694.2 |##########
  106048699.4 |
  108401704.7 |##########
  110754709.9 |
  113107715.1 |
  115460720.3 |
  117813725.5 |##########
  120166730.7 |####################
  122519735.9 |
  124872741.1 |
  127225746.4 |##########
  129578751.6 |
  131931756.8 |
  134284762.0 |
  136637767.2 |
  138990772.4 |
  141343777.6 |
  (2 below, 2 above range)

cold_part_parse (n=15, range 77354961.2-90150487.1 ns)
  77354961.2 |########################################
  77994737.5 |#############
  78634513.8 |########################################
  79274290.1 |##########################
  79914066.4 |
  80553842.7 |
  81193619.0 |
  81833395.3 |
  82473171.6 |#############
  83112947.9 |
  83752724.2 |#############
  84392500.5 |
  85032276.8 |#############
  85672053.1 |
  86311829.4 |
  86951605.7 |
  87591382.0 |
  88231158.2 |
  88870934.5 |
  89510710.8 |#############
  (1 below, 1 above range)

cold_part_read (n=15, range 2808343.4-4787901.6 ns)
  2808343.4 |################
  2907321.3 |########################################
  3006299.2 |
  3105277.1 |########
  3204255.0 |
  3303232.9 |
  3402210.8 |
  3501188.7 |################
  3600166.6 |########
  3699144.6 |########
  3798122.5 |
  3897100.4 |
  3996078.3 |
  4095056.2 |
  4194034.1 |
  4293012.0 |
  4391989.9 |
  4490967.8 |
  4589945.7 |
  4688923.7 |########
  (1 below, 1 above range)

cold_part_view (n=15, range 46952880.2-65456615.1 ns)
  46952880.2 |
  47878066.9 |#############
  48803253.7 |#############
  49728440.4 |##########################
  50653627.2 |#############
  51578813.9 |
  52504000.7 |
  53429187.4 |
  54354374.1 |
  55279560.9 |
  56204747.6 |
  57129934.4 |
  58055121.1 |########################################
  58980307.9 |#############
  59905494.6 |
  60830681.3 |#############
  61755868.1 |
  62681054.8 |
  63606241.6 |
  64531428.3 |##########################
  (2 below, 1 above range)

index_cold (n=15, range 406034008.2-612518685.5 ns)
  406034008.2 |########################################
  416358242.0 |#############
  426682475.9 |#############
  437006709.8 |#############
  447330943.6 |
  457655177.5 |#############
  467979411.4 |
  478303645.2 |
  488627879.1 |
  498952113.0 |##########################
  509276346.8 |
  519600580.7 |
  529924814.6 |
  540249048.4 |
  550573282.3 |
  560897516.2 |
  571221750.0 |#############
  581545983.9 |
  591870217.8 |#############
  602194451.6 |##########################
  (1 below, 1 above range)

index_open (n=15, range 6001014.6-8231936.9 ns)
  6001014.6 |########################################
  6112560.7 |#############
  6224106.9 |
  6335653.0 |##########################
  6447199.1 |
  6558745.2 |
  6670291.3 |#############
  6781837.4 |
  6893383.6 |#############
  7004929.7 |#############
  7116475.8 |
  7228021.9 |
  7339568.0 |
  7451114.1 |
  7562660.2 |
  7674206.4 |#############
  7785752.5 |
  7897298.6 |#############
  8008844.7 |
  8120390.8 |#############
  (2 below, 1 above range)

index_part_sources (n=15, range 784169.2-1377137.7 ns)
  784169.2 |##########################
  813817.6 |
  843466.0 |
  873114.4 |
  902762.9 |
  932411.3 |
  962059.7 |#############
  991708.1 |########################################
  1021356.6 |
  1051005.0 |########################################
  1080653.4 |#############
  1110301.8 |
  1139950.3 |
  1169598.7 |
  1199247.1 |#############
  1228895.5 |
  1258544.0 |
  1288192.4 |
  1317840.8 |##########################
  1347489.2 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 306501792.2-437882137.9 ns)
  306501792.2 |########################################
  313070809.5 |########
  319639826.8 |########################
  326208844.1 |
  332777861.3 |########
  339346878.6 |
  345915895.9 |########
  352484913.2 |
  359053930.5 |
  365622947.8 |
  372191965.1 |########
  378760982.3 |
  385329999.6 |
  391899016.9 |
  398468034.2 |
  405037051.5 |
  411606068.8 |
  418175086.0 |
  424744103.3 |
  431313120.6 |
  (1 below, 2 above range)

index_warm_open (n=15, range 294063943.9-533890407.0 ns)
  294063943.9 |##########################
  306055267.1 |########################################
  318046590.2 |#############
  330037913.4 |########################################
  342029236.5 |#############
  354020559.7 |##########################
  366011882.8 |
  378003206.0 |
  389994529.1 |
  401985852.3 |
  413977175.5 |
  425968498.6 |
  437959821.8 |
  449951144.9 |
  461942468.1 |
  473933791.2 |
  485925114.4 |
  497916437.5 |
  509907760.7 |
  521899083.8 |
  (2 below, 1 above range)

index_warm_rollover (n=15, range 328098825.3-448910555.9 ns)
  328098825.3 |##########################
  334139411.9 |#############
  340179998.4 |#############
  346220584.9 |
  352261171.5 |########################################
  358301758.0 |##########################
  364342344.5 |##########################
  370382931.0 |
  376423517.6 |#############
  382464104.1 |#############
  388504690.6 |
  394545277.2 |
  400585863.7 |
  406626450.2 |
  412667036.8 |
  418707623.3 |
  424748209.8 |
  430788796.3 |
  436829382.9 |
  442869969.4 |
  (1 below, 1 above range)

lint_open_bare (n=15, range 55214.6-453586.2 ns)
  55214.6 |########################################
  75133.1 |###
  95051.7 |
  114970.3 |###
  134888.9 |
  154807.5 |
  174726.1 |
  194644.6 |
  214563.2 |
  234481.8 |
  254400.4 |
  274319.0 |
  294237.5 |
  314156.1 |
  334074.7 |
  353993.3 |
  373911.9 |
  393830.5 |
  413749.0 |
  433667.6 |
  (1 below, 1 above range)

ref_check (n=15, range 2389602890.3-2972661040.6 ns)
  2389602890.3 |####################
  2418755797.8 |####################
  2447908705.4 |
  2477061612.9 |
  2506214520.4 |####################
  2535367427.9 |########################################
  2564520335.4 |####################
  2593673242.9 |####################
  2622826150.5 |
  2651979058.0 |####################
  2681131965.5 |
  2710284873.0 |
  2739437780.5 |
  2768590688.0 |####################
  2797743595.5 |
  2826896503.1 |####################
  2856049410.6 |####################
  2885202318.1 |
  2914355225.6 |####################
  2943508133.1 |####################
  (1 below, 1 above range)

ref_index_warm (n=15, range 345580535.0-542925563.9 ns)
  345580535.0 |##########################
  355447786.4 |#############
  365315037.9 |
  375182289.3 |#############
  385049540.8 |########################################
  394916792.2 |
  404784043.6 |#############
  414651295.1 |
  424518546.5 |
  434385798.0 |
  444253049.4 |
  454120300.9 |#############
  463987552.3 |##########################
  473854803.8 |
  483722055.2 |
  493589306.7 |
  503456558.1 |
  513323809.6 |#############
  523191061.0 |
  533058312.5 |#############
  (1 below, 1 above range)

registry_check (n=15, range 400291693.1-593980011.2 ns)
  400291693.1 |####################
  409976109.0 |########################################
  419660524.9 |
  429344940.8 |
  439029356.7 |########################################
  448713772.6 |
  458398188.5 |####################
  468082604.4 |
  477767020.3 |########################################
  487451436.2 |
  497135852.1 |
  506820268.1 |
  516504684.0 |####################
  526189099.9 |
  535873515.8 |
  545557931.7 |####################
  555242347.6 |
  564926763.5 |####################
  574611179.4 |
  584295595.3 |####################
  (2 below, 1 above range)

registry_index_warm (n=15, range 328539643.5-475706498.1 ns)
  328539643.5 |
  335897986.2 |######
  343256328.9 |
  350614671.7 |######
  357973014.4 |####################
  365331357.1 |
  372689699.9 |########################################
  380048042.6 |
  387406385.3 |
  394764728.1 |
  402123070.8 |
  409481413.5 |
  416839756.2 |
  424198099.0 |
  431556441.7 |
  438914784.4 |
  446273127.2 |
  453631469.9 |
  460989812.6 |
  468348155.4 |
  (2 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=230.7% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=27.3% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1713.8% of algo (FFI overhead may distort results)
- **cold_part_config**: bridge=299.8% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=158.8% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=37.0% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=24.0% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=14.2% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=595.7% of algo (FFI overhead may distort results)
- **index_cold**: bridge=83.9% of algo (FFI overhead may distort results)
- **index_open**: bridge=10624.0% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=36.4% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1284.7% of algo (FFI overhead may distort results)
- **index_warm_open**: CV=38.8% (high variance, measurements may be unstable)
- **index_warm_open**: bridge=121.9% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=125.2% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=193.0% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 8.2x (possible bimodal distribution)
- **lint_open_bare**: bridge=1108755.9% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=112.8% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=101.8% of algo (FFI overhead may distort results)
