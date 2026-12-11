# The registry index on its built form, measured with every arm

The bench `registry-cold` times the check of a generated registry from nothing and through the registry index, at five sizes, directly over files and over git refs. This note says what three runs of all eighteen arms measured, under which verdicts, and what that decides about the gate.

## The runs

All three were made from a committed tree that was not marked dirty, with the bench's inputs the same in each, under `mock/benches/results/registry-cold/registry-cold_n<point>/linux-x86_64-c4-container-intel/`. The profile is the harness's pinned release profile, `opt-level=3`, fat LTO, one codegen unit; 3 passes of 5 runs a cell, 18 arms at each of 5 points, 3 workers and coverage 0.75 at every cell quoted. Every arm validated over two seeds and was deterministic before it was timed. The bench declares `[quiet]` with `cpu_pressure_max = 10` and `processes_max = 2`.

- `20261211T191243Z-1a6695ba`: every cell `unmet`. The cpu pressure over the timed window was 13.06, 13.81, 10.28, 29.61 and 44.41 per cent at the points 100, 1000, 3000, 10000 and 30000, and two `cargo` or `rustc` processes were counted at the start and the end of the last. The run was led by a hold of 1800 s, which lapsed after more than a half of the 3054 s the run took, so the later points ran with other work on the machine.
- `20261211T200754Z-6b3b3c6d`: `met` at 100, 3000, 10000 and 30000, `unmet` at 1000 (cpu pressure 10.08 per cent against 10). The hold was lengthened to cover the run.
- `20261211T205818Z-4b810c27`: `met` at every point, the cpu pressure being 4.42, 3.05, 3.83, 7.20 and 7.26 per cent and the processes counted 0, 1, 0, 0 and 0 at the start of the points in that order and 0 at the end.

A cell the machine was too busy for carries `unmet` and writes no `summary.tsv`; the numbers of those are read from `meta.json`, where the harness writes them whatever the verdict. The runs stay as the harness wrote them, and no fourth run is made.

## The numbers of the third run

Medians in ms, with the upper bound of the 95 per cent interval in brackets for the warm arms. `check` is `registry_check`, `warm` is `registry_index_warm`, `churned` and `rollover` are `index_warm_churned` and `index_warm_rollover`, `first` is `index_cold`, and the last two columns are `ref_check` and `ref_index_warm`.

| rows | verdict | check | warm | churned | rollover | first | ref check | ref warm |
|---|---|---|---|---|---|---|---|---|
| 100 | met | 1.324 | 1.209 (34.97) | 1.273 (1.275) | 1.463 (2.093) | 1.464 | 49.46 | 39.49 (42.66) |
| 1000 | met | 8.969 | 7.857 (8.321) | 7.890 (8.279) | 7.436 (8.240) | 9.354 | 124.0 | 45.43 (47.97) |
| 3000 | met | 31.90 | 23.91 (28.93) | 26.11 (31.08) | 28.68 (29.07) | 36.92 | 448.0 | 257.1 (335.6) |
| 10000 | met | 117.8 | 105.1 (108.8) | 100.8 (108.2) | 105.7 (108.7) | 128.5 | 897.6 | 141.2 (144.2) |
| 30000 | met | 399.7 | 319.2 (335.4) | 356.9 (372.2) | 351.4 (354.0) | 428.5 | 2515 | 394.8 (417.2) |

The gate holds each warm arm's upper bound against the check's median at the same point, and a first run's excess over the check against what one warm run saves, at most ten warm runs to pay it back. The upper bound minus the check's median, in ms:

| rows | warm | churned | rollover | first run's payback in warm runs |
|---|---|---|---|---|
| 100 | +33.642 | -0.050 | +0.768 | 1.21 |
| 1000 | -0.648 | -0.690 | -0.729 | 0.35 |
| 3000 | -2.971 | -0.815 | -2.832 | 0.63 |
| 10000 | -8.960 | -9.548 | -9.077 | 0.85 |
| 30000 | -64.283 | -27.509 | -45.678 | 0.36 |

The ref arms pass at every point: the upper bound of `ref_index_warm` is below the median of `ref_check` by 6.80, 76.07, 112.4, 753.4 and 2098 ms.

Beside the check, `index_open`, the open of the index's store alone, took 0.084, 0.604, 2.375, 1.933 and 6.601 ms; `index_part_sources`, the listing a load through the index begins with, 0.022, 0.042, 0.145, 0.262 and 0.764 ms; `lint_open_bare`, the open of the lints' store with the index kept beside it, 0.048, 0.051, 0.345, 0.049 and 0.165 ms.

## The other two runs

The upper bound minus the check's median, in ms, for the cells whose verdict is `met`, read from `meta.json`:

| run, rows | warm | churned | rollover |
|---|---|---|---|
| `...200754Z`, 100 | +0.056 | -0.301 | -0.241 |
| `...200754Z`, 3000 | -5.980 | +11.181 | -8.210 |
| `...200754Z`, 10000 | -9.691 | +13.742 | +45.136 |
| `...200754Z`, 30000 | -82.486 | -115.035 | -93.512 |

The cells of the first run and of the second run's 1000 rows are `unmet` and decide nothing; their numbers are in the results.

## What it decides and what it does not

- The gate is not passed. In the third run, the only run whose five cells are all `met`, the upper bound of `registry_index_warm` at 100 rows is above the check's median by 33.642 ms, and that of `index_warm_rollover` by 0.768 ms. At 1000 rows and above every warm arm is below, and every first run pays back within one warm run.
- The second run, whose met cells count as results, fails at 100 rows by 0.056 ms for `registry_index_warm`, at 3000 rows for `index_warm_churned` by 11.181 ms, and at 10000 rows for `index_warm_churned` and `index_warm_rollover` by 13.742 and 45.136 ms. The gate asks every run that counts to pass, and the first two runs have cells that are `unmet`, so no set of these runs passes it.
- The 33.642 ms at 100 rows is a wide upper bound and not a slow median: the median of the warm check there is 1.209 ms, below the check's 1.324 ms, and the interval runs to 34.966 ms. An interval that wide, with the median where it is, says that some run of a load through the index at 100 rows was far slower than the rest, rare or slow, and not which. No arm times it apart.
- At 100 rows the margins are the width of the noise: the warm arm's median is below the check's by 0.115 ms and the first run's excess is 0.140 ms. The same arms at 1000 rows and above are below the check by 1.1 ms or more at the median.
- The numbers say nothing of a project whose sources are mostly not files of the work tree, and nothing prices the typing and the close of the registry, which run on every load whether a source was carried or taken from an entry.
- The constant that names a run of `registry-cold` therefore names none.
