# registry-load: today's loader against the table carrier and the gather

4 variants, 30 samples per variant.
Baseline: **today_all**

## Highlights

Baseline for all deltas below: **today_all**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### today_one beats baseline by 65% (significant)

today_one is -37.28 ms (65%) faster than baseline today_all, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### table_all is an outlier: 3.2x slower than the field

table_all (62.63 ms) is 3.2x the fastest (19.39 ms), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### today_one is fastest but the noisiest (CV 19.0%)

today_one wins on median (19.39 ms) yet has the highest variance (CV 19.0%), while table_one is the steadiest (CV 5.2%, 19.95 ms).

_Why it matters:_ For latency-sensitive or tail-bound paths, the steadier variant can beat the faster-on-average one; weigh peak vs consistency.

### today_one shows alternating (throttle bounce) (autocorr -0.59)

today_one's per-pass series has lag-1 autocorrelation -0.59, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Two tiers: {today_one, table_one} vs {today_all, table_all} (186% apart)

The field splits into a fast tier {today_one, table_one} and a slow tier {today_all, table_all} with a 186% jump between them - a qualitative difference, not a gradient.

_Why it matters:_ A tier split usually reflects a mechanism boundary (branchless vs branch, cached vs not); the tier, not the exact rank, is the finding.

### Wide spread: slowest is 3.2x the fastest

Fastest today_one (19.39 ms) to slowest table_all (62.63 ms): 3.2x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### Speed leader today_one vs stability leader table_one (+3% speed for 3.6x steadier)

today_one is fastest (19.39 ms, CV 19.0%); table_one gives up 2.9% median for 3.6x lower variance (CV 5.2%).

_Why it matters:_ The pick depends on priority: peak throughput vs predictable latency. Both are defensible; name which the workload needs.

### today_one is inconsistent: worst-20% is 1.5x its best-20%

today_one's best 20% of batches run at 16.93 ms but its worst 20% at 25.74 ms (1.5x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: today_one** at 19387391.0 ns median (-66.1% vs baseline)
- 2 variants significantly faster than baseline
- 1 variant significantly slower than baseline
- Spread: 3.23x (fastest 19387391.0 ns, slowest 62626860.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-load: today's loader against the table carrier and the gather |
| Passes | 3 |
| Runs per pass | 10 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee41568d9e50e7 |
| Counter frequency | 2300322548 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| table_all | 64618647ns | 62630206ns | 60938041ns | 63583439ns | 71404880ns | +8.76% |
| table_one | 20226753ns | 19962724ns | 19298828ns | 20018007ns | 21780915ns | -65.96% |
| today_all | 59413281ns | 57111016ns | 55075005ns | 57645203ns | 69055791ns | base |
| today_one | 20575040ns | 19390666ns | 16932171ns | 20065646ns | 25746090ns | -65.37% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| table_all | 64613580ns | 60930269ns | 71400413ns | +8.76% | 0.000 |
| table_one | 20223376ns | 19296000ns | 21776252ns | -65.96% | 0.000 |
| today_all | 59409280ns | 55069760ns | 69051042ns | base | 0.000 |
| today_one | 20571555ns | 16929991ns | 25743379ns | -65.37% | 0.000 |

## Performance model

- Peak throughput: **0.001 Gops/s** (today_one; best 20% batches)
- Ops per call: 10000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| table_all | 0.000 | 27.0% |
| table_one | 0.001 | 84.8% |
| today_all | 0.000 | 29.6% |
| today_one | 0.001 | 87.3% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| table_all | 64618647ns | 64618647ns | +8.76% |
| table_one | 20226753ns | 20226753ns | -65.96% |
| today_all | 59413281ns | 59413281ns | base |
| today_one | 20575040ns | 20575040ns | -65.37% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| today_all | 57108160ns | base | --- | [56557352, 58607382] | --- | --- | --- | --- |
| table_all | 62626861ns | +5205993.8ns (+9.1%) | [+4512338, +6553668]ns | [61925471, 64834823] | YES | 0.0000 | 0.0000 | 0 |
| table_one | 19954504ns | -37201678.0ns (-65.1%) | [-38399325, -36137057]ns | [19716340, 20370057] | YES | 0.0000 | 0.0000 | 0 |
| today_one | 19387391ns | -37283733.5ns (-65.3%) | [-40442950, -34452909]ns | [17202722, 23756248] | YES | 0.0000 | 0.0000 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | today_all | table_all | table_one | today_one |
|---|---|---|---|---|---|
| 1 | 1 | 55950270ns | +9.7% | -62.9% | -64.2% |
| 1 | 2 | 57515197ns | +8.1% | -66.2% | -55.5% |
| 1 | 3 | 61292882ns | +11.4% | -67.7% | -72.2% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| table_all | -0.108 | ok |
| table_one | -0.349 | moderate- |
| today_all | -0.036 | ok |
| today_one | -0.586 | HIGH- (thermal bounce) |

**Consistency summary:**

- **table_all**: won 0/3, lost 3/3
- **table_one**: won 3/3, lost 0/3
- **today_one**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| table_all | 1189.6ns | 64613580.1ns | 0.0% |  |
| table_one | 935.0ns | 20223376.5ns | 0.0% |  |
| today_all | 1293.0ns | 59409280.3ns | 0.0% |  |
| today_one | 1034.3ns | 20571554.6ns | 0.0% |  |

## Distribution (algo ns)

```
table_all (n=30, range 60930269.0-71400412.7 ns)
  60930269.0 |########################
  61453776.2 |########################################
  61977283.4 |########################
  62500790.6 |################
  63024297.8 |########
  63547804.9 |########
  64071312.1 |
  64594819.3 |########################
  65118326.5 |
  65641833.7 |
  66165340.9 |
  66688848.1 |########
  67212355.2 |################
  67735862.4 |
  68259369.6 |########
  68782876.8 |################
  69306384.0 |
  69829891.2 |
  70353398.4 |
  70876905.5 |########
  (3 below, 2 above range)

table_one (n=30, range 19296000.1-21776252.2 ns)
  19296000.1 |##############################
  19420012.7 |####################
  19544025.3 |##############################
  19668037.9 |########################################
  19792050.5 |##########
  19916063.1 |##############################
  20040075.7 |####################
  20164088.3 |
  20288100.9 |##########
  20412113.6 |##############################
  20536126.2 |
  20660138.8 |####################
  20784151.4 |
  20908164.0 |
  21032176.6 |##########
  21156189.2 |##########
  21280201.8 |
  21404214.4 |##########
  21528227.0 |##########
  21652239.6 |
  (1 below, 1 above range)

today_all (n=30, range 55069760.2-69051041.7 ns)
  55069760.2 |#################
  55768824.3 |###########
  56467888.3 |########################################
  57166952.4 |######################
  57866016.5 |#####
  58565080.6 |###########
  59264144.6 |
  59963208.7 |
  60662272.8 |###########
  61361336.9 |
  62060401.0 |#####
  62759465.0 |#####
  63458529.1 |
  64157593.2 |#####
  64856657.3 |
  65555721.3 |
  66254785.4 |
  66953849.5 |
  67652913.6 |
  68351977.7 |
  (3 below, 3 above range)

today_one (n=30, range 16929990.5-25743378.9 ns)
  16929990.5 |########################################
  17370660.0 |########
  17811329.4 |
  18251998.8 |
  18692668.2 |
  19133337.6 |########
  19574007.1 |####
  20014676.5 |####
  20455345.9 |
  20896015.3 |
  21336684.7 |
  21777354.2 |
  22218023.6 |####
  22658693.0 |
  23099362.4 |
  23540031.8 |########
  23980701.3 |####
  24421370.7 |####
  24862040.1 |####
  25302709.5 |########
  (2 below, 4 above range)

```
