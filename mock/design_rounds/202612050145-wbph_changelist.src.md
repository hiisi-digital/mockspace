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

## CHANGE: step 8, the two checks decided in the source phase: `crates/mockspace-registry/src/typed/decl.rs`, `kinds.rs`, `refusal.rs`, `refusal_text.rs`, `validate.rs`

Written after the source of steps 1 to 7, when the doc changelist was unlocked and locked again with the details the round decided on 5 December. A `value_field` or a `group_by` naming no field of its kind is refused as `unfit-named-field`, naming the kind, the key and the field. A kind's key is folded by `mockspace-refnames`' fold of a name, replacing the fold of the hyphen alone, and every lookup of a kind folds through the same function; a key that fold makes no name of is refused as `malformed-namespace-key`. Both kinds join `FINDING_KINDS`. A kind a check refuses stays out of the table whole, and `RowRef::kind` stays an `Option`, as the source already does.

Verification: `cargo test -p mockspace-registry --features test-support typed::kinds` and `typed::decl`: a `value_field` and a `group_by` naming no field each refused as `unfit-named-field`, with the control of each naming a field that is there; a key with a capital and a hyphen folded to its name and its rows read under it; an empty key, a key opening on an underscore and a key holding a dot each refused as `malformed-namespace-key`; each test shown failing first. The tests of the crate green.

## Running note: where the source stands

Steps 1 to 7 are committed as the deprecated changelist records them; the run of step 7 is `mock/research/202612050625_registry-gather-over-the-consumers.md`, kaski unread. Left: step 8, then the source lock and the close.

## Comparison to deprecated changelist

The deprecated changelist, `202612050145-wbph_changelist.src.deprecated.md`, was deprecated by `cargo mock unlock` so the doc changelist could take four details the source met; nothing of what it describes was taken down, and every step of it stands as written here.

### change: step 1, values: `crates/mockspace-registry/src/typed/value.rs`, `raw.rs`, `typing.rs`

Kept unchanged: `Scalar`, `SCALARS`, `Type`, `Type::parse`, `Type::typed`, `Date`, `Time`, `Datetime`, `Span`, `Expr`, `Unresolved`, `Resolved`, `Spell`, `Value::text`, `Value::toml`, `Raw`, `Moment`, `Misfit`, and the `Display` of `Type`.

### change: step 2, declarations: `crates/mockspace-registry/src/typed/decl.rs`, `kinds.rs`, `refusal.rs`, `shipped.toml`

Kept unchanged: `KindDecl`, `FieldDecl`, `Layer`, `Kinds`, `Kind`, `Field`, `Refusal`. The two checks and the fold of a kind's key it did not have are step 8.

### change: step 3, the raw form and the carrier: `crates/mockspace-registry/src/typed/carrier.rs`, `table.rs`

Kept unchanged: `RawRow`, `Place`, `Carried`, `Capacity`, `Carrier`, `Table`.

### change: step 4, the registry: `crates/mockspace-registry/src/typed/registry.rs`, `refusal.rs`, `row.rs`, `text.rs`, `contract.rs`

Kept unchanged: `Origin`, `RowId`, `Registry`, `Gathering`, `Closed`, `RowRef`, `TextView`, `CarrierFixture`, `Spec`, `Report`.

### change: step 5, the bench `registry-load`: `mock/benches/registry-load/`

Kept unchanged.

### change: step 6, the switch, in the crate and the engine

Kept unchanged, as built: `RegistryRow`, `RegistryNamespace`, `RegistryField`, `UnquotedTime`, `BUILTIN_NAMESPACES`, `NAMESPACE_KEYS`, `FIELD_KEYS`, `UNREAD_NAMESPACE_KEYS`, `Shape` and `VerdictCache` deleted; `RegistryEnv::namespaces` to `RegistryEnv::declarations`, with `Env`, `RegistryDecl` and `Env::from_parts`; `Found` and `NotAReference`; `FINDING_KINDS` changed, and changed again by step 8.

### change: step 7, the run over every consumer's registry: `mock/research/<stamp>_registry-gather-over-the-consumers.md`

Kept unchanged, run with `MOCKSPACE_FOREIGN_REGISTRY` and committed.

### running note: where the source stands

Rewritten for step 8.
