# Src changelist: a tree the release gate passes

**Date:** 2026-12-22
**Doc changelist:** `202612221957-fnkl_changelist.doc.lock.md`
**Topics:** `202612221957-fnkl_topic.a-tree-the-release-gate-passes.md`

The test of each is the gate's own call: `cargo clippy --workspace --all-targets -- -D warnings` ends with no finding, and the suites of the crates touched are green before and after.

## CHANGE: `src/`, `lint-rules/src/`, `bench-harness/src/`, `bench-core/src/`, `bench-layout/src/`, `bench-macro/src/`, `tests/`

Each finding is fixed where it stands, with the same behaviour. What a caller outside sees change:

- `Rng::next` of `mockspace-bench-core` is `Rng::next_u64`, since `next` is the name of the iterator's own method.
- `lint::run_lints` takes a `Linted` and a `Run`, and `lint::lint_edit` a `Linted` and an `Edit`, where each took a list of over ten values.
- `Config::crates_dir`, deprecated, is gone: `src_dirs` holds every source directory, the first one among them.
- `load_samples_csv` returns an error where a line cannot be read. It skipped the line, and a report was then written from the rest with nothing said. The manifest of the bench cache is read up to such a line, so an entry after it is measured again.

Two things in the tests change what runs. `a_macro_is_not_held_without_sources` had no `#[test]` and never ran, and now it does. The end-to-end support module loaded the environment scrub a second time in every test that has it already, and now loads none.

A label a test helper is handed and does not read, the name of a scratch directory, is written with an underscore as the other helpers have it.

## CHANGE: `mock/crates/mockspace-registry/`, `mock/crates/mockspace-store/`, `mock/crates/mockspace-facts/`

The same, in the source and the tests of the three crates. `merge/merge.rs` of the registry crate is `merge/rows.rs`.

## CHANGE: `cargo-mock/Cargo.toml`, `mockspace-manifest/Cargo.toml`

The description is the tagline of the readme beside it.
