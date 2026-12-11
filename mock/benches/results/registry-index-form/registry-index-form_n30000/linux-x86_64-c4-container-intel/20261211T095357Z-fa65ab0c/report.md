# registry-index-form: what a kept form of the registry index costs, part by part

9 variants, 15 samples per variant.
Baseline: **parse**

## Highlights

Baseline for all deltas below: **parse**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### key_stat dominates: 246% faster than the next best (key_tree)

key_stat (641.09 us) leads key_tree (2.22 ms) by 246%, a clear separation rather than a photo finish. CV 19.8%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### key_stat beats baseline by 99% (significant)

key_stat is -79.65 ms (99%) faster than baseline parse, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### decode_toml is an outlier: 508.6x slower than the field

decode_toml (326.09 ms) is 508.6x the fastest (641.09 us), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### decode_toml shows alternating (throttle bounce) (autocorr -0.66)

decode_toml's per-pass series has lag-1 autocorrelation -0.66, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 508.6x the fastest

Fastest key_stat (641.09 us) to slowest decode_toml (326.09 ms): 508.6x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### decode_postcard is inconsistent: worst-20% is 1.9x its best-20%

decode_postcard's best 20% of batches run at 18.34 ms but its worst 20% at 34.94 ms (1.9x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: key_stat** at 641091.0 ns median (-99.2% vs baseline)
- 7 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 508.65x (fastest 641091.0 ns, slowest 326088371.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-index-form: what a kept form of the registry index costs, part by part |
| Passes | 3 |
| Runs per pass | 5 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18f02b0e54b5fe3f |
| Counter frequency | 2300391126 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| decode_json | 34168941ns | 34153404ns | 29663944ns | 33022867ns | 42112159ns | -59.69% |
| decode_postcard | 24376706ns | 24796506ns | 18349192ns | 22863706ns | 34943223ns | -71.24% |
| decode_toml | 336638765ns | 326094162ns | 303982790ns | 328466869ns | 393810429ns | +297.16% |
| key_git_blob | 8635084ns | 8274156ns | 8007445ns | 8421843ns | 9902445ns | -89.81% |
| key_sha256 | 2873667ns | 2823122ns | 2722638ns | 2811764ns | 3210406ns | -96.61% |
| key_stat | 684253ns | 645896ns | 535898ns | 666654ns | 885403ns | -99.19% |
| key_tree | 2442137ns | 2245997ns | 1932742ns | 2360893ns | 3195262ns | -97.12% |
| parse | 84761445ns | 80195217ns | 76572922ns | 81155606ns | 103767486ns | base |
| read | 5522451ns | 5028339ns | 4456781ns | 5324697ns | 7181386ns | -93.48% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| decode_json | 34162462ns | 29659964ns | 42108215ns | -59.69% | 0.001 |
| decode_postcard | 24370612ns | 18344625ns | 34937181ns | -71.25% | 0.001 |
| decode_toml | 336631042ns | 303978991ns | 393805535ns | +297.18% | 0.000 |
| key_git_blob | 8628714ns | 8001927ns | 9896987ns | -89.82% | 0.003 |
| key_sha256 | 2864710ns | 2708692ns | 3203837ns | -96.62% | 0.010 |
| key_stat | 677494ns | 532439ns | 876908ns | -99.20% | 0.044 |
| key_tree | 2430479ns | 1928626ns | 3190798ns | -97.13% | 0.012 |
| parse | 84754748ns | 76566529ns | 103762570ns | base | 0.000 |
| read | 5514552ns | 4446685ns | 7174843ns | -93.49% | 0.005 |

## Performance model

- Peak throughput: **0.056 Gops/s** (key_stat; best 20% batches)
- Ops per call: 30000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| decode_json | 0.001 | 1.6% |
| decode_postcard | 0.001 | 2.1% |
| decode_toml | 0.000 | 0.2% |
| key_git_blob | 0.004 | 6.4% |
| key_sha256 | 0.011 | 18.9% |
| key_stat | 0.047 | 83.1% |
| key_tree | 0.014 | 24.0% |
| parse | 0.000 | 0.7% |
| read | 0.006 | 10.6% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| decode_json | 34168941ns | 34168941ns | -59.69% |
| decode_postcard | 24376706ns | 24376706ns | -71.24% |
| decode_toml | 336638765ns | 336638765ns | +297.16% |
| key_git_blob | 8635084ns | 8635084ns | -89.81% |
| key_sha256 | 2873667ns | 2873667ns | -96.61% |
| key_stat | 684253ns | 684253ns | -99.19% |
| key_tree | 2442137ns | 2442137ns | -97.12% |
| parse | 84761445ns | 84761445ns | base |
| read | 5522451ns | 5522451ns | -93.48% |

## Statistical comparison (algo; interval over worker processes; differences and their 95% bootstrap CI over paired batches)

| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| parse | 80189948ns | base | --- | [77064138, 83174861] | --- | --- | --- | --- |
| decode_json | 34149401ns | -46676227.6ns (-58.2%) | [-51379365, -43580785]ns | [30337962, 34587227] | YES | 0.0001 | 0.0001 | 0 |
| decode_postcard | 24782752ns | -59792080.0ns (-74.6%) | [-68046863, -51387710]ns | [18860690, 25432650] | YES | 0.0001 | 0.0001 | 0 |
| decode_toml | 326088372ns | +238330041.0ns (+297.2%) | [+228270710, +276894381]ns | [311365621, 372085300] | YES | 0.0001 | 0.0001 | 0 |
| key_git_blob | 8271099ns | -71988103.7ns (-89.8%) | [-77101410, -68407988]ns | [8191250, 8808461] | YES | 0.0001 | 0.0001 | 0 |
| key_sha256 | 2818644ns | -77429976.0ns (-96.6%) | [-85895682, -74223772]ns | [2719538, 2864621] | YES | 0.0001 | 0.0001 | 0 |
| key_stat | 641091ns | -79646191.4ns (-99.3%) | [-88049614, -76429283]ns | [534621, 766158] | YES | 0.0001 | 0.0001 | 0 |
| key_tree | 2221263ns | -78251040.0ns (-97.6%) | [-82950019, -74831896]ns | [1997634, 2708570] | YES | 0.0001 | 0.0001 | 0 |
| read | 5022726ns | -74316335.6ns (-92.7%) | [-80433248, -71728295]ns | [4543805, 6897514] | YES | 0.0001 | 0.0001 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | parse | decode_json | decode_postcard | decode_toml | key_git_blob | key_sha256 | key_stat | key_tree | read |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 80189948ns | -62.2% | -74.3% | +288.3% | -89.8% | -96.4% | -99.1% | -97.5% | -93.6% |
| 1 | 2 | 77064138ns | -55.3% | -67.0% | +382.8% | -88.6% | -96.3% | -99.0% | -97.1% | -91.0% |
| 1 | 3 | 83174861ns | -58.4% | -77.3% | +280.7% | -90.1% | -96.7% | -99.4% | -96.7% | -94.5% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| decode_json | -0.155 | ok |
| decode_postcard | -0.621 | HIGH- (thermal bounce) |
| decode_toml | -0.663 | HIGH- (thermal bounce) |
| key_git_blob | -0.657 | HIGH- (thermal bounce) |
| key_sha256 | -0.090 | ok |
| key_stat | -0.253 | moderate- |
| key_tree | -0.032 | ok |
| parse | -0.508 | HIGH- (thermal bounce) |
| read | -0.631 | HIGH- (thermal bounce) |

**Consistency summary:**

- **decode_json**: won 3/3, lost 0/3
- **decode_postcard**: won 3/3, lost 0/3
- **decode_toml**: won 0/3, lost 3/3
- **key_git_blob**: won 3/3, lost 0/3
- **key_sha256**: won 3/3, lost 0/3
- **key_stat**: won 3/3, lost 0/3
- **key_tree**: won 3/3, lost 0/3
- **read**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| decode_json | 199344885.2ns | 34162461.7ns | 583.5% | HIGH |
| decode_postcard | 207501446.1ns | 24370612.5ns | 851.4% | HIGH |
| decode_toml | 406061268.9ns | 336631042.3ns | 120.6% | HIGH |
| key_git_blob | 108649828.9ns | 8628713.8ns | 1259.2% | HIGH |
| key_sha256 | 115996315.5ns | 2864709.9ns | 4049.1% | HIGH |
| key_stat | 111034367.0ns | 677493.7ns | 16389.0% | HIGH |
| key_tree | 132510968.9ns | 2430478.9ns | 5452.1% | HIGH |
| parse | 137541985.8ns | 84754748.2ns | 162.3% | HIGH |
| read | 136361637.4ns | 5514551.5ns | 2472.8% | HIGH |

## Distribution (algo ns)

```
decode_json (n=15, range 29659963.6-42108214.6 ns)
  29659963.6 |##########################
  30282376.1 |#############
  30904788.7 |##########################
  31527201.2 |#############
  32149613.8 |
  32772026.3 |
  33394438.9 |
  34016851.4 |########################################
  34639264.0 |##########################
  35261676.5 |
  35884089.1 |
  36506501.6 |
  37128914.2 |
  37751326.7 |
  38373739.3 |
  38996151.8 |#############
  39618564.4 |
  40240976.9 |
  40863389.5 |
  41485802.0 |#############
  (1 below, 1 above range)

decode_postcard (n=15, range 18344625.0-34937180.6 ns)
  18344625.0 |##########################
  19174252.8 |
  20003880.6 |######
  20833508.3 |######
  21663136.1 |
  22492763.9 |
  23322391.7 |
  24152019.5 |######
  24981647.2 |########################################
  25811275.0 |
  26640902.8 |
  27470530.6 |
  28300158.4 |
  29129786.1 |
  29959413.9 |
  30789041.7 |
  31618669.5 |
  32448297.3 |
  33277925.0 |
  34107552.8 |
  (1 below, 1 above range)

decode_toml (n=15, range 303978991.4-393805535.1 ns)
  303978991.4 |####################
  308470318.6 |########################################
  312961645.8 |####################
  317452973.0 |####################
  321944300.1 |####################
  326435627.3 |####################
  330926954.5 |
  335418281.7 |####################
  339909608.9 |
  344400936.1 |
  348892263.2 |
  353383590.4 |########################################
  357874917.6 |
  362366244.8 |
  366857572.0 |
  371348899.1 |####################
  375840226.3 |
  380331553.5 |
  384822880.7 |####################
  389314207.9 |
  (2 below, 1 above range)

key_git_blob (n=15, range 8001927.4-9896987.2 ns)
  8001927.4 |########################################
  8096680.4 |########################################
  8191433.4 |########################################
  8286186.4 |####################
  8380939.4 |
  8475692.4 |
  8570445.4 |
  8665198.3 |
  8759951.3 |########################################
  8854704.3 |####################
  8949457.3 |
  9044210.3 |
  9138963.3 |
  9233716.3 |########################################
  9328469.2 |
  9423222.2 |
  9517975.2 |
  9612728.2 |
  9707481.2 |
  9802234.2 |
  (2 below, 1 above range)

key_sha256 (n=15, range 2708692.0-3203836.9 ns)
  2708692.0 |##########################
  2733449.2 |#############
  2758206.5 |#############
  2782963.7 |#############
  2807721.0 |#############
  2832478.2 |########################################
  2857235.5 |#############
  2881992.7 |
  2906750.0 |
  2931507.2 |
  2956264.5 |
  2981021.7 |
  3005778.9 |#############
  3030536.2 |#############
  3055293.4 |
  3080050.7 |
  3104807.9 |
  3129565.2 |
  3154322.4 |
  3179079.7 |
  (2 below, 1 above range)

key_stat (n=15, range 532439.3-876907.7 ns)
  532439.3 |########################################
  549662.8 |
  566886.2 |
  584109.6 |#############
  601333.0 |#############
  618556.4 |#############
  635779.8 |##########################
  653003.3 |
  670226.7 |
  687450.1 |
  704673.5 |
  721896.9 |#############
  739120.4 |
  756343.8 |##########################
  773567.2 |
  790790.6 |
  808014.0 |#############
  825237.4 |
  842460.9 |
  859684.3 |
  (1 below, 2 above range)

key_tree (n=15, range 1928626.2-3190798.1 ns)
  1928626.2 |##########
  1991734.8 |##########
  2054843.4 |##########
  2117952.0 |##########
  2181060.6 |########################################
  2244169.2 |
  2307277.8 |
  2370386.4 |
  2433494.9 |
  2496603.5 |
  2559712.1 |##########
  2622820.7 |##########
  2685929.3 |##########
  2749037.9 |##########
  2812146.5 |
  2875255.1 |
  2938363.7 |##########
  3001472.3 |
  3064580.9 |
  3127689.5 |
  (1 below, 1 above range)

parse (n=15, range 76566529.3-103762569.7 ns)
  76566529.3 |########################################
  77926331.4 |##########
  79286133.4 |####################
  80645935.4 |##########
  82005737.4 |##########
  83365539.4 |
  84725341.4 |##########
  86085143.5 |
  87444945.5 |##########
  88804747.5 |
  90164549.5 |
  91524351.5 |
  92884153.6 |
  94243955.6 |
  95603757.6 |
  96963559.6 |
  98323361.6 |
  99683163.6 |##########
  101042965.7 |
  102402767.7 |
  (1 below, 2 above range)

read (n=15, range 4446685.3-7174843.2 ns)
  4446685.3 |########################################
  4583093.2 |####################
  4719501.1 |####################
  4855909.0 |########################################
  4992316.9 |########################################
  5128724.8 |
  5265132.7 |
  5401540.6 |
  5537948.5 |
  5674356.4 |
  5810764.3 |####################
  5947172.2 |
  6083580.1 |
  6219988.0 |####################
  6356395.9 |####################
  6492803.8 |
  6629211.6 |
  6765619.5 |####################
  6902027.4 |####################
  7038435.3 |
  (1 below, 1 above range)

```

## Diagnostics

- **decode_json**: bridge=499.7% of algo (FFI overhead may distort results)
- **decode_postcard**: CV=34.4% (high variance, measurements may be unstable)
- **decode_postcard**: bridge=682.4% of algo (FFI overhead may distort results)
- **decode_toml**: bridge=119.5% of algo (FFI overhead may distort results)
- **key_git_blob**: bridge=1269.0% of algo (FFI overhead may distort results)
- **key_sha256**: bridge=4072.8% of algo (FFI overhead may distort results)
- **key_stat**: bridge=17035.3% of algo (FFI overhead may distort results)
- **key_tree**: CV=20.2% (high variance, measurements may be unstable)
- **key_tree**: bridge=5913.3% of algo (FFI overhead may distort results)
- **parse**: bridge=167.4% of algo (FFI overhead may distort results)
- **read**: bridge=2778.9% of algo (FFI overhead may distort results)
