# The registry index: what the trunk holds, before the round

Read on 6 December 2026 at `dev` `5176d50` of this repository. Written before the round that makes the registry index derived, rebuilt equal and read again only where its sources changed. Words used as the registry's own design uses them: the registry is the rows in whatever form they are held; its sources are the files that carry them; the registry index is what is derived from the sources and what a tool reads.

## What the work asks, one clause at a time

### The index is derived from the sources

Holds, and only in memory. Nothing of the registry is kept between runs. Every run builds it from the files: `load_registry_from` (`mock/crates/mockspace-registry/src/load.rs:25`) lists every file of the stores (`RegistryStores::files`, `src/stores.rs:195`), reads each (`RegistryStores::read`, `src/stores.rs:222`, line 32 of the loader) and gathers it through the table carrier into a `Registry<Closed>` (`gathered`, `src/load.rs:43`). What a tool reads of it is that closed registry, the `TextView` over it with its index of kinds (`src/typed/text.rs:72`), and the `Resolver` over it with its rows citing a row, found by one walk when the resolver is made (`src/resolver/mod.rs:127`, `citing::edges`). The locked design says so in as many words: "What the crate does not do: ... Keep an index." (`DESIGN.md.tmpl` of the registry, the last line, from round `202612050145-wbph`, `202612050145-wbph_changelist.doc.lock.md:34`, whose deprecated first changelist, line 20, leaves the index to a later round). So the index is derived by construction, because there is nothing else; the test that would fail if a run read a row from anywhere but its sources does not exist, since nothing could.

### Anything stored that could differ from what the sources give

One thing is written from the registry into the tree each run: the JSON Schema of every kind and the `.taplo.toml` beside it (`generate_schemas`, `src/render.rs:22`). It is for an editor and gates nothing (`DESIGN.md.tmpl`, "The schema an editor reads"). It is written fresh each run, so it differs from the kinds only between a change of the config and the next run, and nothing reads it back. No row, edge or verdict of the registry is stored.

The schema check that once read every `*.toml` under the root through taplo, walking copies parked under the git directory and a research sketch's own `taplo.toml`, printing taplo's whole file list on an error and replaying from a key over the text of each path, is gone: `5a78176` (refactor: gather registry rows through the table carrier) deleted `src/validate_schemas.rs` and `src/schema_replay.rs`. What a fault about taplo walking `.git`, about its file list, about a lossy path key or about a sketch's config describes, the trunk no longer does. `Registry::select`, a `row_deps` per placeholder and a key list of the engine's root keys in the registry crate are not on the trunk either (`git grep` at `5176d50` finds none of the three in `mock/crates/mockspace-registry` or `src/`).

### Deleted and rebuilt it is equal

Holds trivially, since nothing is kept: every run is a rebuild. Two laws stand near it. Law 7 of the carrier suite, the same bytes give the same rows, places included (`src/typed/contract.rs`, run by `tests/table_carrier_contract.rs`); law 8, the rows do not depend on how they are split into files, over every split of five rows (`contract::suite`). Both are about one read. Nothing compares a registry built from kept parts with one built from nothing, because nothing is kept.

### A check rereads only the sources changed since its last verdict

Missing. Every load reads every listed file, once each (`src/load.rs:31` to `:33`). Counted by the code's own construction, for a registry of S files:

- `cargo mock --lint-only` (the commit and push gates): one load, `src/entry/dispatch.rs:1245`, S files read.
- `cargo mock` (a full run): two loads, `dispatch.rs:1245` for the lints and `dispatch.rs:1606` for the documents, 2S files read. The two are the same call over the same config, and nothing between them writes a registry file.
- the rows gate (`src/entry/rows_gate.rs:146`): one load, S files.
- `cargo mock query <expr>`: one load per round of the fixed point of `load_registry_for_expr_from` (`src/load.rs:90`), each reading all S files before passing over those whose text names no wanted kind.

A second run on an unchanged tree reads the same S (or 2S) files again. There is no counter of files read in the code; the count above is by construction, each loader call reading each listed path once through `RegistryStores::read`. The lints have a verdict store keyed by what they read (`verdicts/src/lib.rs`, the engine's `DiskVerdicts` in `src/lint/verdicts.rs`, research `202610300900_incremental-checks`), and its research says the registry gate was left outside it ("no registry-only fast path", README "What was left out"), at 1.1 s of a warm run on a small repository.

### A check reads only tracked sources

Missing. `DirStore::list` walks the directory (`mock/crates/mockspace-store/src/dir.rs`, `walk`) and lists every file, tracked or not, skipping only its own temporary files; the registry keeps the `*.toml` not under a directory whose name begins with a dot (`is_registry_file`, `src/stores.rs:276`). An untracked row file under `mock/registry/` is read and checked. No test asserts either way.

### The id index is built once a run

Partly. One run builds one `Resolver` per check (`registry::check`, `src/check.rs:70`), and a full run checks once (`dispatch.rs:1664`; the lint path checks only on `--lint-only`, `dispatch.rs:1298`). But the registry the ids index is loaded twice in a full run (above), and the lint-only path makes two `TextView`s of one registry (`dispatch.rs:1253` and `:1303`). Nothing counts any of it.

### A query naming one namespace opens no other

Missing. The partial load passes over a file by its text only after reading it: every file of the registry is opened for every query, and again for each round of the fixed point. On a registry holding one very large namespace, a query about another still reads that namespace's files.

### A clone that does not hold a source on disk

A tracked file left off the disk (skip-worktree, a sparse or blob-limited clone) is listed by nothing today: the walk does not meet it, so its rows are not loaded and a citation of one fails. An index whose entries are keyed by a source's blob id holds that source's rows wherever the index was built while the file was present; giving a host the rows of a file it never held is later work, on top of this index.

## The rules of the locked design this work meets

- "Keep an index", under what the crate does not do: the work adds an index, so this sentence goes. No code stands under a sentence that says what is not done, so nothing is taken down for it.
- "Say which files hold which kind", under the same: it stands. An index entry records which kinds a source was read to hold; it does not say which files should hold a kind, which is the config's.
- "Reading part of a registry": a file whose text names no wanted kind is passed over before the carrier. It stands for a source the index does not hold, and is added to for one it does.
- The carrier is handed a path and bytes and nothing else, and spells a row's kind and key by its form's structure, never by a field a kind may declare (`DESIGN.md.tmpl`, "The raw form and the carrier"). What a carrier hands back is therefore a function of the bytes, the path and the carrier's own code. A change of a kind's schema cannot change it, and needs no source read again; it changes what the rows type to, and the typing runs over the kept rows.

## What exists to be used and not written again

- The seam of saved verdicts, `mockspace-verdicts` (`verdicts/src/lib.rs`): `VerdictCache` with `digest`, `replay`, `remember` and `tally`. Its manifest says it is meant for this: "a tool that keeps a registry links it through the registry" (`verdicts/Cargo.toml`). It has no dependency. The engine's implementation, `DiskVerdicts` (`src/lint/verdicts.rs:120`), keeps entries per repository in the user's cache, never committed, salted with the engine binary by its bytes, so a rebuilt engine finds nothing kept by the one before. That salt is the engine's revision, already. One mechanism for "what changed since the last verdict" exists and is owned there; the registry index is kept through it and needs no store of its own.
- The store crate, `mockspace-store`: a `Store` is a directory or a git ref, read through `Reader` (`read`, `list`, `snapshot`). It runs git (`Git`, `src/git.rs`) and holds a blob or commit id as `Oid` (`src/ids.rs`). It does not say what version of a file it holds without reading it. Git does: for a directory in a work tree, the index gives every tracked path with its blob id (`git ls-files -s`), and the modified ones (`git ls-files -m`) are the only ones whose id needs their bytes hashed, which git does (`git hash-object`); for a ref, `git ls-tree -r` of the fetched tip gives every path with its blob id, where `RefStore` today runs one `ls-tree` and one `cat-file` for each file it reads (`src/commit_reader.rs:33` and `:46`). The tracked set and the id of each source are the store's to answer, alongside `list`.
- The registry's one reader: `Registry::gather` (`src/typed/registry.rs:60`) is one carrier read followed by the typing of each raw row. The index keeps the first half per source and replays it into the second.
- muisti's index, which the bench takes as its second arm (the crate `muisti`, its `mock/crates/muisti` at `origin/dev` `7a1b1cc`): one SQLite file per corpus holding sources, chunks with their provenance and vectors and a full-text index, upserted per source and skipped when the store already holds the source's content hash (`src/store/mod.rs:205` to `:209`); the walk honours `.gitignore` and so reads untracked files that are not ignored (`src/walk.rs`, the module comment). Its key is the same shape the work needs, a content hash per source, but it reads every file to hash it, so a second run reads every source again; it indexes chunks of text for retrieval and holds no rows, kinds or edges; and every store write embeds through a caller's embedder. As a dependency of the registry crate it would bring a bundled SQLite built from C and the embedders' runtimes into a crate that stands without the engine and that a lint pack links. The repository's rules let a git dependency from its host in (`deny.toml`, `[sources.allow-org]`); the registry crate does not publish, so `tests/a_publishing_crate_has_no_git_dependency.rs` does not bear. Its shape is taken, through the seam above; the crate is not. Its repository index (`src/repo/listed.rs`, `RepoIndex` in `src/repo/index.rs`) has a second mode that does meet the clause: a root listed by its caller, each file with a token that "changes whenever the file's content does", kept per path, so a refresh reads only the files whose token moved; with no token known, each file is read and its content hash decides (`src/repo/defined.rs:216`). The token is the caller's to produce. Git's blob id is such a token, and the store that lists a tracked file is the one place that can give it without reading the file: the registry index and any listed root then take it from the same answer. That repository index, opened with its word-only ranking (`Words`, no model), is what the bench's second arm builds.
- Change detection in the engine: the lint runs key by the content digest of what each lint reads (`lint-rules/src/reading/store.rs`), and the suite runner fingerprints its inputs (`src/suite/fingerprint.rs`). Both read the bytes to digest them. Git's index is the one place that knows a file's id without this process reading it.

## What the round builds, so the gap closes

- The store says, for each file it holds and only for tracked files, the id of its content, without reading it: a directory in a git work tree from git's index, a ref from its tip's tree, a directory in no repository not at all.
- The registry index: per source, what its carrier read, kept through the verdict seam under the source's path, its content id and the carrier's form, and the registry closed from those entries. A source whose entry is kept is not read; one whose id moved, or that has no id, is read and its entry kept.
- The loads of one engine run share one registry and one index.
- The laws as tests, counted: rebuilt from nothing the index is equal to the one kept, over generated source sets and edits, with a planted fault red; a second run reads no source; each thing that invalidates is changed and seen.
- The bench of a cold build, with the two arms the work names.

## What the bench measured

The bench's first run, `20261206T075414Z-3313406-dirty`, was one run made from source not yet committed, of a second arm since withdrawn that built muisti's repository index cold over the same row files; it took 3 to 14 times the registry check's time, stays where the harness wrote it under `mock/benches/results/registry-cold/`, and decides nothing.

`mock/benches/registry-cold/` now checks one generated registry from nothing, `registry_check`, and through the registry index the engine's verdict store keeps, `registry_index_warm`, the store opened inside the timed run and the index warmed by one load in the untimed setup. The row files are staged in a work tree, so git's index vouches for every one and the warm arm reads none. Run `20261206T093205Z-a13030d` under `results/registry-cold/registry-cold_n<point>/linux-x86_64-c4-container-intel/`, made from a clone of the committed tree, profile `opt-level=3, lto="fat", codegen-units=1`, three passes of five runs a point, medians:

| rows | files | `registry_check` | `registry_index_warm` | difference |
|---|---|---|---|---|
| 100 | 3 | 1.41 ms | 15.71 ms | 14.3 ms |
| 1000 | 21 | 10.24 ms | 37.88 ms | 27.6 ms |
| 3000 | 60 | 45.40 ms | 78.33 ms | 32.9 ms |
| 10000 | 201 | 124.80 ms | 279.24 ms | 154.4 ms |

The check through the warm index costs more than the check from nothing at every point: 1.7 to 11 times. What it adds is the open of the store, which reads every kept record of the repository whole, three `git ls-files` processes for the ids, and an entry decoded from the TOML it is kept as for every source, which costs more than the carrier's read of the source it stands for. The difference falls as a share as the registry grows, and the run says nothing of a registry larger than 10000 rows. A run made just before it, `20261206T091638Z-a13030d-dirty`, is dirty because files the formatter of the commit gate rewrote, in crates the arms build, stood unstaged in the work tree; it stays beside it and shows the same order, 1.5 ms against 10.8 ms at 100 rows and 121.5 ms against 250.4 ms at 10000.

What the bench decided for this work: of the clause "a check rereads only the sources changed since its last verdict", the index meets it and does not pay for it, so the engine does not take it. A check through the warm index costs more than the check from nothing at every size the run measured, and no run of the engine hands the index a keeper: a run loads its registry from nothing, once, where the trunk loads it twice in a full run, and a query reads each file at most once, where the trunk reads every file again for each round of its fixed point. The index stays in the registry crate, derived, held equal to a rebuild by its law and kept by content, for a caller with a keeper of its own. Before a run of the engine takes it, a bench has to show the warm check at or below the check from nothing at every point, with the costs this note only explains measured by arms of their own: the open of the store already made, a cold load through the index with its confirmation, and the lints' own open with the index's entries in the store.

## The measurement of the parts

This section reports what `mock/benches/registry-cold/` measured of the parts, and chooses nothing. It is one run of the bench, `20261209T003825Z-bcdb739`, under `mock/benches/results/registry-cold/registry-cold_n<point>/linux-x86_64-c4-container-intel/`, made from a clean tree, profile `opt-level=3, lto="fat", codegen-units=1`, three passes of five runs a point, fourteen arms in one run so every arm of a point shares its moment. A figure is the median of the function under test, with its 95% bootstrap interval, in milliseconds. The machine was shared with other work: the one minute load average the harness recorded was 3.48 at 100 rows, 2.73 at 1000, 15.16 at 3000, 8.52 at 10000 and 9.66 at 30000, on 4 cpus. The spreads below are the intervals, and an arm the harness did not flag had a coefficient of variation under 20%.

### What each arm times

The harness calls an arm once a sample and runs its setup untimed every call, so an arm makes the inputs of its part in the setup and times the part alone.

- `registry_check`, unchanged: the config read, the registry loaded from nothing, its view and the check, with no index.
- `cold_part_config`: the config read, its declarations folded into kinds, and the stores of the registry made.
- `cold_part_read`: every file listed and read.
- `cold_part_parse`: the text of every file carried into raw rows, under the place the loader gives it.
- `cold_part_gather`: each carried read cloned as the loader hands it over, typed against the kinds and gathered.
- `cold_part_close`: the rules over the whole set.
- `cold_part_view`: the text of every row.
- `cold_part_check`: the check over the closed registry and its view.
- `index_part_sources`: the files listed and the id git's index vouches for each asked, as a load through the index begins.
- `registry_index_warm`, unchanged: the store opened inside the timed run, the load through the warmed index, the view and the check.
- `index_warm_open`: the same load, view and check over a store opened and warmed in the setup, as a run of the lints has it.
- `index_cold`: the store emptied in the setup; the timed run opens it, lists the sources with their ids, reads every one, carries and gathers them, has git confirm the bytes, keeps the entries, then closes and checks.
- `lint_open_index`: the open of the store alone, with the registry's index in it.
- `lint_open_bare`: the same open over a store with nothing in it.

Each arm gives 1 where its part gave what it should: the rows of the world and no refusal, the files and bytes of the world, the ids of every file. The arms that run the check also give 1 only where the check finds a planted fault in a registry of their own, so a check that finds nothing fails them. `registry_check` and `registry_index_warm` were left as written and have no such control: a check that found nothing would pass them, since the generated world holds no fault. The arms that read from the index give 1 only where the load read no source; `index_cold` also gives 1 only where its first load read every source and a load after it read none, and `lint_open_bare` only where a load through the store read every source. `cold_part_*` arms drop what their part gave after the timed part, and the whole check drops it inside, so the parts do not hold the drops.

### The cold check in parts

The share is the part's median over `registry_check`'s median at the same point.

| rows | whole | config | read | parse | gather | close | view | check | sum of parts |
|---|---|---|---|---|---|---|---|---|---|
| 100 | 1.68 [1.43, 1.83] | 0.33 (19.8%) | 0.05 (3.2%) | 0.24 (14.2%) | 0.28 (16.8%) | 0.02 (1.1%) | 0.09 (5.5%) | 0.53 (31.7%) | 1.55 (92%) |
| 1000 | 11.67 [11.42, 12.06] | 0.29 (2.5%) | 0.13 (1.1%) | 2.69 (23.1%) | 3.21 (27.5%) | 0.30 (2.6%) | 0.72 (6.2%) | 3.35 (28.7%) | 10.69 (92%) |
| 3000 | 34.91 [29.11, 38.38] | 0.81 (2.3%) | 0.45 (1.3%) | 8.64 (24.7%) | 9.39 (26.9%) | 1.22 (3.5%) | 2.93 (8.4%) | 10.06 (28.8%) | 33.49 (96%) |
| 10000 | 130.31 [109.51, 142.41] | 0.31 (0.2%) | 1.03 (0.8%) | 28.73 (22.0%) | 37.93 (29.1%) | 5.36 (4.1%) | 11.41 (8.8%) | 43.51 (33.4%) | 128.28 (98%) |
| 30000 | 501.72 [462.44, 521.84] | 0.38 (0.1%) | 4.07 (0.8%) | 99.09 (19.7%) | 128.81 (25.7%) | 15.21 (3.0%) | 58.75 (11.7%) | 154.27 (30.7%) | 460.57 (92%) |

The parts sum to 92% to 98% of the whole. What is in the whole and in none of the parts: the scan of each file's headers the loader makes, the map of the bytes it keeps, and the drops. The intervals of the parts are in the run directories' reports; the wide ones are `cold_part_gather` at 100 rows (cv 276%), `cold_part_parse` at 30000 (cv 91%) and `cold_part_view` at 30000 (cv 95%, interval 41.7 to 145.0).

### The warm loads against the cold check

Medians in milliseconds, with the 95% interval, and the ratio to `registry_check`. Every warm arm is above the cold one at every point, and no interval of a warm arm reaches the cold arm's.

| rows | `registry_check` | `registry_index_warm` | `index_warm_open` | `index_cold` |
|---|---|---|---|---|
| 100 | 1.68 | 10.01 [9.75, 11.96], 5.95x | 9.98 [9.62, 10.80], 5.93x | 14.10 [13.18, 14.65], 8.39x |
| 1000 | 11.67 | 33.85 [30.92, 36.64], 2.90x | 31.12 [30.27, 33.10], 2.67x | 36.82 [35.87, 39.42], 3.16x |
| 3000 | 34.91 | 82.93 [75.19, 88.73], 2.38x | 83.91 [80.75, 88.31], 2.40x | 92.30 [89.42, 96.86], 2.64x |
| 10000 | 130.31 | 296.55 [281.05, 303.11], 2.28x | 284.14 [282.06, 297.56], 2.18x | 323.33 [311.46, 329.09], 2.48x |
| 30000 | 501.72 | 1290.07 [997.70, 1812.97], 2.57x | 983.38 [866.61, 1054.08], 1.96x | 1197.11 [956.17, 1315.71], 2.39x |

The ratio falls from 5.9 at 100 rows to 2.0 at 30000 for the warm load over an open store, and the run says nothing of a registry larger than 30000 rows. At 30000 rows the interval of `registry_index_warm` is wide and overlaps that of `index_warm_open`, so the two do not separate there.

### The listing and the open of the store

| rows | `index_part_sources` | `lint_open_index` | `lint_open_bare` | largest pack kept, bytes |
|---|---|---|---|---|
| 100 | 7.77 [6.87, 8.35] | 0.167 [0.163, 0.208] | 0.070 [0.061, 0.078] | 43278 |
| 1000 | 7.30 [6.41, 7.61] | 1.03 [0.87, 1.07] | 0.076 [0.061, 0.102] | 435886 |
| 3000 | 8.73 [8.53, 9.33] | 3.80 [1.72, 4.01] | 0.078 [0.070, 0.107] | 1317940 |
| 10000 | 13.73 [11.75, 37.97] | 5.27 [5.06, 5.50] | 0.084 [0.071, 0.107] | 4415466 |
| 30000 | 41.54 [33.86, 63.24] | 17.95 [17.66, 19.78] | 0.130 [0.118, 0.136] | 13352660 |

At 100 rows the listing is 7.8 of the 10.0 ms of the warm load over an open store. The open of the store with the registry's index in it grows from 0.17 ms at 100 rows to 18 ms at 30000, about 1.4 ms per 1000 rows at the top; the same open over an empty store costs 0.07 to 0.13 ms at every point. The store in this bench holds only the registry's entries, so the open of a store that also holds the saved verdicts of the lints is not measured, nor how big such a store is.

### What is derived and not measured

Taking `index_part_sources` and the config, close, view and check parts out of `index_warm_open` leaves what the load does with the kept entries (replay, decode of their text, the clone into the gather): 1.2 ms at 100 rows, 19.2 at 1000, 60.2 at 3000, 209.8 at 10000 and 713.2 at 30000. Against the read, parse and gather parts of the cold check at the same points (0.57, 6.03, 18.48, 67.68, 231.97) that is 2.1, 3.2, 3.3, 3.1 and 3.1 times. This is a subtraction of medians of separate arms, made in separate processes, not a part of its own.

`index_cold` less `registry_check` is what a first run through the index adds: 12.4, 25.2, 57.4, 193.0 and 695.4 ms at the five points. Of it the listing is 7.8, 7.3, 8.7, 13.7 and 41.5 ms; the rest is the confirmation by git and the writing of the entries, which no arm times apart.

Not measured, and what it would need:

- The confirmation by git alone, the replay and decode of entries alone, and the scan of headers: each is a private function of the registry crate, so an arm needs it made public or a timing seam in the load.
- An index that is stale, with some of the sources changed since it was written, so a load reads some and takes the rest from the index: the arm needs a world that edits a chosen share of its files and restages them in the setup.
- The open of a store that also holds the saved verdicts of the lints, at the size a lint run keeps: the arm needs that store's size at a real repository.
- A run of the engine, since no run of the engine hands the index a keeper: the arms drive the registry crate's load and check, and the store's source compiled into the world, as the bench did before.
- A registry above 30000 rows. The largest point was decided by the run's length (one run of the five points took 2196 s on the shared machine) and by what the load of the machine allowed; the disk carried it, the worlds of one run taking about 2 GB of scratch space.
