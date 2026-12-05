# Doc changelist: the row, the kind, the registry that owns them, and the reader of table files

**Date:** 2026-12-05
**Source topics:** `202612050145-wbph_topic.the-gates-and-what-the-round-inherits.md`, `202612050145-wbph_topic.a-row-and-its-typed-fields.md`, `202612050145-wbph_topic.a-kind-is-declared-by-a-schema-file.md`, `202612050145-wbph_topic.the-reader-every-carrier-implements.md`, `202612050145-wbph_topic.the-cut-after-two-reviews.md`, `202612050145-wbph_topic.a-row-as-the-registry-holds-it.md`, `202612050145-wbph_topic.the-declaration-its-layers-and-its-fold.md`, `202612050145-wbph_topic.the-carrier-the-gather-and-the-suite.md`, `202612050145-wbph_topic.what-the-generated-schema-checked.md`, `202612050145-wbph_topic.the-day-it-lands.md`
**Sketches:** `202612050245_one-registry-owns-its-kinds-and-its-rows` (outcome WORKS, extended after the rechecks), which this changelist rests on; `202612050155_a-row-is-built-only-from-a-declared-kind` (outcome WORKS), superseded by it on who owns a row
**Research:** `mock/research/202612050145-wbph_answers-to-the-reviews.md`

This text replaces in place the changelist written after the first reviews, which was never locked: a second `cargo mock deprecate` in one round writes over the first deprecated changelist, which the `changelist-immutability` lint refuses (the cut topic, appended after the rechecks).

Amended in the source phase, by `cargo mock unlock` and a lock again, with four details the source met and the design left open, decided by the round on 5 December and recorded in the answers file: the finding kind of `value_field` or `group_by` naming no field, what a kind's key is and its finding kind, a kind refused by a check of its declaration, and what `RowRef::kind` gives. Each is in the design document's change below.

A kind is declared in the config's own `[[registry.namespace]]` form. The kinds the crate ships are a layer of the same text below the config, and the declarations of every layer the environment hands over fold into a kinds table: each key by the merge rule of `renki-config` for its shape, and entries of one name as one entry by this crate's rule. A registry owns its kinds table and every row. Every value is typed in one place against its kind, from the raw form every carrier hands back. Every carrier implements one trait and is held by one contract suite, and the carrier of table files reads through `tomlfuse-parse`. A key is a path of names, may fold into fields, and may not be a proper prefix of another. A whole value in braces is an expression in every field. The reader is the one check of a row; the generated schema is for an editor and gates nothing. No schema file is read as a layer in this round. `mockspace-registry` gets its first design documents.

No template names a design round, a job of a plan, a branch, a person, workspace jargon, or how a decision was made; each says what the crate does now and what it does not do.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl` added

The crate's first design document. Sections:

- What the crate is for: the registry of one space, read from its sources by carriers, typed against the kinds its declarations give, checked, resolved to text and written, with no engine.
- The declarations: `KindDecl` and `FieldDecl`, read by serde. They are the one list of the keys a kind and a field take (`key`, `title`, `description`, `value_field`, `group_by`, `console_direct`, `path`, `field`; `name`, `type`, `required`, `description`, `visibility`, `values`, `min`, `max`), read by `fields_of` from what serde's derive lists. A key neither takes is the finding `unknown-config-key`, naming its layer, kind, field and key, and is passed over. A `Layer` is a label and its text. The layers are the shipped kinds and those `RegistryEnv::declarations` hands over; `Env` hands over the config, which `Env::from_dir` reads.
- The fold: two declarations of one key in one layer are refused. Across layers, each key is answered by `renki_config::meet` for the shape the declaration types give it: one value, the higher's; `values`, the higher's items after the lower's; `field`, appended. Entries of one `key`, and fields of one `name`, are one entry, meeting key by key: a rule of this crate. Field order is the order of first appearance. A layer adds and replaces; it does not take out or narrow.
- The kinds table: `Kinds`, made only from layers, and `Kind`; every check of a declaration run once on the folded kinds: bounds on integers and their lists only, `min` not above `max`, listed values held by their type, a type for every field, known types, `value_field`, `group_by` and `path` naming fields that fit, `id` reserved, the reserved roots and their collisions. The roots addressed bare are the kinds of the shipped layer. A kind's key is folded by `mockspace-refnames`' fold of a name, and every lookup of a kind folds the same way; a key that fold makes no name of is refused as `malformed-namespace-key`. `value_field` or `group_by` naming no field is refused as `unfit-named-field`. A kind a check refuses is out of the table whole, and its rows are refused as `undeclared-kind`.
- Values: `Type` over the fixed set `string`, `integer`, `boolean`, `date`, `time`, `datetime`, `span`, `ref` and a declared kind, each with `[]`; `Value<X>`, whose `X` is `Unresolved` for a row as read and `Resolved`, an empty type, for a resolved value; `Date`, `Time`, `Datetime`, `Span`, held only when valid; `Expr`, a whole value in one `{{ }}` in a field of any type, held when it parses as a letkajenkka query; a list's members may each be one. `Value::text`, the one text projection, which gives what rendered documents show today; `Value::toml`, the one spelling a value is written in; the typed reads `as_integer`, `as_bool`, `as_str`, `as_list`, `as_expr`.
- The raw form and the carrier: `Raw`, `RawRow`, `Place`, `Carried`, `Capacity`; the trait `Carrier`, handed a path and bytes and nothing else; what a carrier keeps: kind and key by structure, every row and field handed back, a form error refusing the file, a row's misfit the registry's; `Table`, the carrier of table files, through `tomlfuse-parse`.
- The registry: `Registry<S>` with its states `Gathering` and `Closed`; `gather` with an `Origin` per source, keeping every copy of an id and the id of a row refused for a field; `close`, which refuses a second copy of one id naming every place, a key that is a proper prefix of another of its kind (one pass over keys ordered name by name), and a key with no single fold into its kind's `path` fields within its origin; a closed registry gives only rows that passed every rule, and names the rest as withheld. `RowRef`, the only way to a row, and `RowId`, its origin, kind and key. What can be observed of each, and so what each guarantee holds over. `RowRef::kind` gives the row's kind as an `Option`.
- Reading part of a registry: the kinds an expression names and those they reach, and a file passed over when its text names no wanted kind's header.
- The registry as text: `TextView`, every row's fields through `Value::text`; what resolving references gives, `Found`, and what every renderer reads.
- Keys: a path of names joined `::`; the fold of the leading names into a kind's `path` fields; the prefix rule; a selector's one reading; `NotAReference`, why a text is no reference at all, which is asked before any registry is read.
- Refusals: `Refusal`, one vocabulary of what the declarations and the registry refuse, each with the finding kind it reports as and everything it names. Among those of a declaration, `unfit-named-field` and `malformed-namespace-key`.
- The contract suite: `CarrierFixture`, `Spec`, `contract::suite` and its `Report`, behind `test-support`; the seven laws and the case each fails on; capacity.
- The writer: writes text keeping the file as written, and reads it back through the carrier before it is committed.
- The schema an editor reads: generated from `Kinds`, gating nothing.
- What the crate does not do: find a config's layers beyond the config (`Env::from_dir` reads that one with `toml_edit`), say which files hold which kind, merge two rows of one id, give a span per field, resolve an expression to a typed value, keep an index.

Verification: the file exists; every backticked type it names exists in source at the source lock (`design-doc-source-mismatch`); `Resolved` there is the empty type of a resolved value and `Refusal` the one vocabulary, and no other type of either name is in the crate; `cargo mock` reports no `undocumented-type` for `mockspace-registry` then; the leakage greps of the documentation skill find no round, job, branch, person or workspace term in it.

## CHANGE: `crates/mockspace-registry/README.md.tmpl` added

Three to ten lines of prose: the registry of a space, read from its files through one trait, typed against kinds declared as data, standing without the engine, and that any tool keeping a registry depends on it.

Verification: the file exists, within the readme rule's line count, with no list and no table.

## CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl` added

What the crate leaves for later, names unbackticked: schema files under the registry directory read as layers of the config, found by its include list; entries of an array of tables merged by a named key at renki-config, so the crate's fold of entries by name goes; two rows of one id merged key by key across files and layers rather than refused; a layer taking a field out or narrowing a closed set; a span per field; the carrier of a document's header and the row file beside a file that carries none; the resolved registry of typed values; the predicates any, all and not inside an expression; a spelling of a field expression apart from templating; a key folding across repositories; the declaration layers read through the stack's layered serde reader, renki-manifest-serde, once entries of an array of tables merge by a named key at renki-config, so toml_edit reads no declaration.

Verification: the file exists; none of its items is described in `DESIGN.md.tmpl` as shipped.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "Declaring a namespace"

Says a namespace is declared as `[[registry.namespace]]` in the config; that the two shipped namespaces are a layer of the same text below it, which a project's declaration adds to rather than replaces; how layers fold, key by key, for the layers a tool hands over; lists every key of a kind and of a field, `console_direct` and `path` among them, and that any other key is reported and passed over; gives the field types once, `string` among them, each with `[]`, with `min` and `max` holding each member of an `integer[]`; and says `id` is no field name. "A field that holds rows" and "One field for a relation" keep their meaning. It says nothing of schema files.

Verification: the section names `console_direct`, `path` and the fold; no sentence says a project's declaration replaces a builtin whole, and none says a schema file is read.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "Identity"

Says a row's key is a path of one or more names, written whole in `id`; that each source is gathered under an origin its caller names, and the same key under two origins is two rows; that a key may not be a proper prefix of another of its kind, and why that gives a selector one reading; that a kind's `path` folds a key's leading names into fields that are never written; and that one id read twice, by one carrier or two, is refused as `duplicate-id` naming every place.

Verification: the section names `id-is-a-branch`, `unfoldable-id`, `folded-field-written` and `duplicate-id`, and the word workspace is not in it.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "What is checked"

Says every check of a row is the reader's, typed in one place, and lists its findings; says the generated schema is what an editor reads and gates nothing; removes the paragraph that gave the schema as the one implementation of the contract, and the sentence "Everything a JSON Schema can express ... is checked by running the generated schema through a TOML validator instead".

Verification: the section lists `undeclared-kind`, `wrong-type` and `unreadable-source`; the sentence is gone.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, a field's value written as an expression

A new paragraph beside the field types: a whole value in one `{{ }}`, in a field of any type, is an expression, refused when it does not parse, held unresolved and resolved later to the field's type; in a `string` field, braces among other text are templating, as today; a list takes an array whose members may each be an expression, or one expression for the whole list.

Verification: the paragraph exists, names `malformed-expression`, and excludes no type.

## CHANGE: `docs/USAGE_GUIDE.md`, the replay of the registry's schema check

The sentence on replaying the registry's schema check (`taplo check`) under `registry-schema-check` goes, with the check.

Verification: neither `registry-schema-check` nor `taplo check` remains in the guide.

## The flat topics this round inherits

Every flat topic in `mock/design_rounds/` on `dev`, with what this round changes of it.

- `202611111000_topic.the-registry-as-its-own-crate.md`: kept. The crate and its line against the engine stand. Its one trait for the project's facts changes one method: the namespaces become the declaration layers. The declaration is still derived in one place.
- `202611110830_topic.files-of-a-shared-directory-on-a-ref.md`: nothing changes; carriers read a file's bytes whichever store holds them.
- `202608151338_topic.the-validation-that-does-not-validate.md`: nothing changes; it is the bench harness's.
- `202608151339_topic.where-the-bench-configuration-lives.md`: nothing changes; it is the bench configuration's.
- `202608151340_topic.one-record-and-every-writer-a-projection.md`: nothing changes; it is the bench record's.
- `202608151900_topic.what-the-framework-costs-the-person-using-it.md`: nothing changes; it is the bench framework's.
- `202608241100_topic.a-round-cannot-carry-a-merge.md`: nothing changes here; it bears on landing this branch if `dev` moves under the round.

## What the source changelist will owe

Named so the lock knows what follows it; each is a claim the source meets at its own lock. The source phase builds in the order of the cut topic's appended sections, each step green before the next, as amended after the last read: step 1 adds `Raw` and the typing of one raw value against a `Type`, the form and the calendar only; step 2 adds bounds and closed sets to that typing with `FieldDecl`; step 3 adds `RawRow`, `Place`, `Carried`, `Capacity`, `Carrier` and `Table`. Until step 6 the new types live in a module of their own, `typed`, which the crate root does not glob re-export, so they stand beside the old `Registry`, `Resolved` and `Refusal` without a clash; step 6 re-exports it at the root as it deletes the old.

Renamed in `mockspace-registry` at step 6: the enum `Resolved` of `resolved.rs`, what a reference found (a table, a row, a field, a count), becomes `Found`, since `Resolved` names the state of a resolved value and `TextView` does not replace what a reference finds; the enum `Refusal` of `refpath.rs`, why a text is no reference, becomes `NotAReference` and stays apart from the one vocabulary, since it is asked before any registry is read, by the engine's reference scope among others; their uses in the crate and the engine follow.

New in `mockspace-registry`: every type the design document names, with the dependencies `tomlfuse-parse =0.0.1-rc.1`, `renki-config =0.0.3-rc.1` for `meet`, and `notko =0.0.1` for the `Outcome` it answers in; the shipped kinds as a layer of text.

A bench `registry-load` in `benches/`, run and committed before anything is deleted: today's loader against the table carrier with the gather and `close`, each also for the partial load of one kind, over generated registries of 100, 1000 and 10000 rows and a generated registry shaped like the largest consumer, fifteen kinds over 3000 rows, so the bench runs in one command.

Replaced or deleted in `mockspace-registry`: `RegistryRow`, `RegistryNamespace`, `RegistryField` and `Registry` by the new types; `rows_of_texts` and `value_to_string` by the gather, and `load_registry_in_dir`, `load_registry_from`, `load_registry_for_expr_from` and `load_registry_for` onto it, the partial load kept; `resolve_data` taking `&Registry<Closed>` and returning a `TextView`, and every renderer and citation reading a `TextView`; `UnquotedTime` and `Registry.unquoted_times`; `NAMESPACE_KEYS`, `FIELD_KEYS`, `UNREAD_NAMESPACE_KEYS` and the tests `namespace_keys_match_the_struct`, `field_keys_match_the_struct` and `the_key_reader_takes_a_rename_and_a_raw_identifier`; the namespace part of `config_unknown_keys`, now reported by the declaration's read; `builtin_vocab`, `builtin_reference`, `with_builtins` and `BUILTIN_NAMESPACES`; `misplaced_bounds` and `unfit_values` moved into the checks of a declaration, their tests over every type of the fixed list; `validate_schemas.rs`, `schema_replay.rs`, the `VerdictCache` re-export, the dependency on `mockspace-verdicts`, and `Shape` in `check.rs`; `schema`, `schema-unavailable` and `unquoted-time` out of `FINDING_KINDS` and the new kinds in; `RegistryEnv::namespaces` to `RegistryEnv::declarations`, with `Env`, `RegistryDecl` and `Env::from_parts`; `generate_schemas` taking `&Kinds`, its patterns a path of names, each listed value written once, its generated text naming the declared kinds; the writer reading back through the carrier, its taplo check gone; `registry-append` taking a path key and writing through `Value::toml`.

In the engine: `src/entry/rows_gate.rs` reading `console_direct` from the kinds and staged files through the table carrier; `src/registry/mod.rs`, `src/registry/engine_world.rs`, `src/config.rs`, `src/entry/dispatch.rs`, `src/lint/verdicts.rs` and `src/migrate.rs` on the new types and on `TextView`, the replay tally gone; `src/registry/schema_replay_tests.rs` deleted; the root's registry tests moved, `tests/registry_identity_is_the_key_path.rs` green and unchanged in meaning, and the three tests of closed sets, moments and ranges asserting the reader's findings.

Tests owed, each with its failing case: the four compile-fail tests of the sketch, pinned to their codes; the contract suite instantiated by the table carrier, each law with a planted carrier that breaks it; every key of a kind and of a field read and folded, the list taken from `fields_of`; an unknown key reported and passed over; every unfit declaration refused, over every type of the fixed list; an expression in a field of every type and braces among text in a `string` field; a refused row's id counted by the rules over the whole set, and a withheld id giving no row; the prefix rule past a key that sorts between; a fixture registry rendering equal before and after; the identity law of the root.

Before the source lock: the gather run over the registry of each repository that declares kinds on its trunk, kaski's among them, by the existing opt-in test `tests/foreign_registry_loads.rs` with `MOCKSPACE_FOREIGN_REGISTRY` naming each consumer's tree at a named commit; its findings for each are committed under `mock/research/`, and a consumer whose tree cannot be read is named there as unread, never dropped.

Nothing of the config's layers beyond the config itself is read in this round's source.

## Comparison to deprecated changelist

The deprecated changelist, `202612050145-wbph_changelist.doc.deprecated.md`, was written before the first two reviews; every finding of those reviews and of their two rechecks, with its answer, is in the research file named above.

### CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl` added

Kept as a change and rewritten. A row no longer holds its kind as a borrow: `Row<'k>`, `Kinds::row` as the one way a row is built, and `RowKey` as a type of its own go; a row is reached as `RowRef` of the registry that owns its `Kinds`, and `RowId` gains the origin. `Kind` and `FieldDecl` stay, `FieldDecl` now beside `KindDecl` as the declaration types. `Value` gains the state parameter. `Place` stays, without the carrier in it. The trait `Carrier` is handed bytes, so its associated `File` and its `Read` result go, replaced by `Raw`, `RawRow` and `Carried`. `CarrierFixture` gains a second method. Job ids and a topic file name are kept out of it.

### CHANGE: `crates/mockspace-registry/README.md.tmpl` added

Kept; it no longer lists dependencies.

### CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl` added

Kept and rewritten: the branch and the person it named are gone, folding fields into a key is in the design now, and schema files as layers are deferred.

### CHANGE: `crates/mockspace-config/DESIGN.md.tmpl`, the root of the schema gains `include`

Withdrawn. The v2 `Config` gains no `include`: the config's layers are named by an existing key of `renki-config`, in a later round.

### CHANGE: `docs/REFERENCE-SYNTAX.md`, "Declaring a namespace" rewritten for schema files

Kept and changed: the declaration keeps its `[[registry.namespace]]` form, rather than becoming keyed tables, and the section says nothing of schema files, which this round does not read.

### CHANGE: `docs/REFERENCE-SYNTAX.md`, "Identity" and "What is checked"

Split into two changes, each wider: identity gains the origin, the prefix rule and the fold; what is checked lists every finding of the reader.

### CHANGE: `docs/USAGE_GUIDE.md`, the migration of the old declaration

Withdrawn: nothing is migrated, since the config keeps its declarations. The guide's change is now the replay line of the schema check.

### The flat topics this round inherits

Unchanged but for the 11 November topic's trait, whose namespaces become declaration layers.

### What the source changelist will owe

Widened. `NAMESPACE_KEYS`, `FIELD_KEYS` and `UNREAD_NAMESPACE_KEYS` go with three tests rather than two, and an unknown key stays a finding. Neither a `Config` of `mockspace-config` nor the claim of no new reading is owed; the table carrier through `tomlfuse-parse` is, so the source does not wait on another round. Owed now as well: the bench before any deletion, the partial load kept, `TextView`, the whole schema check and its replay, `rows-gate`, `registry-append`, the writer, the engine's files and the root's tests, and the run over every consumer's registry.
