# registry-cold: the registry check from nothing and through a warm index

18 variants, 15 samples per variant.
Baseline: **registry_check**

## Highlights

Baseline for all deltas below: **registry_check**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### lint_open_bare dominates: 284% faster than the next best (cold_part_config)

lint_open_bare (97.90 us) leads cold_part_config (375.69 us) by 284%, a clear separation rather than a photo finish. CV 485.9%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### lint_open_bare beats baseline by 100% (significant)

lint_open_bare is -495.44 ms (100%) faster than baseline registry_check, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### ref_check is an outlier: 44596.6x slower than the field

ref_check (4366.08 ms) is 44596.6x the fastest (97.90 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### lint_open_bare is fastest but the noisiest (CV 485.9%)

lint_open_bare wins on median (97.90 us) yet has the highest variance (CV 485.9%), while cold_part_view is the steadiest (CV 16.2%, 59.66 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### index_warm_open shows alternating (throttle bounce) (autocorr -0.67)

index_warm_open's per-pass series has lag-1 autocorrelation -0.67, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 44596.6x the fastest

Fastest lint_open_bare (97.90 us) to slowest ref_check (4366.08 ms): 44596.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### lint_open_bare is inconsistent: worst-20% is 12.8x its best-20%

lint_open_bare's best 20% of batches run at 61.29 us but its worst 20% at 783.83 us (12.8x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: lint_open_bare** at 97901.6 ns median (-100.0% vs baseline)
- 12 variants significantly faster than baseline
- 2 variants significantly slower than baseline
- Spread: 44596.57x (fastest 97901.6 ns, slowest 4366075586.1 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-cold: the registry check from nothing and through a warm index |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f04a866964f1cb |
| Counter frequency | 2300229154 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| cold_part_check | 267882977ns | 171320427ns | 127835677ns | 175078923ns | 686342436ns | -49.32% |
| cold_part_close | 18847084ns | 16649101ns | 14998665ns | 17606563ns | 26417068ns | -96.43% |
| cold_part_config | 444181ns | 380853ns | 279813ns | 354163ns | 878602ns | -99.92% |
| cold_part_gather | 126309168ns | 101125465ns | 92741013ns | 121930767ns | 173012525ns | -76.11% |
| cold_part_parse | 94880989ns | 78831852ns | 77139060ns | 88496945ns | 131775048ns | -82.05% |
| cold_part_read | 4138875ns | 4033970ns | 2141462ns | 3798628ns | 7157029ns | -99.22% |
| cold_part_view | 60734530ns | 59674072ns | 47544603ns | 60295578ns | 75241315ns | -88.51% |
| index_cold | 628145971ns | 559689925ns | 469924458ns | 573258952ns | 951028540ns | +18.83% |
| index_open | 8299603ns | 8020622ns | 6493134ns | 7902081ns | 11298639ns | -98.43% |
| index_part_sources | 1012632ns | 819820ns | 744049ns | 849095ns | 1771824ns | -99.81% |
| index_warm_churned | 460884952ns | 450223185ns | 344144799ns | 444957731ns | 625406766ns | -12.81% |
| index_warm_open | 382946970ns | 353332768ns | 312735228ns | 364915451ns | 507253268ns | -27.56% |
| index_warm_rollover | 454501943ns | 394311307ns | 352652433ns | 415250372ns | 674106169ns | -14.02% |
| lint_open_bare | 236383ns | 102438ns | 65611ns | 109443ns | 787979ns | -99.96% |
| ref_check | 4402049824ns | 4366088729ns | 2900463336ns | 4470285508ns | 5698929264ns | +732.74% |
| ref_index_warm | 514386475ns | 448698476ns | 378948525ns | 471021592ns | 779919074ns | -2.69% |
| registry_check | 528621785ns | 495568862ns | 395029818ns | 478217048ns | 813427965ns | base |
| registry_index_warm | 489732986ns | 447899220ns | 322821169ns | 462310495ns | 738912276ns | -7.36% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| cold_part_check | 267877456ns | 127829677ns | 686336104ns | -49.32% | 0.000 |
| cold_part_close | 18842078ns | 14995104ns | 26410911ns | -96.44% | 0.002 |
| cold_part_config | 441521ns | 276504ns | 877293ns | -99.92% | 0.068 |
| cold_part_gather | 126301742ns | 92737536ns | 173006665ns | -76.11% | 0.000 |
| cold_part_parse | 94875605ns | 77131266ns | 131768314ns | -82.05% | 0.000 |
| cold_part_read | 4134923ns | 2140555ns | 7152445ns | -99.22% | 0.007 |
| cold_part_view | 60728602ns | 47538824ns | 75236690ns | -88.51% | 0.000 |
| index_cold | 628142371ns | 469921917ns | 951024360ns | +18.83% | 0.000 |
| index_open | 8295711ns | 6489274ns | 11294644ns | -98.43% | 0.004 |
| index_part_sources | 1008376ns | 743674ns | 1764574ns | -99.81% | 0.030 |
| index_warm_churned | 460880994ns | 344141672ns | 625403520ns | -12.81% | 0.000 |
| index_warm_open | 382942165ns | 312730712ns | 507250015ns | -27.56% | 0.000 |
| index_warm_rollover | 454498291ns | 352647827ns | 674102791ns | -14.02% | 0.000 |
| lint_open_bare | 232403ns | 61293ns | 783834ns | -99.96% | 0.129 |
| ref_check | 4402043961ns | 2900457243ns | 5698924638ns | +732.75% | 0.000 |
| ref_index_warm | 514382178ns | 378944160ns | 779915791ns | -2.69% | 0.000 |
| registry_check | 528615567ns | 395025923ns | 813423574ns | base | 0.000 |
| registry_index_warm | 489728984ns | 322817478ns | 738907646ns | -7.36% | 0.000 |

## Performance model

- Peak throughput: **0.489 Gops/s** (lint_open_bare; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| cold_part_check | 0.000 | 0.0% |
| cold_part_close | 0.002 | 0.4% |
| cold_part_config | 0.080 | 16.3% |
| cold_part_gather | 0.000 | 0.1% |
| cold_part_parse | 0.000 | 0.1% |
| cold_part_read | 0.007 | 1.5% |
| cold_part_view | 0.001 | 0.1% |
| index_cold | 0.000 | 0.0% |
| index_open | 0.004 | 0.8% |
| index_part_sources | 0.037 | 7.5% |
| index_warm_churned | 0.000 | 0.0% |
| index_warm_open | 0.000 | 0.0% |
| index_warm_rollover | 0.000 | 0.0% |
| lint_open_bare | 0.306 | 62.6% |
| ref_check | 0.000 | 0.0% |
| ref_index_warm | 0.000 | 0.0% |
| registry_check | 0.000 | 0.0% |
| registry_index_warm | 0.000 | 0.0% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| cold_part_check | 267882977ns | 267882977ns | -49.32% |
| cold_part_close | 18847084ns | 18847084ns | -96.43% |
| cold_part_config | 444181ns | 444181ns | -99.92% |
| cold_part_gather | 126309168ns | 126309168ns | -76.11% |
| cold_part_parse | 94880989ns | 94880989ns | -82.05% |
| cold_part_read | 4138875ns | 4138875ns | -99.22% |
| cold_part_view | 60734530ns | 60734530ns | -88.51% |
| index_cold | 628145971ns | 628145971ns | +18.83% |
| index_open | 8299603ns | 8299603ns | -98.43% |
| index_part_sources | 1012632ns | 1012632ns | -99.81% |
| index_warm_churned | 460884952ns | 460884952ns | -12.81% |
| index_warm_open | 382946970ns | 382946970ns | -27.56% |
| index_warm_rollover | 454501943ns | 454501943ns | -14.02% |
| lint_open_bare | 236383ns | 236383ns | -99.96% |
| ref_check | 4402049824ns | 4402049824ns | +732.74% |
| ref_index_warm | 514386475ns | 514386475ns | -2.69% |
| registry_check | 528621785ns | 528621785ns | base |
| registry_index_warm | 489732986ns | 489732986ns | -7.36% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| registry_check | 495565406ns | base | --- | [396273455, 617794848] | --- | --- | --- | --- |
| cold_part_check | 171316555ns | -264739157.9ns (-53.4%) | [-339408061, -229370018]ns | [132332072, 172611364] | YES | 0.0460 | 0.0352 | 0 |
| cold_part_close | 16646884ns | -475993010.3ns (-96.1%) | [-553169544, -384882664]ns | [15666505, 19572396] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_config | 375692ns | -495267249.6ns (-99.9%) | [-527474430, -400260604]ns | [289537, 491358] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_gather | 101102027ns | -332497370.5ns (-67.1%) | [-396068835, -302142936]ns | [93035512, 166163802] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_parse | 78829505ns | -377487708.5ns (-76.2%) | [-443592972, -323557656]ns | [77929478, 130008567] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_read | 4031016ns | -490964156.6ns (-99.1%) | [-570277503, -408225893]ns | [2174647, 5525037] | YES | 0.0001 | 0.0001 | 0 |
| cold_part_view | 59660582ns | -429904982.4ns (-86.8%) | [-471687128, -352366136]ns | [56481666, 62981772] | YES | 0.0001 | 0.0001 | 0 |
| index_cold | 559687296ns | no significant difference | [-395839, +159046579]ns | [535322484, 693043363] | no | 0.1343 | 0.1185 | 0 |
| index_open | 8016011ns | -487240209.2ns (-98.3%) | [-521374343, -404524116]ns | [7345000, 8253180] | YES | 0.0001 | 0.0001 | 0 |
| index_part_sources | 819166ns | -493391501.0ns (-99.6%) | [-526812086, -410244835]ns | [757973, 1153702] | YES | 0.0001 | 0.0001 | 0 |
| index_warm_churned | 450218807ns | no significant difference | [-80390473, +12372732]ns | [363513973, 470490389] | no | 0.1343 | 0.1185 | 0 |
| index_warm_open | 353330450ns | -128678015.7ns (-26.0%) | [-205051651, -47310266]ns | [350579845, 465673920] | YES | 0.0015 | 0.0010 | 0 |
| index_warm_rollover | 394306691ns | -45441357.4ns (-9.2%) | [-127443911, -34207812]ns | [359153042, 526580520] | YES | 0.0105 | 0.0074 | 0 |
| lint_open_bare | 97902ns | -495435245.2ns (-100.0%) | [-527857024, -410865319]ns | [63944, 130161] | YES | 0.0001 | 0.0001 | 0 |
| ref_check | 4366075586ns | +3937955167.6ns (+794.6%) | [+3270503370, +4692013604]ns | [3665681818, 5518435221] | YES | 0.0001 | 0.0001 | 0 |
| ref_index_warm | 448694514ns | no significant difference | [-33724267, +8307907]ns | [389989661, 676802035] | no | 0.6072 | 0.6072 | 0 |
| registry_index_warm | 447895704ns | no significant difference | [-89583617, +85663900]ns | [326912584, 596237150] | no | 0.3206 | 0.3018 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | registry_check | cold_part_check | cold_part_close | cold_part_config | cold_part_gather | cold_part_parse | cold_part_read | cold_part_view | index_cold | index_open | index_part_sources | index_warm_churned | index_warm_open | index_warm_rollover | lint_open_bare | ref_check | ref_index_warm | registry_index_warm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 396273455ns | -66.6% | -96.0% | -99.9% | -76.5% | -80.3% | -99.5% | -85.7% | +35.1% | -98.1% | -99.8% | -8.3% | -10.8% | -9.4% | -100.0% | +825.0% | -1.6% | -17.5% |
| 1 | 2 | 617794848ns | -72.1% | -96.8% | -100.0% | -83.6% | -87.4% | -99.1% | -89.8% | +12.2% | -98.7% | -99.9% | -23.8% | -24.6% | -27.3% | -100.0% | +561.4% | +9.6% | -27.5% |
| 1 | 3 | 511215931ns | -66.4% | -96.2% | -99.9% | -67.5% | -74.6% | -99.2% | -87.9% | +9.0% | -98.4% | -99.8% | -9.5% | -31.4% | +3.0% | -100.0% | +979.5% | -12.2% | +16.6% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| cold_part_check | -0.177 | ok |
| cold_part_close | -0.188 | ok |
| cold_part_config | -0.468 | moderate- |
| cold_part_gather | -0.112 | ok |
| cold_part_parse | -0.166 | ok |
| cold_part_read | -0.453 | moderate- |
| cold_part_view | -0.264 | moderate- |
| index_cold | -0.656 | HIGH- (thermal bounce) |
| index_open | -0.328 | moderate- |
| index_part_sources | -0.067 | ok |
| index_warm_churned | -0.205 | moderate- |
| index_warm_open | -0.666 | HIGH- (thermal bounce) |
| index_warm_rollover | -0.001 | ok |
| lint_open_bare | -0.374 | moderate- |
| ref_check | -0.060 | ok |
| ref_index_warm | -0.642 | HIGH- (thermal bounce) |
| registry_check | -0.487 | moderate- |
| registry_index_warm | -0.002 | ok |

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
- **index_warm_rollover**: won 2/3, lost 1/3
- **lint_open_bare**: won 3/3, lost 0/3
- **ref_check**: won 0/3, lost 3/3
- **ref_index_warm**: won 2/3, lost 1/3
- **registry_index_warm**: won 2/3, lost 1/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| cold_part_check | 405357848.1ns | 267877455.7ns | 151.3% | HIGH |
| cold_part_close | 327096138.9ns | 18842078.0ns | 1736.0% | HIGH |
| cold_part_config | 1402734.2ns | 441521.1ns | 317.7% | HIGH |
| cold_part_gather | 251017643.2ns | 126301741.7ns | 198.7% | HIGH |
| cold_part_parse | 33258506.6ns | 94875604.6ns | 35.1% | HIGH |
| cold_part_read | 548312.2ns | 4134923.1ns | 13.3% | HIGH |
| cold_part_view | 362411761.4ns | 60728602.1ns | 596.8% | HIGH |
| index_cold | 443420067.7ns | 628142371.0ns | 70.6% | HIGH |
| index_open | 837893751.4ns | 8295710.7ns | 10100.3% | HIGH |
| index_part_sources | 396370.9ns | 1008375.6ns | 39.3% | HIGH |
| index_warm_churned | 6257514685.9ns | 460880993.9ns | 1357.7% | HIGH |
| index_warm_open | 504514233.6ns | 382942165.1ns | 131.7% | HIGH |
| index_warm_rollover | 584329417.6ns | 454498291.1ns | 128.6% | HIGH |
| lint_open_bare | 849715898.5ns | 232402.6ns | 365622.3% | HIGH |
| ref_check | 1834.2ns | 4402043960.7ns | 0.0% |  |
| ref_index_warm | 539721581.2ns | 514382178.2ns | 104.9% | HIGH |
| registry_check | 2104.5ns | 528615566.5ns | 0.0% |  |
| registry_index_warm | 568269546.6ns | 489728983.8ns | 116.0% | HIGH |

## Distribution (algo ns)

```
cold_part_check (n=15, range 127829677.2-686336104.3 ns)
  127829677.2 |################################
  155754998.6 |########################################
  183680319.9 |########
  211605641.3 |########
  239530962.6 |
  267456284.0 |
  295381605.3 |
  323306926.7 |
  351232248.1 |
  379157569.4 |
  407082890.8 |
  435008212.1 |
  462933533.5 |########
  490858854.8 |
  518784176.2 |
  546709497.5 |
  574634818.9 |
  602560140.3 |
  630485461.6 |########
  658410783.0 |
  (1 below, 1 above range)

cold_part_close (n=15, range 14995104.1-26410911.2 ns)
  14995104.1 |####################
  15565894.4 |########################################
  16136684.8 |##########
  16707475.1 |
  17278265.5 |
  17849055.9 |
  18419846.2 |##########
  18990636.6 |##########
  19561426.9 |##########
  20132217.3 |####################
  20703007.7 |
  21273798.0 |
  21844588.4 |##########
  22415378.7 |
  22986169.1 |
  23556959.4 |
  24127749.8 |
  24698540.2 |
  25269330.5 |
  25840120.9 |
  (1 below, 1 above range)

cold_part_config (n=15, range 276503.9-877293.4 ns)
  276503.9 |########################################
  306543.4 |
  336582.9 |
  366622.4 |########################
  396661.8 |########
  426701.3 |########
  456740.8 |
  486780.3 |########
  516819.7 |
  546859.2 |
  576898.7 |
  606938.2 |
  636977.6 |
  667017.1 |
  697056.6 |
  727096.1 |
  757135.5 |
  787175.0 |
  817214.5 |########
  847254.0 |
  (2 below, 1 above range)

cold_part_gather (n=15, range 92737536.4-173006664.9 ns)
  92737536.4 |########################################
  96750992.8 |##########################
  100764449.3 |##########################
  104777905.7 |
  108791362.1 |
  112804818.5 |
  116818275.0 |
  120831731.4 |
  124845187.8 |
  128858644.2 |
  132872100.7 |
  136885557.1 |#############
  140899013.5 |
  144912469.9 |#############
  148925926.4 |
  152939382.8 |
  156952839.2 |##########################
  160966295.7 |
  164979752.1 |#############
  168993208.5 |
  (1 below, 2 above range)

cold_part_parse (n=15, range 77131266.4-131768314.0 ns)
  77131266.4 |########################################
  79863118.8 |
  82594971.2 |
  85326823.5 |
  88058675.9 |
  90790528.3 |
  93522380.7 |
  96254233.0 |
  98986085.4 |
  101717937.8 |
  104449790.2 |
  107181642.6 |
  109913494.9 |
  112645347.3 |
  115377199.7 |
  118109052.1 |
  120840904.5 |##########
  123572756.8 |
  126304609.2 |
  129036461.6 |##########
  (2 below, 1 above range)

cold_part_read (n=15, range 2140555.2-7152445.1 ns)
  2140555.2 |########################################
  2391149.7 |
  2641744.2 |#############
  2892338.7 |
  3142933.2 |#############
  3393527.7 |
  3644122.2 |#############
  3894716.7 |##########################
  4145311.2 |#############
  4395905.7 |#############
  4646500.2 |#############
  4897094.6 |
  5147689.1 |
  5398283.6 |#############
  5648878.1 |
  5899472.6 |
  6150067.1 |
  6400661.6 |
  6651256.1 |#############
  6901850.6 |
  (1 below, 1 above range)

cold_part_view (n=15, range 47538823.8-75236690.4 ns)
  47538823.8 |
  48923717.1 |
  50308610.5 |
  51693503.8 |
  53078397.1 |#############
  54463290.4 |
  55848183.8 |########################################
  57233077.1 |
  58617970.4 |##########################
  60002863.8 |
  61387757.1 |#############
  62772650.4 |#############
  64157543.7 |##########################
  65542437.1 |
  66927330.4 |#############
  68312223.7 |
  69697117.1 |
  71082010.4 |
  72466903.7 |
  73851797.0 |
  (2 below, 2 above range)

index_cold (n=15, range 469921916.9-951024360.2 ns)
  469921916.9 |
  493977039.0 |########################################
  518032161.2 |#############
  542087283.4 |########################################
  566142405.5 |#############
  590197527.7 |#############
  614252649.9 |#############
  638307772.0 |
  662362894.2 |#############
  686418016.4 |#############
  710473138.5 |
  734528260.7 |
  758583382.9 |
  782638505.0 |#############
  806693627.2 |
  830748749.4 |
  854803871.5 |
  878858993.7 |
  902914115.9 |
  926969238.0 |
  (1 below, 1 above range)

index_open (n=15, range 6489274.1-11294643.8 ns)
  6489274.1 |########################################
  6729542.6 |####################
  6969811.1 |####################
  7210079.6 |########################################
  7450348.1 |
  7690616.5 |
  7930885.0 |####################
  8171153.5 |########################################
  8411422.0 |
  8651690.5 |####################
  8891958.9 |
  9132227.4 |####################
  9372495.9 |
  9612764.4 |
  9853032.9 |
  10093301.4 |####################
  10333569.8 |
  10573838.3 |
  10814106.8 |
  11054375.3 |
  (1 below, 2 above range)

index_part_sources (n=15, range 743674.4-1764574.4 ns)
  743674.4 |########################################
  794719.4 |####################
  845764.4 |######
  896809.4 |
  947854.4 |
  998899.4 |
  1049944.4 |
  1100989.4 |
  1152034.4 |######
  1203079.4 |######
  1254124.4 |
  1305169.4 |
  1356214.4 |
  1407259.4 |
  1458304.4 |
  1509349.4 |
  1560394.4 |
  1611439.4 |
  1662484.4 |
  1713529.4 |
  (1 below, 2 above range)

index_warm_churned (n=15, range 344141672.4-625403519.9 ns)
  344141672.4 |
  358204764.8 |####################
  372267857.1 |
  386330949.5 |####################
  400394041.9 |####################
  414457134.3 |
  428520226.6 |########################################
  442583319.0 |####################
  456646411.4 |########################################
  470709503.8 |########################################
  484772596.1 |
  498835688.5 |
  512898780.9 |
  526961873.3 |####################
  541024965.6 |
  555088058.0 |
  569151150.4 |
  583214242.7 |
  597277335.1 |
  611340427.5 |
  (2 below, 2 above range)

index_warm_open (n=15, range 312730711.6-507250014.9 ns)
  312730711.6 |##########
  322456676.8 |##############################
  332182641.9 |
  341908607.1 |##########
  351634572.3 |########################################
  361360537.4 |
  371086502.6 |
  380812467.8 |
  390538432.9 |
  400264398.1 |##########
  409990363.3 |
  419716328.4 |
  429442293.6 |
  439168258.8 |
  448894223.9 |
  458620189.1 |##########
  468346154.3 |##########
  478072119.4 |
  487798084.6 |
  497524049.8 |##########
  (1 below, 1 above range)

index_warm_rollover (n=15, range 352647826.8-674102791.4 ns)
  352647826.8 |#############
  368720575.0 |##########################
  384793323.3 |########################################
  400866071.5 |
  416938819.7 |#############
  433011567.9 |#############
  449084316.2 |##########################
  465157064.4 |
  481229812.6 |
  497302560.9 |
  513375309.1 |#############
  529448057.3 |
  545520805.6 |#############
  561593553.8 |
  577666302.0 |
  593739050.2 |
  609811798.5 |
  625884546.7 |
  641957294.9 |
  658030043.2 |
  (2 below, 1 above range)

lint_open_bare (n=15, range 61293.4-783834.4 ns)
  61293.4 |########################################
  97420.5 |########################################
  133547.5 |################
  169674.6 |########
  205801.6 |
  241928.6 |
  278055.7 |
  314182.8 |
  350309.8 |
  386436.9 |
  422563.9 |
  458691.0 |
  494818.0 |
  530945.1 |
  567072.1 |
  603199.2 |
  639326.2 |
  675453.3 |
  711580.3 |
  747707.4 |
  (1 below, 1 above range)

ref_check (n=15, range 2900457243.2-5698924638.0 ns)
  2900457243.2 |
  3040380613.0 |####################
  3180303982.7 |
  3320227352.4 |
  3460150722.2 |
  3600074091.9 |########################################
  3739997461.7 |
  3879920831.4 |
  4019844201.1 |########################################
  4159767570.9 |
  4299690940.6 |####################
  4439614310.3 |####################
  4579537680.1 |
  4719461049.8 |
  4859384419.5 |
  4999307789.3 |
  5139231159.0 |########################################
  5279154528.8 |
  5419077898.5 |####################
  5559001268.2 |########################################
  (2 below, 1 above range)

ref_index_warm (n=15, range 378944160.0-779915791.1 ns)
  378944160.0 |##########################
  398992741.6 |##########################
  419041323.1 |#############
  439089904.7 |########################################
  459138486.2 |
  479187067.8 |#############
  499235649.3 |
  519284230.9 |#############
  539332812.5 |
  559381394.0 |
  579429975.6 |
  599478557.1 |
  619527138.7 |
  639575720.2 |
  659624301.8 |##########################
  679672883.3 |
  699721464.9 |
  719770046.5 |
  739818628.0 |
  759867209.6 |
  (1 below, 2 above range)

registry_check (n=15, range 395025923.3-813423573.5 ns)
  395025923.3 |########################################
  415945805.8 |##########
  436865688.4 |##########
  457785570.9 |
  478705453.4 |##########
  499625335.9 |####################
  520545218.4 |##########
  541465100.9 |
  562384983.4 |##########
  583304865.9 |
  604224748.4 |##########
  625144630.9 |
  646064513.5 |
  666984396.0 |##########
  687904278.5 |
  708824161.0 |
  729744043.5 |
  750663926.0 |
  771583808.5 |
  792503691.0 |
  (1 below, 1 above range)

registry_index_warm (n=15, range 322817478.5-738907645.8 ns)
  322817478.5 |########################################
  343621986.8 |
  364426495.2 |#############
  385231003.6 |
  406035511.9 |#############
  426840020.3 |#############
  447644528.7 |#############
  468449037.0 |#############
  489253545.4 |#############
  510058053.8 |
  530862562.1 |
  551667070.5 |#############
  572471578.8 |
  593276087.2 |##########################
  614080595.6 |
  634885103.9 |
  655689612.3 |#############
  676494120.7 |
  697298629.0 |
  718103137.4 |
  (1 below, 1 above range)

```

## Diagnostics

- **cold_part_check**: CV=84.7% (high variance, measurements may be unstable)
- **cold_part_check**: worst_20/best_20 = 5.4x (possible bimodal distribution)
- **cold_part_check**: bridge=232.0% of algo (FFI overhead may distort results)
- **cold_part_close**: CV=28.1% (high variance, measurements may be unstable)
- **cold_part_close**: bridge=1821.6% of algo (FFI overhead may distort results)
- **cold_part_config**: CV=60.8% (high variance, measurements may be unstable)
- **cold_part_config**: worst_20/best_20 = 3.2x (possible bimodal distribution)
- **cold_part_config**: bridge=290.1% of algo (FFI overhead may distort results)
- **cold_part_gather**: CV=26.2% (high variance, measurements may be unstable)
- **cold_part_gather**: bridge=202.4% of algo (FFI overhead may distort results)
- **cold_part_parse**: CV=25.1% (high variance, measurements may be unstable)
- **cold_part_parse**: bridge=37.1% of algo (FFI overhead may distort results)
- **cold_part_read**: CV=45.6% (high variance, measurements may be unstable)
- **cold_part_read**: worst_20/best_20 = 3.3x (possible bimodal distribution)
- **cold_part_read**: bridge=11.0% of algo (FFI overhead may distort results)
- **cold_part_view**: bridge=580.2% of algo (FFI overhead may distort results)
- **index_cold**: CV=34.6% (high variance, measurements may be unstable)
- **index_cold**: bridge=79.1% of algo (FFI overhead may distort results)
- **index_open**: CV=21.1% (high variance, measurements may be unstable)
- **index_open**: bridge=10191.3% of algo (FFI overhead may distort results)
- **index_part_sources**: CV=42.4% (high variance, measurements may be unstable)
- **index_part_sources**: bridge=41.5% of algo (FFI overhead may distort results)
- **index_warm_churned**: CV=21.5% (high variance, measurements may be unstable)
- **index_warm_churned**: bridge=1409.7% of algo (FFI overhead may distort results)
- **index_warm_open**: bridge=118.5% of algo (FFI overhead may distort results)
- **index_warm_rollover**: CV=31.6% (high variance, measurements may be unstable)
- **index_warm_rollover**: bridge=137.0% of algo (FFI overhead may distort results)
- **lint_open_bare**: CV=204.7% (high variance, measurements may be unstable)
- **lint_open_bare**: worst_20/best_20 = 12.8x (possible bimodal distribution)
- **lint_open_bare**: bridge=835296.8% of algo (FFI overhead may distort results)
- **ref_check**: CV=23.4% (high variance, measurements may be unstable)
- **ref_index_warm**: CV=29.8% (high variance, measurements may be unstable)
- **ref_index_warm**: bridge=107.0% of algo (FFI overhead may distort results)
- **registry_check**: CV=35.2% (high variance, measurements may be unstable)
- **registry_index_warm**: CV=33.4% (high variance, measurements may be unstable)
- **registry_index_warm**: bridge=105.8% of algo (FFI overhead may distort results)
