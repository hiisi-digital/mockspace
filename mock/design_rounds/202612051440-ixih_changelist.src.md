# Source changelist: one resolver of ids

**Date:** 2026-12-05
**Doc changelist:** `202612051440-ixih_changelist.doc.lock.md`

Each step is green before the next: the id and the spaces first, then the resolver and its misses, then the answers and the rows citing a row, then the suite with a planted resolver for each law, then the environment and the check, then the anchor.

## CHANGE: `crates/mockspace-registry/src/typed/typing.rs`

`is_key` reads a key through `mockspace_refnames::standard_names`, the standard's parse and the host's reading of a plain path, and no longer splits on `::`.

Verification: the registry's tests of keys stay green; a key the standard refuses is `malformed-key`.

## CHANGE: `crates/mockspace-registry/src/typed/row.rs`, `registry.rs`

`RowId::path` gives the row's id as an `IdPath` of its kind and key. `Registry<Closed>::origins` gives every origin a row or a withheld id was gathered under, once each, in order.

## CHANGE: `crates/mockspace-registry/src/typed/refusal.rs`, `refusal_text.rs`

Seven variants with their finding kinds and texts: `UnnamedSpace`, `SpaceNamedLikeAKind`, `SpaceNamedLikeARoot`, `SpaceNamedTwice`, `AnswerOfWrongType`, `UnresolvedExpression`, `ExpressionCycle`; the last three carry the row's place.

## ADD: `crates/mockspace-registry/src/resolver/`

- `mod.rs`: `Resolver`, `Target`, `Miss`, `Citing`, the trait `Resolve`, `Resolver::new`, `Resolver::for_env`, `resolve`, and the compile-fail tests in the module's text.
- `id.rs`: `IdPath`, made only by `IdPath::parse`.
- `space.rs`: `SpaceName`, `Spaces`, `Spaces::check`, `PlainIds`, `ResolveDecl`.
- `answer.rs`: `Resolver::answer`.
- `citing.rs`: the one walk of the edges, and `refsto`.
- `contract.rs`, behind `test-support`: `ResolverFixture`, `OneResolver`, the world, `laws`, `suite` and `Report`.
- `tests.rs`: the unit tests of the id, the spaces, the environment, the check and the visibility of the rows citing a row.

`crate::resolver` is a public module of the crate, re-exported by name and not by glob.

## CHANGE: `crates/mockspace-registry/src/env.rs`, `validate.rs`, `check.rs`

`RegistryDecl` gains `resolve: ResolveDecl`; `Declared` reads `project_name`; `Env` gains `space` and `resolve`, and `Env::from_parts` the space's name; `RegistryEnv` gains `space` and `plain_ids`. `REGISTRY_KEYS` takes `resolve`, and the keys of `[registry.resolve]` are checked against `ResolveDecl`'s. `FINDING_KINDS` lists the seven kinds. `check` makes the resolver for the environment and reports its refusals.

## CHANGE: `crates/mockspace-registry/src/refpath.rs`, ADD: `refpath_passage.rs`, `refpath_passage_tests.rs`

`Anchor::passage`, in a file of its own beside the citation reader, with tests: a heading's passage after lines are put above it, and a line's.

## ADD: `crates/mockspace-registry/tests/resolver_contract.rs`

The resolver keeps every law; each law refuses a planted resolver that is `Resolver` but for one change, the second row of one id among them. Run with `test-support`, as the carrier suite is.

## ADD: `crates/mockspace-registry/src/validate_fragile_tests.rs`

Beside the provenance check's tests: a line citation into a root not declared frozen is reported, and into a frozen root is not.

## CHANGE: the engine, `src/config.rs`, `src/registry/mod.rs`

`Env::from_parts` is handed `project_name`; `Config` keeps the space's name and the rule and gives them as `RegistryEnv::space` and `RegistryEnv::plain_ids`.

## Tests run before the source lock

`cargo test -p mockspace-registry --features test-support`, `cargo test -p mockspace-refnames`, the root's registry tests touched, `cargo mock --lint-only --commit`, `cargo mock`.
