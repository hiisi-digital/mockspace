# Source changelist: the limits of a key directory, held by tests

**Date:** 2026-12-06
**Doc changelist:** `202612060523-uuor_changelist.doc.lock.md`
**Source topics:** `202612060523-uuor_topic.what-a-key-directory-holds-and-what-it-does-not.md`
**Sketches:** `202612060408_a-locked-branch-pin-outlives-a-moved-rev` (outcome WORKS), whose `out/` gets the red run named below

No behaviour of the engine changes. The module documentation of `key_dir.rs` says what the guide now says; two tests hold the two limits of the key directory the guide names; the tests that ask `cargo metadata` give it a cargo home of their own.

All paths are under the repository root; none is under `mock/crates/`. No dependency is added, no version moves, and no public item of the engine's library changes: `resolved_source` is test-only and `pub(crate)`.

## CHANGE: `src/custom_lints/key_dir.rs`

The module documentation only. The paragraph saying every pin the manifest carries is in the key, and that a moved pin is resolved with no lock from before, is replaced by two:

- The key carries the engine's lint-rules dependency and each pack as cargo is handed it, a branch replaced by the rev of its tip (`store::revision`); a pack given by `path` is in it as that path and a tool crate is not in it, so nothing their own manifests pin is in any key; a moved revision is another directory.
- A new directory starts from the consumer's `Cargo.lock` where there is one (`seed::follow_consumer_lock`), and from no lock where there is none; a branch dependency stays where that lock put it, in the directory of a moved revision as in the first; that lock, or the tip where no lock holds the package yet, is all that decides the branch dependencies of a path pack, a tool, and the crates a pack takes on the engine's own repository, the `[patch]` holding only lint-rules at the engine's revision.

Verification: no sentence of the module says every pin is in the key or that a moved revision starts with no lock; `KeyDir::write` is unchanged.

## CHANGE: `src/custom_lints/store/support.rs`

`resolved_source` takes the calling test's temporary directory first and runs `cargo metadata` with `CARGO_HOME` set to `cargo-home` under it, so what cargo fetches from a local repository goes with the test's directory and never into the machine's cargo home. Its documentation says so.

Verification: the one `Command` in it sets `CARGO_HOME`; the count of entries under the machine's cargo git database is the same before and after a run of `key_dir_tests.rs` and `seed_tests.rs`.

## CHANGE: tests

- `src/custom_lints/key_dir_tests.rs`: the consumer repository and the local `dev` repository are made by two helpers, `consumer` and `dep_repo`, which both cases take. `a_moved_revision_builds_against_no_lock_from_the_revision_before` is the same case on them, and its documentation says the consumer has no lock. Added: `a_moved_revision_still_starts_from_the_branch_pin_of_the_consumers_lock`. The consumer's mock workspace takes the local repository's `dev` branch, and `cargo metadata` writes its lock pinning the first commit (the control). A key directory is written at one lint-rules and resolves at that pin; the branch gets a second commit the next lint-rules calls; the directory written at that revision is another directory (the control), and its resolution pins the consumer's first commit, not the tip. Red with the seeding taken out of `KeyDir::write`, where the new directory resolves at the tip.
- `src/custom_lints/store/key_tests.rs`: added `a_path_packs_own_manifest_is_not_in_the_key`. A pack given by `path` whose own manifest moves a branch dependency to a rev names the same key directory as before; a pack at another path names another one (the control).
- `src/custom_lints/seed_tests.rs`: `dep_source` hands its test's temporary directory to `resolved_source`.

No test reaches the network: every source is a local path or a `file://` repository, and each `cargo metadata` runs with a cargo home under its test's temporary directory. `a_path_packs_own_manifest_is_not_in_the_key` runs no cargo at all.

Verification: `cargo test --lib -- custom_lints` green.

## The sketch's red run

`mock/research/sketches/202612060408_a-locked-branch-pin-outlives-a-moved-rev/out/50_moved_revision_test_with_no_revision_in_the_key.out` added: the last lines of `a_moved_revision_builds_against_no_lock_from_the_revision_before` run against `lint_crate_key` hashing no revision, as before round `202612060407-k0sk`, made in a copy of the tree outside the worktree. It shows the run at the next revision resolving the branch at the commit the earlier revision's lock pinned, not at the tip, and the test failing on it; temporary paths are folded to `<tmp>`.

`out/51_consumers_lock_test_with_no_seeding.out` added: the last lines of the two cases of `key_dir_tests.rs` run with the call of `seed::follow_consumer_lock` taken out of `KeyDir::write`, in the same copy, with the backtrace left out and temporary paths folded to `<tmp>`. It shows `a_moved_revision_still_starts_from_the_branch_pin_of_the_consumers_lock` failing because the directory of the moved revision resolves the branch at the tip, so the case holds the seeding and not a resolution that happens to agree with it.

What the tests' cargo home changes was measured on the machine the round ran on: the count of entries under cargo's git database (`git/db` of the machine's cargo home) and of its checkouts was the same before and after a run of `key_dir_tests.rs` and `seed_tests.rs`, where the earlier `resolved_source`, inheriting the machine's cargo home, wrote a database and a checkout for each test repository it resolved.

## Not changed

- `src/custom_lints/patch.rs`: the `[patch]` holds `mockspace-lint-rules` alone. Which commit a pack builds the registry, manifest, refnames and store crates against is left open (see the topic).
- `src/custom_lints/seed.rs`, `src/custom_lints/store/key.rs`, `src/custom_lints/store/reap.rs`: what they do is what the guide now says.

## The flat topics this round inherits

None, as the doc changelist says.
