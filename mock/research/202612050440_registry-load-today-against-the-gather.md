# registry-load: today's loader against the table carrier and the gather

Round `202612050145-wbph`, step 5 of its build order. Run `20261205T042808Z-de3c32a-dirty`, machine class `linux-x86_64-c4-container-intel` (4 cpus, load 2.62 at start), profile `opt-level=3, lto="fat", codegen-units=1`, 30 samples a variant, under `mock/benches/results/registry-load/registry-load_n<point>/linux-x86_64-c4-container-intel/20261205T042808Z-de3c32a-dirty/`. Dirty because the arms were uncommitted when it ran; the crate source was `de3c32a`.

## What was measured

Four arms over a registry generated on disk by `registry-load-world`, each reading every file through `RegistryStores::directory`:

- `today_all`: the config parsed into `RegistryNamespace`, then `load_registry_from` over every file, rows held as text, no check.
- `today_one`: the same with the wanted set `k0`, so a file with no `[[k0]]` header is not parsed.
- `table_all`: the config folded into `Kinds`, every file read by `Table` through `tomlfuse-parse`, every value typed, then `close` with its rules over the whole set.
- `table_one`: the same, passing over a file with no `[[k0]]` header before the carrier.

Points: 100, 1000 and 10000 rows over three kinds, and 3000 rows over fifteen kinds, the shape of the largest consumer registry. Each arm outputs 1 where it gave every row it should, and validation passed for all.

## Medians

| rows | today_all | table_all | delta | today_one | table_one | delta |
|---|---|---|---|---|---|---|
| 100 | 565.49 us | 1.04 ms | +0.47 ms | 227.54 us | 589.59 us | +0.36 ms |
| 1000 | 7.32 ms | 5.52 ms | -1.80 ms | 1.74 ms | 2.84 ms | +1.10 ms |
| 3000 (15 kinds) | 16.66 ms | 16.97 ms | +0.31 ms | 2.20 ms | 2.87 ms | +0.67 ms |
| 10000 | 57.11 ms | 62.63 ms | +5.52 ms | 19.39 ms | 19.95 ms | +0.56 ms |

## What it decides

The gather costs about what today's loader costs while also typing every value and running the rules over the whole set: within 10 percent at 3000 and 10000 rows, faster at 1000, and half a millisecond more at 100, where the fold of the declarations, done on every load, dominates. The partial load keeps its win on the new path: a single kind of fifteen loads in 2.87 ms against 16.97 ms whole. `today_one` at 10000 rows is the noisiest arm (CV 19 percent, lag-1 autocorrelation -0.59), so its median there is the least firm number of the table.

## What it does not decide

One machine class, one run. The world is uniform, five fields a kind and fifty rows a file, so a registry of a few very large files, or long text fields, is not priced. Today's loader checks nothing, so the comparison prices typing and the whole-set rules together against no check at all; the separate cost of today's schema check through taplo is not in it.

## Since the switch

The arms `today_all` and `today_one` measured the loader the switch of round `202612050145-wbph` deleted, so they are gone with it; the bench keeps `table_all` and `table_one`, and the results of the run above stay as they were committed.
