# Table files of any number merging into rows: what the trunk holds at `639368c`

Written before the round that builds what is missing. Each line of what the work builds, and of what shows it finished, is read against the source of `origin/dev` at `639368c`, with the file and line it rests on and the test that goes red if it stops holding, or what is missing. Round `202612050145-wbph` took part of this work (its topic `the-cut-after-two-reviews`, section "What it does to the jobs that build on it", line 27): the reader of table files and the bench moved into it. What stayed: the merge of rows across files, the law over every partition of rows into files, and the merge driver of `src/merge/` moved onto `tomlfuse-parse`.

## Builds

### Entries of table files, any number of files, merged on resolution into rows

Held. `load.rs:43-70` (`gathered`) hands every file of the stores to `Registry::gather` through the carrier `Table`, and `close` (`typed/registry.rs:81-130`) runs the rules over the whole set. A row's identity is its origin, kind and key (`RowId`), never its file. Tests: `typed/registry_tests.rs:62` `one_id_read_twice_is_refused_naming_every_place_across_files_and_gives_no_row`; the contract suite's law 2, `contract.rs:257` `file_is_no_part`, with its planted carrier at `tests/table_carrier_contract.rs:73`.

"Merged on resolution" in the sense of one row assembled from parts written in several files is not built, and the locked design says so: `DESIGN.md.tmpl:127`, "What the crate does not do: Merge two rows of one id", and `typed/registry.rs:84-89`, a second copy of one id is `duplicate-id`. That is the open call below, not a gap of this round.

### Read through `tomlfuse-parse` and nothing else

Held for rows. `typed/raw.rs:79-93` (`with_toml`) is the one TOML read of a row, and `Table` (`typed/table.rs:27-55`) reads through it. Tests: `typed/table_tests.rs:14` and the whole contract suite.

Not held, by reader:

- `merge/scan.rs:28` and `:166-168`: the merge driver cuts a registry file into blocks through `toml_edit::ImDocument` and its spans. This is the reading the cut left here. Missing.
- `typed/decl.rs:201` and `:270`, `env.rs:278`, `validate.rs:131`: the declaration layers and the config, read by `toml_edit` and its serde. Named as the interim in the carrier topic of round `wbph` (section "The trait", last paragraph): a schema file is config, not a row, and the config's layered reader is the work on the places of each kind. Not this round's.
- `append/edit.rs:12`: the edit of one row into a file keeps the file as written through `toml_edit::DocumentMut`. Writing, not reading (the carrier topic, section "The writer"); it reads back through the carrier before it commits. Stays.
- `typed/raw.rs:120`, `typed/value.rs:326`: `toml_edit::Value` spells a string as TOML. Spelling, not reading. Stays.
- In the engine: `src/migrate_refs.rs:21` reads every registry file through `toml_edit::ImDocument` to find where a reference stands and rewrite it in place; `src/registry/config_keys.rs:92`, `src/custom_lints/registry.rs:53`, `src/data_refs/landing.rs:118` read the config or a lock file, not rows. The first is a reader of row text that the census of readers is to move; the rest are config.

### A file that fails to parse fails the run by name

Held in the crate, not shown at the command. The carrier refuses a file it cannot read as one `Refusal::Unreadable` with its place (`typed/table.rs:45-53`), which reports as the finding `unreadable-source` gating every run (`check.rs:84-91`, `GateScope::Always`). Tests: `typed/table_tests.rs:97` and contract law 5 (`contract.rs:367`, planted at `tests/table_carrier_contract.rs:123`). Missing: a test that `cargo mock` over a registry holding a file that does not parse exits non-zero and names the file; `tests/registry_findings_gate.rs` has the duplicate (`:108`) and the dangling reference (`:257`), and no unreadable file.

### Every finding carries file and line

Not held. `RegistryFinding` (`validate.rs:14-24`) has `source: Option<PathBuf>` and no line. A refusal's place has both (`typed/carrier.rs:39-43`, `file:line`), and its message carries them, but the finding does not: `check.rs:88` keeps the file and drops the line. A finding about a row made from its text (`validate_provenance.rs:57-171`, `rowref/mod.rs:99-132`, `resolve.rs:861`) can carry only the file, since `TextRow` (`typed/text.rs:18-24`) keeps the file and not the line. The engine prints kind and message only (`src/entry/registry_scope.rs:146`, `:150`), never where. Missing: the line on the finding, the line on the text row, and the place in what is printed. The findings of the config's unknown keys (`validate.rs:140-202`, `src/registry/config_keys.rs:92-130`) name no file because the config text is read without its path, by `toml_edit`; they stay with the config's reader.

### Two undeclared files that write one identity are detected and reported through one place

Held. `close` is the one place (`typed/registry.rs:83-90`): every copy of an id keeps its place, and a second copy is one `duplicate-id` naming every place, across files and carriers. Tests: `typed/registry_tests.rs:62`, contract laws 2 and 3, and at the command `tests/registry_findings_gate.rs:108`.

## Shown finished by

### The resolved registry is independent of how rows are split into files, as a property over every partition, red on a planted fault

Missing. Contract law 6 (`contract.rs:383-430`) reads three rows of one kind in one file forwards and backwards, or one file a row; no test splits one set of rows into files in more than one way. Missing: a law over every partition of a set of rows of several kinds into files, each in more than one order of files, with a carrier planted to break it that every other law passes.

### One row, one source stays green

Held and green at `639368c`: `typed/registry_tests.rs:62`, contract law 2.

### A bench with two arms: today's merge and this one, over the real sources

Held by the recorded run, as far as it can be. The bench `registry-load` with arms `today_all`, `today_one`, `table_all` and `table_one` ran before the old loader was deleted (`mock/research/202612050440_registry-load-today-against-the-gather.md`, run `20261205T042808Z-de3c32a-dirty`), and the switch left `table_all` and `table_one` (`mock/benches/registry-load/bench.toml`). The old loader cannot be built from the trunk, so its arms are compared through that committed run. Its points are generated registries of the shape of the largest consumer's; the run over the consumers' own registries is `mock/research/202612050625_registry-gather-over-the-consumers.md`, which compares row counts and findings, not time. Nothing this round builds changes the load path, so no new run is owed for it. The merge driver's move off `toml_edit` changes the driver's cut, which runs on a conflicted file at a merge and is not on the load path.

## The open call

What two files that write one identity are, outside a declared overlay: a finding, as the locked design and the trunk have it (`duplicate-id`), or one row merged from both in the default order of overlays. This round builds nothing on either answer and keeps the trunk's.

## Also taken in

The text view files a row under its kind as handed and looks it up folded (`typed/text.rs:89-95`, `:162-164`, `:167-171`): a row inserted under a hyphenated kind is stored where no lookup reaches it. No caller does that today. Missing: the fold in `insert`, `lend_row` and `set_fields`, with a test.
