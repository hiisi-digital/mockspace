# registry-load: today's loader against the table carrier and the gather

4 variants, 30 samples per variant.
Baseline: **today_all**

## Highlights

Baseline for all deltas below: **today_all**. (Deltas are paired `variant - baseline` medians; `*` marks a CI that excludes zero.)

### Baseline (today_all) is the SLOWEST variant; every rival beats it

The declared/defaulted baseline today_all has the worst median (7.32 ms). Every delta is therefore measured against the worst performer, which flatters all rivals and compresses the differences that matter among them (e.g. fastest today_one at 1.74 ms).

_Why it matters:_ A baseline picked by accident (often the first variant to run / sort) silently skews every comparison. Re-baseline via `[bench.<name>.normalise]` on a representative variant.

### today_one dominates: 64% faster than the next best (table_one)

today_one (1.74 ms) leads table_one (2.84 ms) by 64%, a clear separation rather than a photo finish. CV 14.5%.

_Why it matters:_ A dominant, well-separated winner is a safe default pick for this workload shape.

### today_one beats baseline by 76% (significant)

today_one is -5.57 ms (76%) faster than baseline today_all, with a CI that excludes zero.

_Why it matters:_ A large, significant improvement over the current baseline is a concrete reason to switch.

### today_all is an outlier: 4.2x slower than the field

today_all (7.32 ms) is 4.2x the fastest (1.74 ms), well off the pack.

_Why it matters:_ A >2x outlier is almost never the right choice; if it is intentional (e.g. it buys correctness), say so explicitly.

### table_one shows alternating (throttle bounce) (autocorr -0.61)

table_one's per-pass series has lag-1 autocorrelation -0.61, indicating alternating (throttle bounce). Its timing may not be at steady state.

_Why it matters:_ Autocorrelated samples violate the independence the CIs assume; the interval is optimistic until the drift is warmed out or cooled down.

### Wide spread: slowest is 4.2x the fastest

Fastest today_one (1.74 ms) to slowest today_all (7.32 ms): 4.2x. The strategy choice matters a lot for this workload.

_Why it matters:_ A wide field means the strategy is load-bearing here; getting it right (or wrong) has large consequences.

### today_all is inconsistent: worst-20% is 2.4x its best-20%

today_all's best 20% of batches run at 4.99 ms but its worst 20% at 12.19 ms (2.4x) - a bimodal or bursty profile the median hides.

_Why it matters:_ A fat tail matters for latency budgets even when the median looks fine; a steadier variant may serve better under load.

## Key findings

- **Fastest: today_one** at 1736248.6 ns median (-76.3% vs baseline)
- 2 variants significantly faster than baseline
- Spread: 4.21x (fastest 1736248.6 ns, slowest 7316555.9 ns)

## Methodology

| Parameter | Value |
|---|---|
| Workload | registry-load: today's loader against the table carrier and the gather |
| Passes | 3 |
| Runs per pass | 10 |
| Batch size | 1 |
| Harness runs | 1 |
| Cooldown schedule | 0ms |
| Master seed | 0x18ee412f7f0ba58b |
| Counter frequency | 2300322548 Hz |
| Drift correction | none |

## End-to-end (all cooldowns combined)

| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |
|---|---|---|---|---|---|---|
| table_all | 5609800ns | 5523669ns | 5401913ns | 5553565ns | 5986394ns | -26.08% |
| table_one | 2672923ns | 2840893ns | 2031260ns | 2740216ns | 3112709ns | -64.78% |
| today_all | 7589369ns | 7318460ns | 4987749ns | 6920646ns | 12197156ns | base |
| today_one | 1810734ns | 1738647ns | 1675311ns | 1747873ns | 2134741ns | -76.14% |

## Function-under-test only (all cooldowns combined)

| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |
|---|---|---|---|---|---|
| table_all | 5607799ns | 5401058ns | 5983972ns | -26.07% | 0.000 |
| table_one | 2671070ns | 2029222ns | 3111346ns | -64.79% | 0.000 |
| today_all | 7585320ns | 4986464ns | 12189208ns | base | 0.000 |
| today_one | 1809100ns | 1674895ns | 2130427ns | -76.15% | 0.001 |

## Performance model

- Peak throughput: **0.001 Gops/s** (today_one; best 20% batches)
- Ops per call: 1000

| Variant | Gops/s (median) | % of peak |
|---|---|---|
| table_all | 0.000 | 30.3% |
| table_one | 0.000 | 59.0% |
| today_all | 0.000 | 22.9% |
| today_one | 0.001 | 96.5% |

## Per-cooldown breakdown (e2e mean)

| Variant | 0ms | avg | Δ avg |
|---|---|---|---|
| table_all | 5609800ns | 5609800ns | -26.08% |
| table_one | 2672923ns | 2672923ns | -64.78% |
| today_all | 7589369ns | 7589369ns | base |
| today_one | 1810734ns | 1810734ns | -76.14% |

## Statistical comparison (algo, 95% bootstrap CI)

| Variant | median | Δ median | Δ CI | 95% CI | sig? | adj. p | sign p | ties |
|---|---|---|---|---|---|---|---|---|
| today_all | 7316556ns | base | --- | [5272326, 7579469] | --- | --- | --- | --- |
| table_all | 5522175ns | no significant difference | [-2146993, +249767]ns | [5445591, 5661575] | no | 0.2005 | 0.2005 | 0 |
| table_one | 2839440ns | -4257027.7ns (-58.2%) | [-4499595, -2994524]ns | [2426816, 3054337] | YES | 0.0000 | 0.0000 | 0 |
| today_one | 1736249ns | -5574496.4ns (-76.2%) | [-5880343, -3468955]ns | [1705607, 1785104] | YES | 0.0000 | 0.0000 | 0 |

## Per-pass consistency (nonstop algo, Δ vs baseline)

| Run | Pass | today_all | table_all | table_one | today_one |
|---|---|---|---|---|---|
| 1 | 1 | 5013228ns | +13.2% | -49.4% | -63.7% |
| 1 | 2 | 7342399ns | -26.1% | -58.1% | -76.5% |
| 1 | 3 | 9597572ns | -41.9% | -75.9% | -82.2% |

**Autocorrelation (lag-1) per-pass series:**

| Variant | r₁ | note |
|---|---|---|
| table_all | -0.568 | HIGH- (thermal bounce) |
| table_one | -0.612 | HIGH- (thermal bounce) |
| today_all | -0.000 | ok |
| today_one | -0.084 | ok |

**Consistency summary:**

- **table_all**: won 2/3, lost 1/3
- **table_one**: won 3/3, lost 0/3
- **today_one**: won 3/3, lost 0/3

## Bridge overhead per variant

| Variant | mean bridge | algo mean | bridge % | flag |
|---|---|---|---|---|
| table_all | 479.4ns | 5607798.9ns | 0.0% |  |
| table_one | 407.1ns | 2671069.6ns | 0.0% |  |
| today_all | 744.5ns | 7585320.4ns | 0.0% |  |
| today_one | 380.0ns | 1809099.6ns | 0.0% |  |

## Distribution (algo ns)

```
table_all (n=30, range 5401058.1-5983972.1 ns)
  5401058.1 |################################
  5430203.8 |########################################
  5459349.5 |################
  5488495.2 |########
  5517640.9 |
  5546786.6 |########
  5575932.3 |########
  5605078.0 |########
  5634223.7 |################
  5663369.4 |########
  5692515.1 |################
  5721660.8 |################
  5750806.5 |
  5779952.2 |
  5809097.9 |
  5838243.6 |
  5867389.3 |
  5896535.0 |
  5925680.7 |
  5954826.4 |########
  (3 below, 4 above range)

table_one (n=30, range 2029221.6-3111345.7 ns)
  2029221.6 |####################
  2083327.8 |#####
  2137434.0 |
  2191540.2 |#####
  2245646.4 |
  2299752.6 |
  2353858.8 |#####
  2407965.0 |
  2462071.2 |#####
  2516177.4 |
  2570283.6 |#####
  2624389.8 |
  2678496.0 |##########
  2732602.2 |
  2786708.4 |#####
  2840814.6 |#####
  2894920.9 |
  2949027.1 |##########
  3003133.3 |##########
  3057239.5 |########################################
  (3 below, 2 above range)

today_all (n=30, range 4986464.3-12189208.0 ns)
  4986464.3 |########################################
  5346601.5 |#####
  5706738.7 |
  6066875.9 |
  6427013.1 |
  6787150.2 |
  7147287.4 |########################################
  7507424.6 |######################
  7867561.8 |
  8227699.0 |#####
  8587836.2 |#####
  8947973.3 |#####
  9308110.5 |
  9668247.7 |
  10028384.9 |#####
  10388522.1 |
  10748659.3 |
  11108796.4 |#####
  11468933.6 |
  11829070.8 |
  (3 below, 3 above range)

today_one (n=30, range 1674895.4-2130426.9 ns)
  1674895.4 |########################################
  1697671.9 |########################################
  1720448.5 |########################################
  1743225.1 |####################
  1766001.7 |########################################
  1788778.3 |####################
  1811554.8 |####################
  1834331.4 |####################
  1857108.0 |
  1879884.6 |
  1902661.1 |
  1925437.7 |
  1948214.3 |##########
  1970990.9 |
  1993767.5 |
  2016544.0 |
  2039320.6 |
  2062097.2 |
  2084873.8 |
  2107650.3 |
  (3 below, 2 above range)

```

## Diagnostics

- **today_all**: CV=37.9% (high variance, measurements may be unstable)
