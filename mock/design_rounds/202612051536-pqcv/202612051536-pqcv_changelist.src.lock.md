# Source changelist: one meaning of a plain id, and the resolver's edges

**Date:** 2026-12-05
**Doc changelist:** `202612051536-pqcv_changelist.doc.lock.md`

Each step is green before the next: the second reading out, then the check and its finding kinds, then the misses and the id, then the heading and the anchor, then the suite.

## CHANGE: `crates/mockspace-registry/src/resolver/`

- `space.rs`: `PlainIds` and `ResolveDecl` go.
- `mod.rs`: `Resolver::new` and `Resolver::for_env` take no rule; the space a plain id is read in is chosen in `plain_space` alone, the space it is written in; `Miss::NotARow` for `refsto` of an argument that answers a space or a field.
- `id.rs`: `IdPath::of_row` reads the kind and key through `IdPath::parse`.
- `contract.rs` splits into `contract/mod.rs` (the fixture, the suite, the report), `contract/world.rs` (the world and the helpers the laws read through), `contract/laws_ids.rs` (laws 1 to 8) and `contract/laws_answers.rs` (laws 9 and 10). `ResolverFixture::make` takes no rule. Law 2 reads the far side's copy by its prefix; law 3 says the one meaning; law 5 runs over generated texts; law 6 names the space of each refusal; law 10 answers into every scalar of `SCALARS` and holds bounds.
- `tests.rs`: the rows citing a row seen from a space read by another, in a world where the reading space cites the same row; `refsto` through each kind of edge alone; `refsto` of a space and of a field; `expression-cycle` naming its row and fields; the four space refusals through the check; the three answer kinds out of `FINDING_KINDS`; `[registry.resolve]` an unknown key; every row's path parsed back.

## CHANGE: `crates/mockspace-registry/src/env.rs`, `validate.rs`, `lib.rs`

`RegistryDecl` loses `resolve`, `Env` loses `resolve`, `RegistryEnv` loses `plain_ids`; `REGISTRY_KEYS` is `namespace` and `store` again and the check of `[registry.resolve]`'s keys goes; `FINDING_KINDS` loses the three answer kinds; `lib.rs` re-exports `Resolver` alone of the module.

## CHANGE: `crates/mockspace-registry/src/refpath.rs`, `refpath_passage.rs`, `refpath_passage_tests.rs`

`heading_line` in `refpath_passage.rs`, the one reader of an ATX heading line, used by `heading_in` and `Anchor::passage`; `Anchor::span` gives where a passage lies as byte offsets, and `Anchor::passage` reads its bytes through it; `resolve_anchor` reads the file once and gives the line its passage starts at. Tests for each heading case, each refused span, and an anchor's line before and after an edit above it.

## CHANGE: `crates/mockspace-registry/tests/resolver_contract.rs`

The planted resolvers take no rule; law 3's plant reads a plain id written in a space read by another in the space reading it, law 4's searches every space for a plain id written in the space the registry is of; every plant is run against every law and refused by exactly the laws its test names.

## CHANGE: the engine, `src/config.rs`, `src/registry/mod.rs`

`Config` loses `registry_resolve` and its `RegistryEnv` loses `plain_ids`.

## Tests run before the source lock

`cargo test -p mockspace-registry --features test-support`, `cargo test -p mockspace-refnames`, the engine's `--lib registry::`, the root's registry tests touched, `cargo mock --lint-only --commit`, `cargo mock`.
