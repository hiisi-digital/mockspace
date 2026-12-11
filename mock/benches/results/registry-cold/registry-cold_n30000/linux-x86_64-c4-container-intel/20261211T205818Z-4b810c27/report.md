# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 73% faster than the next best (cold_part_config)

lint_open_bare (164.97 us) leads cold_part_config (285.16 us) by 73%, a clear separation rather than a photo finish. CV 564.3%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### cold_part_config beats baseline by 100% (significant)

cold_part_config is -399.41 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 15245.3x slower than the field

ref_check (2515.04 ms) is 15245.3x the fastest (164.97 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_bare is fastest but the noisiest (CV 564.3%)

lint_open_bare wins on median (164.97 us) yet has the highest variance (CV 564.3%), while index_part_sources is the steadiest (CV 3.8%, 763.67 us).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### index_warm_rollover shows alternating (throttle bounce) (autocorr -0.65)

index_warm_rollover's per-pass series has lag-1 autocorrelation -0.65, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 15245.3x the fastest

Fastest lint_open_bare (164.97 us) to slowest ref_check (2515.04 ms): 15245.3x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 47.1x its best-20%

lint_open_bare's best 20% of batches run at 47.88 us but its worst 20% at 2.26 ms (47.1x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 164971.1 ns median (-100.0% vs baseline)
- 14 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 15245.34x (fastest 164971.1 ns, slowest 2515040774.3 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f05037b8e769c3 |
| Counter frequency | 2300214458 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 129872350ns | 121399212ns | 117244928ns | 125271264ns | 156303029ns | -67.44% |
| cold_part_close | 17004814ns | 16138276ns | 13568452ns | 16663903ns | 21463907ns | -95.74% |
| cold_part_config | 347241ns | 285584ns | 261173ns | 319606ns | 516215ns | -99.91% |
| cold_part_gather | 104290298ns | 99753073ns | 98160373ns | 100302060ns | 122384938ns | -73.85% |
| cold_part_parse | 79029103ns | 77879001ns | 76199009ns | 77974112ns | 85024169ns | -80.19% |
| cold_part_read | 3167181ns | 2707715ns | 2231073ns | 2868145ns | 5000395ns | -99.21% |
| cold_part_view | 47403157ns | 47167112ns | 44568560ns | 47373250ns | 50327477ns | -88.12% |
| index_cold | 426993307ns | 428468772ns | 392786334ns | 428259133ns | 457402804ns | +7.05% |
| index_open | 6845459ns | 6603635ns | 5757324ns | 6619525ns | 8611396ns | -98.28% |
| index_part_sources | 776214ns | 764209ns | 745539ns | 768648ns | 829585ns | -99.81% |
| index_warm_churned | 355475411ns | 356939552ns | 320287701ns | 354219763ns | 394430068ns | -10.88% |
| index_warm_open | 330524913ns | 329855004ns | 301121312ns | 329429563ns | 363214567ns | -17.13% |
| index_warm_rollover | 354497096ns | 351426250ns | 323671687ns | 353319718ns | 388854637ns | -11.12% |
| lint_open_bare | 664167ns | 168138ns | 52524ns | 336652ns | 2258353ns | -99.83% |
| ref_check | 2639259766ns | 2515045285ns | 2245036609ns | 2487540182ns | 3488641675ns | +561.71% |
| ref_index_warm | 393640275ns | 394778217ns | 357965436ns | 389909055ns | 440508775ns | -1.31% |
| registry_check | 398855431ns | 399676455ns | 364894196ns | 397809481ns | 435954513ns | base |
| registry_index_warm | 330822394ns | 319195482ns | 312390716ns | 326602272ns | 361914437ns | -17.06% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 129865920ns | 117237260ns | 156298862ns | -67.44% | 0.000 |
| cold_part_close | 16997547ns | 13564114ns | 21455961ns | -95.74% | 0.002 |
| cold_part_config | 345264ns | 259677ns | 513192ns | -99.91% | 0.087 |
| cold_part_gather | 104283257ns | 98156574ns | 122380516ns | -73.85% | 0.000 |
| cold_part_parse | 79024310ns | 76196143ns | 85018607ns | -80.19% | 0.000 |
| cold_part_read | 3163589ns | 2229593ns | 4995130ns | -99.21% | 0.009 |
| cold_part_view | 47390984ns | 44563039ns | 50309990ns | -88.12% | 0.001 |
| index_cold | 426989794ns | 392783478ns | 457398788ns | +7.06% | 0.000 |
| index_open | 6841432ns | 5753243ns | 8607135ns | -98.28% | 0.004 |
| index_part_sources | 773995ns | 745027ns | 823398ns | -99.81% | 0.039 |
| index_warm_churned | 355471106ns | 320283652ns | 394425145ns | -10.88% | 0.000 |
| index_warm_open | 330521037ns | 301117685ns | 363210651ns | -17.13% | 0.000 |
| index_warm_rollover | 354493168ns | 323667464ns | 388850874ns | -11.12% | 0.000 |
| lint_open_bare | 660248ns | 47880ns | 2255030ns | -99.83% | 0.045 |
| ref_check | 2639253891ns | 2245032499ns | 3488637401ns | +561.72% | 0.000 |
| ref_index_warm | 393635632ns | 357960654ns | 440504252ns | -1.31% | 0.000 |
| registry_check | 398848899ns | 364887788ns | 435949591ns | base | 0.000 |
| registry_index_warm | 330818159ns | 312386845ns | 361909955ns | -17.06% | 0.000 |

## Performance model

- Peak throughput: **0.627 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.0% |
| cold_part_close | 0.002 | 0.3% |
| cold_part_config | 0.105 | 16.8% |
| cold_part_gather | 0.000 | 0.0% |
| cold_part_parse | 0.000 | 0.1% |
| cold_part_read | 0.011 | 1.8% |
| cold_part_view | 0.001 | 0.1% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.005 | 0.7% |
| index_part_sources | 0.039 | 6.3% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.182 | 29.0% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 129872350ns | 129872350ns | -67.44% |
| cold_part_close | 17004814ns | 17004814ns | -95.74% |
| cold_part_config | 347241ns | 347241ns | -99.91% |
| cold_part_gather | 104290298ns | 104290298ns | -73.85% |
| cold_part_parse | 79029103ns | 79029103ns | -80.19% |
| cold_part_read | 3167181ns | 3167181ns | -99.21% |
| cold_part_view | 47403157ns | 47403157ns | -88.12% |
| index_cold | 426993307ns | 426993307ns | +7.05% |
| index_open | 6845459ns | 6845459ns | -98.28% |
| index_part_sources | 776214ns | 776214ns | -99.81% |
| index_warm_churned | 355475411ns | 355475411ns | -10.88% |
| index_warm_open | 330524913ns | 330524913ns | -17.13% |
| index_warm_rollover | 354497096ns | 354497096ns | -11.12% |
| lint_open_bare | 664167ns | 664167ns | -99.83% |
| ref_check | 2639259766ns | 2639259766ns | +561.71% |
| ref_index_warm | 393640275ns | 393640275ns | -1.31% |
| registry_check | 398855431ns | 398855431ns | base |
| registry_index_warm | 330822394ns | 330822394ns | -17.06% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 399672641ns | base | --- | [366976548, 427040753] | --- | --- | --- | --- |
| cold_part_check | 121395156ns | -276195843.5ns (-69.1%) | [-288902200, -238970054]ns | [117948047, 139690157] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_close | 16120922ns | -381617724.4ns (-95.5%) | [-404412439, -349755148]ns | [15685832, 19190175] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 285164ns | -399414049.8ns (-99.9%) | [-418029976, -368507724]ns | [275283, 474779] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 99747660ns | -298884319.1ns (-74.8%) | [-319722117, -270282914]ns | [98583142, 109165536] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 77875680ns | -318616845.2ns (-79.7%) | [-343110600, -307820767]ns | [76561091, 79610840] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 2704859ns | -396338263.2ns (-99.2%) | [-417401376, -384726748]ns | [2498849, 4612185] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 47161950ns | -349011781.7ns (-87.3%) | [-369080886, -323081407]ns | [45120565, 49717920] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 428464062ns | +31492588.1ns (+7.9%) | [+22620617, +33993947]ns | [393780242, 447375536] | YES | 0.0078 | 0.0074 | 0 |
| index_open | 6600734ns | -393313623.9ns (-98.4%) | [-411078636, -381196873]ns | [5833097, 8082740] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 763668ns | -398926049.2ns (-99.8%) | [-417557472, -386641099]ns | [755949, 773139] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 356935623ns | -48958960.6ns (-12.2%) | [-69460322, -22094226]ns | [334089910, 372163166] | YES | 0.0012 | 0.0010 | 0 |
| index_warm_open | 329850433ns | -64752836.8ns (-16.2%) | [-99783334, -57581174]ns | [329073842, 332160692] | YES | 0.0012 | 0.0010 | 0 |
| index_warm_rollover | 351421975ns | -48250666.1ns (-12.1%) | [-59839097, -27199943]ns | [339937280, 353994504] | YES | 0.0078 | 0.0074 | 0 |
| lint_open_bare | 164971ns | -398239722.9ns (-99.6%) | [-416353716, -387381981]ns | [49627, 239996] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 2515040774ns | +2087377608.8ns (+522.3%) | [+1958813792, +2300999508]ns | [2250902043, 2635407750] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 394774329ns | no significant difference | [-22389024, +12394688]ns | [368776233, 417172533] | no | 0.1185 | 0.1185 | 0 |
| registry_index_warm | 319190884ns | -64283485.1ns (-16.1%) | [-83627237, -49483845]ns | [312739888, 335389156] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 400069930ns | -69.7% | -96.1% | -99.9% | -75.4% | -80.6% | -99.4% | -87.6% | +11.8% | -98.4% | -99.8% | -10.3% | -17.0% | -12.2% | -100.0% | +462.6% | -7.8% | -16.2% |
| 1 | 2 | 427040753ns | -72.4% | -96.3% | -99.9% | -76.8% | -81.4% | -99.4% | -89.4% | +0.8% | -98.6% | -99.8% | -12.9% | -22.8% | -20.4% | -100.0% | +493.4% | -2.3% | -21.7% |
| 1 | 3 | 366976548ns | -61.9% | -94.8% | -99.9% | -70.3% | -79.1% | -98.7% | -87.4% | +7.3% | -97.8% | -99.8% | -9.0% | -10.3% | -3.5% | -99.9% | +618.1% | +7.6% | -14.8% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.258 | moderate- |
| cold_part_close | -0.170 | ok |
| cold_part_config | -0.159 | ok |
| cold_part_gather | -0.147 | ok |
| cold_part_parse | -0.571 | HIGH- (thermal bounce) |
| cold_part_read | -0.171 | ok |
| cold_part_view | -0.320 | moderate- |
| index_cold | -0.028 | ok |
| index_open | -0.387 | moderate- |
| index_part_sources | -0.637 | HIGH- (thermal bounce) |
| index_warm_churned | -0.391 | moderate- |
| index_warm_open | -0.051 | ok |
| index_warm_rollover | -0.647 | HIGH- (thermal bounce) |
| lint_open_bare | -0.363 | moderate- |
| ref_check | -0.046 | ok |
| ref_index_warm | -0.475 | moderate- |
| registry_check | -0.465 | moderate- |
| registry_index_warm | -0.142 | ok |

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
- **index_warm_rollover**: won 3/3, lost 0/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 2/3, lost 1/3
- **registry_index_warm**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 291810674.9ns | 129865920.1ns | 224.7% | HIGH |
| cold_part_close | 233468895.4ns | 16997547.4ns | 1373.5% | HIGH |
| cold_part_config | 966483.0ns | 345264.5ns | 279.9% | HIGH |
| cold_part_gather | 159725530.3ns | 104283257.4ns | 153.2% | HIGH |
| cold_part_parse | 26226744.8ns | 79024309.6ns | 33.2% | HIGH |
| cold_part_read | 405721.6ns | 3163588.5ns | 12.8% | HIGH |
| cold_part_view | 260671260.4ns | 47390983.6ns | 550.0% | HIGH |
| index_cold | 357279593.5ns | 426989794.2ns | 83.7% | HIGH |
| index_open | 669615058.9ns | 6841431.8ns | 9787.6% | HIGH |
| index_part_sources | 328728.8ns | 773995.2ns | 42.5% | HIGH |
| index_warm_churned | 4394289681.4ns | 355471106.4ns | 1236.2% | HIGH |
| index_warm_open | 396148893.7ns | 330521036.8ns | 119.9% | HIGH |
| index_warm_rollover | 460526448.3ns | 354493167.7ns | 129.9% | HIGH |
| lint_open_bare | 765362407.1ns | 660247.5ns | 115920.5% | HIGH |
| ref_check | 1775.9ns | 2639253891.1ns | 0.0% |  |
| ref_index_warm | 393344391.0ns | 393635632.2ns | 99.9% | HIGH |
| registry_check | 2001.0ns | 398848899.2ns | 0.0% |  |
| registry_index_warm | 334524742.9ns | 330818159.1ns | 101.1% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 117237260.5-156298862.1 ns)
  117237260.5 |##########
  119190340.6 |########################################
  121143420.7 |##########
  123096500.7 |##########
  125049580.8 |
  127002660.9 |
  128955741.0 |##########
  130908821.0 |##########
  132861901.1 |
  134814981.2 |
  136768061.3 |##########
  138721141.4 |##########
  140674221.4 |
  142627301.5 |
  144580381.6 |
  146533461.7 |
  148486541.8 |
  150439621.8 |
  152392701.9 |##########
  154345782.0 |
  (2 below, 1 above range)

cold_part_close (n=15, range 13564114.4-21455961.3 ns)
  13564114.4 |
  13958706.8 |
  14353299.1 |
  14747891.5 |
  15142483.8 |#############
  15537076.1 |########################################
  15931668.5 |########################################
  16326260.8 |
  16720853.2 |
  17115445.5 |
  17510037.9 |
  17904630.2 |##########################
  18299222.5 |#############
  18693814.9 |
  19088407.2 |#############
  19482999.6 |
  19877591.9 |
  20272184.2 |
  20666776.6 |
  21061368.9 |#############
  (2 below, 1 above range)

cold_part_config (n=15, range 259677.4-513191.5 ns)
  259677.4 |##########################
  272353.1 |########################################
  285028.8 |##########################
  297704.5 |#############
  310380.2 |
  323055.9 |
  335731.6 |
  348407.3 |
  361083.0 |
  373758.7 |
  386434.5 |
  399110.2 |
  411785.9 |
  424461.6 |#############
  437137.3 |#############
  449813.0 |
  462488.7 |#############
  475164.4 |
  487840.1 |
  500515.8 |
  (2 below, 2 above range)

cold_part_gather (n=15, range 98156573.6-122380516.4 ns)
  98156573.6 |########################################
  99367770.8 |#############
  100578967.9 |#############
  101790165.1 |
  103001362.2 |
  104212559.3 |
  105423756.5 |######
  106634953.6 |
  107846150.8 |
  109057347.9 |######
  110268545.0 |######
  111479742.2 |
  112690939.3 |
  113902136.5 |
  115113333.6 |
  116324530.7 |
  117535727.9 |
  118746925.0 |
  119958122.2 |
  121169319.3 |
  (1 below, 1 above range)

cold_part_parse (n=15, range 76196143.3-85018607.4 ns)
  76196143.3 |##########################
  76637266.5 |#############
  77078389.7 |#############
  77519512.9 |########################################
  77960636.1 |#############
  78401759.3 |########################################
  78842882.5 |
  79284005.7 |#############
  79725128.9 |
  80166252.1 |
  80607375.3 |
  81048498.5 |
  81489621.7 |
  81930744.9 |
  82371868.1 |
  82812991.3 |
  83254114.5 |
  83695237.8 |
  84136361.0 |
  84577484.2 |
  (1 below, 2 above range)

cold_part_read (n=15, range 2229593.0-4995129.8 ns)
  2229593.0 |#############
  2367869.8 |########################################
  2506146.7 |##########################
  2644423.5 |##########################
  2782700.4 |#############
  2920977.2 |
  3059254.0 |
  3197530.9 |
  3335807.7 |#############
  3474084.6 |
  3612361.4 |
  3750638.2 |
  3888915.1 |#############
  4027191.9 |
  4165468.8 |
  4303745.6 |
  4442022.4 |
  4580299.3 |#############
  4718576.1 |
  4856853.0 |#############
  (1 below, 1 above range)

cold_part_view (n=15, range 44563039.0-50309989.8 ns)
  44563039.0 |
  44850386.5 |####################
  45137734.1 |
  45425081.6 |####################
  45712429.2 |####################
  45999776.7 |########################################
  46287124.2 |
  46574471.8 |
  46861819.3 |
  47149166.9 |####################
  47436514.4 |
  47723861.9 |####################
  48011209.5 |
  48298557.0 |####################
  48585904.6 |
  48873252.1 |
  49160599.6 |####################
  49447947.2 |####################
  49735294.7 |
  50022642.3 |########################################
  (2 below, 1 above range)

index_cold (n=15, range 392783477.8-457398788.2 ns)
  392783477.8 |########################################
  396014243.3 |
  399245008.8 |
  402475774.4 |
  405706539.9 |
  408937305.4 |
  412168070.9 |
  415398836.4 |
  418629602.0 |#############
  421860367.5 |#############
  425091133.0 |#############
  428321898.5 |##########################
  431552664.0 |#############
  434783429.6 |
  438014195.1 |
  441244960.6 |
  444475726.1 |#############
  447706491.6 |#############
  450937257.2 |
  454168022.7 |##########################
  (1 below, 1 above range)

index_open (n=15, range 5753243.2-8607134.5 ns)
  5753243.2 |########################################
  5895937.8 |
  6038632.4 |##########
  6181326.9 |
  6324021.5 |##########
  6466716.1 |##########
  6609410.6 |##########
  6752105.2 |##########
  6894799.8 |
  7037494.3 |##########
  7180188.9 |
  7322883.4 |
  7465578.0 |
  7608272.6 |
  7750967.1 |
  7893661.7 |
  8036356.3 |##########
  8179050.8 |##########
  8321745.4 |
  8464440.0 |##########
  (1 below, 1 above range)

index_part_sources (n=15, range 745026.9-823398.2 ns)
  745026.9 |########################################
  748945.4 |
  752864.0 |##########################
  756782.6 |#############
  760701.1 |#############
  764619.7 |
  768538.3 |#############
  772456.8 |#############
  776375.4 |
  780294.0 |
  784212.5 |
  788131.1 |##########################
  792049.6 |
  795968.2 |
  799886.8 |
  803805.3 |
  807723.9 |
  811642.5 |#############
  815561.0 |#############
  819479.6 |
  (1 below, 1 above range)

index_warm_churned (n=15, range 320283652.1-394425145.2 ns)
  320283652.1 |
  323990726.7 |
  327697801.4 |########################################
  331404876.0 |#############
  335111950.7 |
  338819025.4 |
  342526100.0 |
  346233174.7 |#############
  349940249.3 |
  353647324.0 |#############
  357354398.6 |#############
  361061473.3 |
  364768548.0 |
  368475622.6 |#############
  372182697.3 |
  375889771.9 |##########################
  379596846.6 |
  383303921.3 |#############
  387010995.9 |#############
  390718070.6 |
  (2 below, 1 above range)

index_warm_open (n=15, range 301117685.3-363210650.6 ns)
  301117685.3 |
  304222333.6 |
  307326981.8 |
  310431630.1 |##########################
  313536278.4 |
  316640926.6 |#############
  319745574.9 |
  322850223.2 |#############
  325954871.4 |
  329059519.7 |########################################
  332164167.9 |
  335268816.2 |#############
  338373464.5 |##########################
  341478112.7 |
  344582761.0 |#############
  347687409.3 |
  350792057.5 |
  353896705.8 |
  357001354.1 |
  360106002.3 |
  (2 below, 2 above range)

index_warm_rollover (n=15, range 323667464.1-388850874.4 ns)
  323667464.1 |
  326926634.6 |
  330185805.1 |
  333444975.6 |
  336704146.1 |########################################
  339963316.6 |
  343222487.2 |#############
  346481657.7 |#############
  349740828.2 |#############
  352999998.7 |#############
  356259169.2 |
  359518339.8 |#############
  362777510.3 |
  366036680.8 |#############
  369295851.3 |
  372555021.8 |##########################
  375814192.3 |#############
  379073362.9 |
  382332533.4 |
  385591703.9 |
  (2 below, 1 above range)

lint_open_bare (n=15, range 47880.3-2255030.5 ns)
  47880.3 |########################################
  158237.8 |################################
  268595.3 |
  378952.9 |
  489310.4 |
  599667.9 |
  710025.4 |
  820382.9 |
  930740.4 |
  1041097.9 |
  1151455.4 |
  1261812.9 |
  1372170.4 |
  1482527.9 |
  1592885.4 |
  1703242.9 |########
  1813600.4 |########
  1923957.9 |########
  2034315.5 |
  2144673.0 |
  (2 below, 1 above range)

ref_check (n=15, range 2245032499.3-3488637400.6 ns)
  2245032499.3 |##########################
  2307212744.4 |########################################
  2369392989.4 |
  2431573234.5 |#############
  2493753479.6 |########################################
  2555933724.6 |
  2618113969.7 |##########################
  2680294214.8 |
  2742474459.8 |
  2804654704.9 |#############
  2866834949.9 |
  2929015195.0 |
  2991195440.1 |
  3053375685.1 |
  3115555930.2 |
  3177736175.3 |
  3239916420.3 |
  3302096665.4 |#############
  3364276910.5 |
  3426457155.5 |
  (1 below, 1 above range)

ref_index_warm (n=15, range 357960653.6-440504252.4 ns)
  357960653.6 |########################################
  362087833.5 |
  366215013.5 |#############
  370342193.4 |
  374469373.3 |#############
  378596553.3 |
  382723733.2 |#############
  386850913.2 |
  390978093.1 |#############
  395105273.1 |#############
  399232453.0 |#############
  403359632.9 |
  407486812.9 |##########################
  411613992.8 |
  415741172.8 |#############
  419868352.7 |#############
  423995532.7 |
  428122712.6 |
  432249892.5 |
  436377072.5 |
  (1 below, 1 above range)

registry_check (n=15, range 364887787.7-435949591.0 ns)
  364887787.7 |##########################
  368440877.8 |#############
  371993968.0 |
  375547058.2 |
  379100148.3 |
  382653238.5 |
  386206328.7 |##########################
  389759418.8 |
  393312509.0 |#############
  396865599.2 |########################################
  400418689.4 |
  403971779.5 |
  407524869.7 |
  411077959.9 |
  414631050.0 |
  418184140.2 |##########################
  421737230.4 |
  425290320.5 |#############
  428843410.7 |
  432396500.9 |#############
  (1 below, 1 above range)

registry_index_warm (n=15, range 312386845.1-361909955.2 ns)
  312386845.1 |##########################
  314863000.6 |########################################
  317339156.1 |##########################
  319815311.6 |
  322291467.1 |
  324767622.6 |
  327243778.1 |
  329719933.6 |
  332196089.1 |#############
  334672244.6 |##########################
  337148400.1 |
  339624555.7 |
  342100711.2 |
  344576866.7 |
  347053022.2 |
  349529177.7 |#############
  352005333.2 |#############
  354481488.7 |
  356957644.2 |
  359433799.7 |
  (1 below, 2 above range)

```

## Diagnostics

- **cold_part_check**: bridge=236.1% of algo (FFI overhead may distort results)
- **cold_part_close**: bridge=1457.6% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=29.3% (high variance, measurements may be unstable)
- **cold_part_config**: bridge=307.5% of algo (FFI overhead may distort results)
- **cold_part_gather**: bridge=155.2% of algo (FFI overhead may distort results)
- **cold_part_parse**: bridge=32.5% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=32.7% (high variance, measurements may be unstable)
- **cold_part_read**: bridge=14.3% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=551.2% of algo (FFI overhead may distort results)
- **index_cold**: bridge=84.9% of algo (FFI overhead may distort results)
- **index_open**: bridge=10137.6% of algo (FFI overhead may distort results)
- **index_part_sources**: bridge=41.8% of algo (FFI overhead may distort results)
- **index_warm_churned**: bridge=1207.7% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=118.6% of algo (FFI overhead may distort results)
- **index_warm_rollover**: bridge=129.4% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=141.0% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 47.1x (possible bimodal distribution)
- **lint_open_bare**: bridge=423542.6% of algo (FFI overhead may distort results)
- **ref_index_warm**: bridge=98.7% of algo (FFI overhead may distort results)
- **registry_index_warm**: bridge=102.8% of algo (FFI overhead may distort results)
