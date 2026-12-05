# Src changelist: the row, the kind, the registry that owns them, and the reader of table files

**Date:** 2026-12-05
**Doc changelist:** `202612050145-wbph_changelist.doc.lock.md`

Built in the order of the cut topic's appended sections, each step green before the next. Until step 6 every new type lives in `crates/mockspace-registry/src/typed/`, the module `typed`, which `lib.rs` declares `pub` and does not glob re-export.

## CHANGE: step 1, values: `crates/mockspace-registry/src/typed/value.rs`, `raw.rs`, `typing.rs`

`Scalar`, `SCALARS`, `Type` with `Type::parse` and its `Display`; `Date`, `Time`, `Datetime`, `Span`, each built only when valid; `Expr`, built only when its inside parses as a letkajenkka query; `Unresolved`, `Resolved` an empty enum, `Spell`; `Value<X>` with `Value::text`, `Value::toml` and the typed reads. `Raw` and `Moment`, the raw form. `Type::typed`, the typing of one raw value against a type, the form and the calendar only, answering a `Misfit`; a moment written as text is read through `tomlfuse-parse`. `Cargo.toml` gains `tomlfuse-parse =0.0.1-rc.1`.

Verification: `cargo test -p mockspace-registry typed::value` and `typed::typing`: every type of `SCALARS` and a declared kind typed from its raw value and its misfit refused, scalar and list; `2026-02-31` refused; a whole value in braces an expression in every field, braces among text in a `string` field text; the projection of every variant; `Value::toml` read back by the table reader; each test shown failing first.

## CHANGE: step 2, declarations: `crates/mockspace-registry/src/typed/decl.rs`, `kinds.rs`, `refusal.rs`, `shipped.toml`

`KindDecl`, `FieldDecl`, `fields_of`, `Layer`; the fold over layers through `renki_config::meet`, entries of one `key` and fields of one `name` one entry; `Kinds`, made only from layers, with `Kind` and `Field`; every check of a declaration once on the folded kinds, each refusal of its finding kind; `Refusal` begun with the refusals of a declaration, each step after adding its own; the shipped `vocab` and `reference` as a layer of text, the text of today's `builtin_vocab` and `builtin_reference`; bounds and closed sets added to the typing of one value, against a `Field`. `Cargo.toml` gains `renki-config =0.0.3-rc.1` and `notko =0.0.1`.

Verification: `cargo test -p mockspace-registry typed::decl` and `typed::kinds`: every key of `fields_of` read and folded; an unknown key reported and passed over; every unfit declaration refused over every type of `SCALARS`; field order; the shipped layer folded under a project's `vocab`. `bounds.rs` and its tests stay until step 6, since the old path reads them until the switch.

## CHANGE: step 3, the raw form and the carrier: `crates/mockspace-registry/src/typed/carrier.rs`, `table.rs`

`RawRow`, `Place`, `Carried`, `Capacity`, the trait `Carrier`, and `Table`, the carrier of table files through `tomlfuse-parse`.

Verification: `cargo test -p mockspace-registry typed::table`: rows with their places, `not-rows` by name, an unreadable file one refusal and no row.

## CHANGE: step 4, the registry: `crates/mockspace-registry/src/typed/registry.rs`, `refusal.rs`, `row.rs`, `text.rs`, `contract.rs`

`Refusal`, the one vocabulary; `Origin`, `RowId`, `Registry<S>` with `Gathering` and `Closed`, `gather` and `close`; `RowRef`; `TextView`; behind `test-support`, `contract::suite`, `CarrierFixture`, `Spec` and `Report`, with the fixture of `Table`.

Verification: `cargo test -p mockspace-registry --features test-support typed` and the test binary `tests/table_carrier_contract.rs`: all seven laws over `Table`, each law also run against a planted carrier that breaks it and refused for what it names; the four compile-fail doc tests pinned to E0451, E0599, E0599 and E0308, each beside a control that builds; duplicates, branches past a key that sorts between, the fold, a refused row's id counted and a withheld id giving no row.

## CHANGE: step 5, the bench `registry-load`: `mock/benches/registry-load/`

Arms: today's loader, and the table carrier with the gather and `close`, each also for the partial load of one kind, over generated registries of 100, 1000 and 10000 rows of three kinds and one of fifteen kinds over 3000 rows, made by the support crate `registry-load-world` in the untimed setup. The harness reads `<mock>/benches/` only, so the bench tree is `mock/benches/`, made by `cargo mock bench init`, and not the older `benches/` the doc changelist names. Run with `cargo mock bench run registry-load`, results committed with a findings note in `mock/research/`.

Verification: the run directory exists under `mock/benches/results/registry-load/` and is committed before step 6.

## CHANGE: step 6, the switch, in the crate and the engine

In `mockspace-registry`: `typed` glob re-exported at the root; `model.rs`'s `RegistryRow`, `RegistryNamespace`, `RegistryField`, `Registry`, `UnquotedTime`, `builtin_vocab`, `builtin_reference`, `with_builtins` and `BUILTIN_NAMESPACES` deleted; `load.rs` onto the gather with the partial load kept; `resolve_data` taking `&Registry<Closed>` and returning a `TextView`; `render.rs`, `rowref/`, `refs.rs`, `validate_provenance.rs`, `legacy_refs.rs` reading the `TextView`; `resolved.rs`'s `Resolved` renamed `Found`; `refpath.rs`'s `Refusal` renamed `NotAReference`; `bounds.rs`'s checks gone into the kinds, its tests with them; `validate.rs`'s `NAMESPACE_KEYS`, `FIELD_KEYS`, `UNREAD_NAMESPACE_KEYS`, the namespace part of `config_unknown_keys` and three tests deleted; `validate_schemas.rs`, `schema_replay.rs`, `Shape` of `check.rs`, the `VerdictCache` re-export and the dependency on `mockspace-verdicts` deleted; `FINDING_KINDS` changed; `RegistryEnv::namespaces` to `RegistryEnv::declarations`, with `Env`, `RegistryDecl` and `Env::from_parts`; `generate_schemas` taking `&Kinds`; the writer reading back through the carrier; `registry-append` taking a path key and writing through `Value::toml`.

In the engine: `src/entry/rows_gate.rs`, `src/registry/mod.rs`, `src/registry/engine_world.rs`, `src/config.rs`, `src/entry/dispatch.rs`, `src/lint/verdicts.rs`, `src/migrate.rs` on the new types; `src/registry/schema_replay_tests.rs` deleted; `src/entry/registry_scope.rs` on `NotAReference`.

Verification: a fixture registry renders equal before and after; `tests/registry_identity_is_the_key_path.rs` green and unchanged in meaning; the root's tests of closed sets, moments and ranges asserting the reader's findings; `cargo mock` green.

## CHANGE: step 7, the run over every consumer's registry: `mock/research/<stamp>_registry-gather-over-the-consumers.md`

`tests/foreign_registry_loads.rs` with `MOCKSPACE_FOREIGN_REGISTRY` naming each consumer's tree at a named commit; the findings of each, and each consumer that could not be read, listed.

Verification: the file is committed and names every consumer of the day topic, read or unread.

## Running note: where the source stands

Step 6 is taken as two commits, each building with its tests green, since the declarations and the rows meet only at the loader's signature:

- 6a, the declarations: `RegistryEnv::declarations`, `Env` holding the config as its layer, `RegistryDecl` with the stores only, `Env::from_parts` taking the config; every reader of `RegistryNamespace` on `Kinds` and `Kind`; `RegistryNamespace`, `RegistryField`, `builtin_vocab`, `builtin_reference`, `with_builtins`, `BUILTIN_NAMESPACES`, `bounds.rs`, the key lists, the namespace part of `config_unknown_keys`, `namespace_root_collisions` and the declaration checks of `rowref` deleted, their refusals reported from the kinds by `check`; `generate_schemas` on `&Kinds`; a kind's name folded at every lookup, as the kinds table folds it; the engine's config holding its layer and its kinds.
- 6b, the rows: the loaders onto the gather with the partial load kept, `resolve_data` returning a `TextView` and every reader on it, `Registry` of `model.rs`, `RegistryRow` and `UnquotedTime` deleted, the schema check, its replay, `Shape`, `VerdictCache` and the dependency on `mockspace-verdicts` deleted, the writer reading back through the carrier, `registry-append` on path keys, `rows-gate`, the engine's views, and the bench's arms of today's loader deleted with their results kept.

Done: steps 1 to 7, the run of step 7 in `mock/research/202612050625_registry-gather-over-the-consumers.md`, kaski unread. Left: the source lock and the close.
