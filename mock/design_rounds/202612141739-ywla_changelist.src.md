# Source changelist: the registry beside a newer candidate of the merge rule

**Date:** 2026-12-14
**Doc changelist:** `202612141739-ywla_changelist.doc.lock.md`

The test comes first and is seen failing on the requirement as it stands; then the requirement changes and the test passes.

## CHANGE: `mock/crates/mockspace-registry/tests/the_crate_builds_beside_the_newest_merge_rule_it_admits.rs`, new

One test, `the_crate_builds_in_a_workspace_that_requires_the_newest_candidate_it_admits`. It writes a workspace of its own in a scratch directory: one library that takes this crate by path and requires `renki-config =0.0.3-rc.2`. It runs `cargo check --offline` on that workspace with a target directory in the scratch directory, and asserts that the check succeeds and that the lock it writes holds `renki-config` at `0.0.3-rc.2` and at no other version. The check waits for its process, so nothing it starts outlives the test.

It fails on the exact requirement, where the resolver refuses the workspace with `failed to select a version for renki-config`. It needs the candidate in the local cache of the registry, as the other tests of the repository that run cargo offline need theirs.

## CHANGE: `mock/crates/mockspace-registry/Cargo.toml`, the requirement on `renki-config`

`renki-config = "=0.0.3-rc.1"` becomes `renki-config = ">=0.0.3-rc.1, <=0.0.3-rc.2"`, and the comment above it says that the range runs from the oldest candidate the crate has been built against to the newest, both included.

## The lock

`Cargo.lock` at the root is unchanged: `renki 0.0.5-rc.6` requires `renki-config =0.0.3-rc.1`, which the range admits, so the root workspace resolves to the same version.
