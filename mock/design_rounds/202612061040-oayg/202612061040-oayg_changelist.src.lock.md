# Source changelist: the engine hands no keeper

**Date:** 2026-12-06
**Doc changelist:** `202612061040-oayg_changelist.doc.lock.md`

First what exists in the engine only to hand the registry index to a load is taken down, in a commit of its own that builds, before anything else is written. Then the header after a byte order mark, its test committed red before the fix; the count of a run's loads said only where timings are asked; the root tests; the rustdoc and the bench's words.

## Taken down

- `src/registry/mod.rs`: `keeper` and `load_for_run` removed.
- `src/entry/dispatch.rs`: the keeper handed to the query removed, and the run's one load through the index with the line `--- registry index: ... ---` it printed; the run's one load, before the lints, calls `registry::load_registry_for`, which the trunk's run already called, and the lints, the gate and the documents read it as before.
- `crates/mockspace-registry/src/lib.rs`, `cmd_query`, and `src/load.rs`, `load_registry_for_expr_from`: the keeper argument removed, both back to the trunk's signatures; the partial load opens its one pass with no keeper. Their callers in `src/writer_race_tests.rs`, `src/index/cases_tests.rs` and `tests/every_load_is_counted.rs` call them as on the trunk.
- `tests/the_registry_is_read_once_a_run.rs`: `a_second_run_over_an_unchanged_tree_reads_no_source_and_a_changed_file_is_read` and the helper reading the removed line, whose only subject was the engine's use of the index; the module doc says what the file now holds.

## CHANGE: `crates/mockspace-registry/src/index/cases_tests.rs`, `tests/the_index_rebuilds_equal.rs`

The spelling test gains a file whose first header follows a byte order mark; the law's generator writes the mark at the head of a quarter of its readable files, and its module doc says so. Committed before the fix, and run red there: the spelling test at `cases_tests.rs:410` lacks `k_zero::marked` through the index, and the law fails at seed 0, step 0, on a partial load through the kept index. `tests/the_index_rebuilds_equal.rs` then counts 426 lines by the `file-size` lint's rule, against its limit of 500, and stays one file.

## CHANGE: `crates/mockspace-registry/src/index/headers.rs`

`Headers::of` reads its text past one leading byte order mark, as the carrier's parser does.

## CHANGE: `src/registry/mod.rs`

`LoadsOfARun` says the count of the run's loads only where `MOCKSPACE_TIMINGS` asks for timings (`mockspace_lint_rules::timing::enabled`).

## CHANGE: `tests/the_registry_is_read_once_a_run.rs`

Every run it makes asks for timings, so the count is said, but one. Added: `a_commit_gate_run_loads_the_registry_once`, the gate's load count the removed test held; `a_run_says_its_loads_only_when_timings_are_asked`, a run not asking says no count and one asking says one load; `a_run_that_only_generates_opens_no_verdict_store`, by the store's directory left unmade, with a run of the lints making it as its control.

## CHANGE: `src/lint/verdicts.rs`

The rustdoc of `DiskVerdicts::for_run` names the verdicts its steps keep, and no entry of the registry index.

## CHANGE: `mock/benches/registry-cold/support/registry-cold-world/src/lib.rs`

The comment on the `#[path]` attribute says that a change to the engine's store does not rerun the bench tree, and that `--benches` asks for it.

## UNCHANGED

`load_registry_kept`, `Reads`, `loads`, the index's module, `RegistrySource`, `RegistryStores::sources`, `Reader::vouched`, `Reader::confirm`, the serde of the raw form, `Registry::gather_carried`, `DiskVerdicts::for_run` and its use by the lints and the lint of one edit, and the bench's arms. `load_registry_for`, `load_registry_from` and `RegistryStores::files` read what they read on the trunk, a file opening with a byte order mark included.

Verification: `cargo test -p mockspace-registry -p mockspace-store --features test-support --no-fail-fast`; the engine's `--lib -- registry:: lint::verdicts`; every root test target that reads the registry; `cargo mock --lint-only --commit`, `--strict`, `cargo mock`.
