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
