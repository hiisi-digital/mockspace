# Src changelist: a tree the release gate passes

**Date:** 2026-12-22
**Doc changelist:** `202612221957-fnkl_changelist.doc.lock.md`
**Topics:** `202612221957-fnkl_topic.a-tree-the-release-gate-passes.md`

The test of each is the gate's own call: `cargo clippy --workspace --all-targets -- -D warnings` ends with no finding, and the suites of the crates touched are green before and after.

## CHANGE: `src/`, `lint-rules/src/`, `bench-harness/src/`, `bench-core/src/`, `bench-layout/src/`, `bench-macro/src/`, `tests/`

Each finding is fixed where it stands, with the same behaviour.

## CHANGE: `mock/crates/mockspace-registry/`, `mock/crates/mockspace-store/`, `mock/crates/mockspace-facts/`

The same, in the source and the tests of the three crates.

## CHANGE: `cargo-mock/Cargo.toml`, `mockspace-manifest/Cargo.toml`

The description is the tagline of the readme beside it.
