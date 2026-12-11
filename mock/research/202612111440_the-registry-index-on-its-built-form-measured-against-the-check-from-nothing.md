# The registry index on its built form, measured against the check from nothing

The bench `registry-cold` times the check of a generated registry from nothing and through the registry index, at five sizes, directly over files and over git refs. This note says what the run made on the built form measured, which cells the gate holds it to, and what stands in the way of naming it.

## The run

- Run `20261211T135338Z-28f5016a`, under `mock/benches/results/registry-cold/registry-cold_n<point>/linux-x86_64-c4-container-intel/`, made from a committed tree that was not marked dirty. The one run was made once and not made again. It holds sixteen arms; the bench has since gained `index_part_sources` and `lint_open_bare`, which changes the inputs it is built from, so the run counts for nothing of the gate from that change on.
- Profile: the harness's pinned release profile, `opt-level=3`, fat LTO, one codegen unit; 3 passes of 5 runs a cell, 16 arms at each of 5 points. The run took 2705 s.
- The bench declares `[quiet]` with `cpu_pressure_max = 10` and `processes_max = 2` (`cargo`, `rustc`). The harness reads the cpu pressure over the timed window and the build processes at its start and end.
- The load the machine was under, from the run's `meta.json`: cpu pressure over the timed window 20.0, 5.6, 25.9, 23.2 and 17.9 per cent at the points 100, 1000, 3000, 10000 and 30000; one-minute load at the start of the point 1.9, 0.73, 15.5, 6.8 and 7.5, on four cpus. No cargo or rustc process was counted at the start or the end of any point, which says nothing of what else the machine ran in between: the pressure above is the measure of that.
- Verdicts: unmet at 100, 3000, 10000 and 30000, met at 1000. A cell the machine was too busy for carries `unmet` and writes no `summary.tsv`; the cells below are read from `meta.json`, where the harness writes them whatever the verdict. A number is quoted with its verdict, 3 workers and coverage 0.75.
- Every arm validated over two seeds and was deterministic before it was timed. The two arms added here, `index_warm_churned` and `index_warm_rollover`, output 1 only where the check gave every row, found nothing and carried no source, and the churned one only after ten rounds of edits were made, the rollover one only where the store holds the files of two generations afterwards.

## The numbers

Medians in ms, with the upper bound of the 95 per cent interval in brackets. `check` is `registry_check`, `warm` is `registry_index_warm`, `churned` and `rollover` are `index_warm_churned` and `index_warm_rollover`, `first` is `index_cold`. The last two columns are the check over refs from nothing and through a warm index.

| rows | verdict | check | warm | churned | rollover | first | ref check | ref warm |
|---|---|---|---|---|---|---|---|---|
| 100 | unmet | 1.409 (2.022) | 1.877 (1.900) | 1.334 (1.702) | 1.284 (2.099) | 2.070 (2.198) | 56.97 (112.4) | 48.41 (53.66) |
| 1000 | met | 10.43 (14.83) | 7.433 (11.37) | 8.268 (9.236) | 7.952 (39.59) | 10.50 (14.67) | 123.8 (131.2) | 51.00 (58.99) |
| 3000 | unmet | 32.88 (36.11) | 24.26 (25.14) | 27.49 (28.73) | 28.60 (30.23) | 32.47 (34.73) | 548.7 (865.4) | 267.1 (288.8) |
| 10000 | unmet | 138.9 (198.7) | 119.5 (133.6) | 111.6 (117.1) | 114.3 (115.5) | 132.6 (137.4) | 949.3 (1344) | 163.7 (182.2) |
| 30000 | unmet | 476.4 (690.7) | 379.3 (422.1) | 371.7 (473.6) | 374.0 (411.6) | 514.8 (698.5) | 3039 (3112) | 443.3 (543.6) |

The gate compares each warm arm's upper bound with the check's median at the same point, and a first run's excess over the check divided by what one warm run saves.

- At 100 rows the cells are `unmet` and decide nothing. Their comparison is recorded as a result: the warm check's median is above the check from nothing's by 0.47 ms, and the upper bounds are above the check's median by 0.491 ms (`registry_index_warm`), 0.293 ms (`index_warm_churned`) and 0.690 ms (`index_warm_rollover`), a first run's excess being 0.661 ms.
- At 1000 rows `registry_index_warm` stands above by 0.931 ms and `index_warm_rollover` by 29.158 ms. The rollover's interval is far wider than its median (7.952 against 39.59): one of its runs in the new generation cost several times the rest. `index_warm_churned` is below, by 1.198 ms.
- At 3000, 10000 and 30000 rows every warm arm's upper bound is at or below the check's median, by 2.66, 5.25 and 2.76 ms at the closest arm, and a first run costs less than the check at 3000 and 10000 and 38.46 ms more at 30000, which one warm run's saving of 97.07 ms pays back in 0.40 runs.
- The ref arms are under the same comparison at every point: the warm check over refs has its upper bound below the check from nothing's median, by 3.3 ms at 100 rows and by 64.8, 259.9, 767.1 and 2495 ms at the larger sizes. It reads no source.

## What it decides and what it does not

- The gate is not passed. The one point whose cell is `met`, 1000 rows, fails the comparison: the upper bound of `registry_index_warm` is above the check's median by 0.931 ms and that of `index_warm_rollover` by 29.158 ms. At 100, 3000, 10000 and 30000 rows the cells are `unmet` for the machine's load and decide nothing; their comparisons are kept as results.
- The run is not made again. A run on a machine as quiet as the bench declares may meet the bounds at the other points; these cells do not show whether they pass there.
- `index_open`, the open of the index's store alone, took 0.083 ms at 100 rows and 0.533 ms at 1000. No arm times the digests of the sources or the decode of the records apart from the rest of a warm check, so these cells say nothing of how the 1000-row difference divides.
- The rollover at 1000 rows is one run in a distribution, a first open of a new generation writing every record again. Its interval says it is rare or slow, not which. That the churned and rollover arms are at most 18 per cent above the plain warm arm's median at 3000 rows, and at or below it at 10000 and 30000, says the store's growth after ten rounds of edits, and the rewriting of every record into a new generation, cost little beside the check there.
- Nothing here prices a project whose sources are mostly not files of the work tree, and nothing prices the typing and the close of the registry, which run on every load whether a source was carried or taken from an entry.
