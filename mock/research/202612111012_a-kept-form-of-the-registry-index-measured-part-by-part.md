# A kept form of the registry index, measured part by part

The bench `registry-index-form` times, over the generated world of `registry-cold`, each part a kept form of the registry index would add or spare: the read and the parse a kept entry could stand in for, the decode of every source's record of raw rows in three encodings, and four keys a source could be found under. This note says what was measured, the numbers, and what they decide and do not.

## The run

- Run `20261211T095357Z-fa65ab0c`, under `mock/benches/results/registry-index-form/registry-index-form_n<point>/linux-x86_64-c4-container-intel/`, made from a committed tree.
- Profile: the harness's pinned release profile, `opt-level=3`, fat LTO, one codegen unit; 3 passes of 5 runs a cell.
- The bench declares `[quiet]` `cpu_pressure_max = 50` and `processes_max = 2` (`cargo`, `rustc`). Every cell carries the verdict `met`. The one-minute load the harness recorded was at most 2.1, 0.62, 2.55, 2.16 and 1.68 at the five points, on four cpus.
- Points are rows: 100, 1000 and 10000 over three kinds, 3000 over fifteen, 30000 over three, fifty rows a file.
- Every arm outputs 1 only where its part gave the whole of what it should, checked against an answer made another way: the decoded records against the carried reads row for row, the blob id of the first file against `git hash-object`, the tree's ids against the same, the stated lengths against the world's bytes.

## The numbers

Medians in ms, with the 95 per cent interval.

| rows | read | parse | decode, toml_edit | decode, JSON | decode, postcard |
|---|---|---|---|---|---|
| 100 | 0.026 (0.025-0.026) | 0.207 (0.198-0.338) | 1.095 (1.082-1.102) | 0.072 (0.070-0.074) | 0.043 (0.042-0.062) |
| 1000 | 0.140 (0.121-0.181) | 2.491 (2.306-3.578) | 10.931 (10.259-15.571) | 1.015 (0.953-1.414) | 0.551 (0.522-0.610) |
| 3000 | 0.426 (0.417-0.461) | 7.709 (7.459-7.883) | 30.856 (30.237-32.328) | 3.036 (2.969-3.128) | 1.744 (1.635-1.771) |
| 10000 | 1.420 (1.284-1.542) | 25.806 (25.463-26.354) | 100.679 (99.889-102.176) | 10.046 (9.825-10.952) | 6.130 (6.001-6.814) |
| 30000 | 5.023 (4.544-6.898) | 80.190 (77.064-83.175) | 326.088 (311.366-372.085) | 34.149 (30.338-34.587) | 24.783 (18.861-25.433) |

| rows | key, git's blob id | key, SHA-256 | key, length and time | key, a tree's listing |
|---|---|---|---|---|
| 100 | 0.043 (0.038-0.049) | 0.006 (0.006-0.006) | 0.003 (0.003-0.007) | 1.870 (1.711-1.871) |
| 1000 | 0.262 (0.248-0.268) | 0.069 (0.067-0.076) | 0.019 (0.018-0.027) | 1.868 (1.602-2.178) |
| 3000 | 0.771 (0.759-0.851) | 0.221 (0.208-0.228) | 0.044 (0.042-0.046) | 1.755 (1.540-1.991) |
| 10000 | 2.534 (2.517-2.589) | 0.882 (0.799-0.912) | 0.180 (0.161-0.251) | 2.168 (2.009-2.262) |
| 30000 | 8.271 (8.191-8.808) | 2.819 (2.720-2.865) | 0.641 (0.535-0.766) | 2.221 (1.998-2.709) |

## What it decides

- A record decoded through `toml_edit` costs 3.9 to 5.3 times the parse it stands in for, at every point and with intervals that do not meet the parse's. A kept form in that encoding loses at every point by its decode alone.
- JSON decodes in 0.35 to 0.43 of the parse, postcard in 0.21 to 0.31. Postcard is the lowest at every point; at 30000 rows the upper bound of postcard's interval (25.433) is below the lower bound of JSON's (30.338), and at 100 rows its median is 0.029 ms below JSON's.
- Git's blob id, computed in the process with SHA-1 and its collision detection, costs 0.10 to 0.21 of the parse; SHA-256 a third to a seventh of that. A length and a time asked of the filesystem cost about a twentieth of a read and a blob id. One listing of a tree costs about 2 ms at every point, the start of one process of git, and names every file's blob id without a read.
- Of the parse a directory's entry could spare, key and decode leave, by medians, with git's blob id and postcard: 0.121 ms at 100 rows, 1.68 at 1000, 5.19 at 3000, 17.14 at 10000 and 47.14 at 30000; with SHA-256 and postcard: 0.158, 1.871, 5.744, 18.794 and 52.588. Each is a difference of three arms' medians with no interval of its own; the arms' intervals bound the second set by 0.130 to 0.290, 1.620 to 2.989, 5.460 to 6.040, 17.737 to 19.554 and 48.766 to 61.594. At 100 rows the parse's own interval, 0.198 to 0.338, is nearly as wide as what is left, so that point is within the noise of the parse.

## What it does not decide

- Nothing here runs a load through an index: the open of a store holding the records, the replay and the clone of each record, the two digests of each record's key, the keep of a changed source, and the typing, close, view and check that run in every load are outside every arm. Whether a whole warm check is at or below the check from nothing is for a run of `registry-cold` on a built form.
- The world is a directory. No arm reads a source from a mounted ref, which takes one `ls-tree` and one `cat-file` for each file.
- The growth of a store's records under edits, and at the change of a generation, is not measured.
- A record held as bytes needs a store that takes bytes; the store of saved verdicts takes text, and its framing and open were not measured with bytes in it.
