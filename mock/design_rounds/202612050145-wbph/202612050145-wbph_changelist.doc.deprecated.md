# Doc changelist: the row, the kind and the reader

**Date:** 2026-12-05
**Source topics:** `202612050145-wbph_topic.the-gates-and-what-the-round-inherits.md`, `202612050145-wbph_topic.a-row-and-its-typed-fields.md`, `202612050145-wbph_topic.a-kind-is-declared-by-a-schema-file.md`, `202612050145-wbph_topic.the-reader-every-carrier-implements.md`
**Sketch:** `202612050155_a-row-is-built-only-from-a-declared-kind` (outcome WORKS)

The registry's row gets typed fields and an identity that holds its kind through the kinds table; a kind is declared in a schema file found through the config's `include` array; the kinds table is derived from the declarations and a row of an undeclared kind fails by name; every carrier of rows implements one trait and is held by one contract suite. `mockspace-registry` gets its first design documents.

## CHANGE: `crates/mockspace-registry/DESIGN.md.tmpl` added

The crate's first design document, written from the four topics and from what of the crate stays. Sections:

- What the crate is for: the registry of one space, read from its sources by carriers, checked, resolved and written, standing without the engine (`202611111000_topic.the-registry-as-its-own-crate.md`, kept).
- A row: `Row<'k>`, built only by `Kinds::row`, its kind a borrow of the kinds table; `RowId`, its kind and its `RowKey`, compared by those alone; `RowKey`, a path of one or more names of the standard; `Place`, the carrier, the file and the span a row was read from, carried and never compared. The space is the registry's, not the row's.
- A field: `Value`, the fixed set of what a field holds (string, integer, boolean, date, time, datetime, span, a list of those, a citation or a link, one row or several of a named kind), held to the type its kind declares when the row is built; a value written as an expression inside `{{ }}` held unresolved by the reader and resolved by the one resolver to its declared type.
- A kind: `Kind` and `FieldDecl`, read from schema files; the keys a kind and a field take; a bound or a closed set as part of the type it constrains; the builtin `vocab` and `reference` as schema files the crate ships, layered below the project's.
- The kinds table: `Kinds`, every kind the schema files declare after layering, derived and never written; a row of an undeclared kind is the finding `undeclared-kind`, naming the kind, its place and the nearest declared kind.
- The reader: the trait `Carrier`, its associated `File`, what it is handed and what it gives back (`Read`: rows with places, refusals by name); the laws a carrier keeps; the registry gathering every carrier's rows and refusing a second row of one id across carriers and files.
- The contract suite: `CarrierFixture` and `contract::suite`, behind `test-support`, with its seven laws and the case each fails on.
- What the crate does not do: read bytes of any form itself (the carriers of later rounds, through `tomlfuse-parse`), say which files hold which kind (the places of `rw-01c`), resolve an expression (`rw-02a`), keep an index (`rw-03a`).

Verification: the file exists; `cargo mock` reports no `undocumented-type` for `mockspace-registry` once the source phase lands; every backticked type it names exists in source then (`design-doc-source-mismatch`).

## CHANGE: `crates/mockspace-registry/README.md.tmpl` added

Three to ten lines: what the crate is for, that it depends on `mockspace-store`, `mockspace-refnames`, `mockspace-verdicts` and `letkajenkka`, and that the engine and any tool keeping a registry depend on it.

Verification: the file exists and is within the line count the repository's readme rule gives.

## CHANGE: `crates/mockspace-registry/BACKLOG.md.tmpl` added

What this round leaves to others, names unbackticked: the predicates any, all and not in an expression; a second row of one id merged key by key rather than refused (waits on his word on two writers); folding named fields into a row's key (the `work/ids-lane` branch, for `rw-01b` or `rw-02a`); whether `include` names every overlay of the config.

Verification: the file exists; none of its items is described in `DESIGN.md.tmpl` as shipped.

## CHANGE: `crates/mockspace-config/DESIGN.md.tmpl`, the root of the schema gains `include`

The table of what the crate provides names `Config`'s `include`: an array of globs, relative to the mock directory, of the schema files the registry reads, defaulting to `["registry/*.schema.toml"]`. The paragraph on the strict root names it among the root's keys.

Verification: `include` appears in the table and in the paragraph on the root; no other section changes.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "Declaring a namespace" rewritten for schema files

The `[[registry.namespace]]` examples become a schema file with keyed tables, `[kind.<name>]` and `[kind.<name>.field.<field>]`; the section says where schema files are found (`include`, its default) and that two files layer one kind. "A field that holds rows" and "One field for a relation" keep their meaning with the new spelling of the declaration. The paragraph on the builtins says they are shipped schema files a project's declaration layers over.

Verification: no `[[registry.namespace]]` remains in the document except where the migration is named.

## CHANGE: `docs/REFERENCE-SYNTAX.md`, "Identity" and "What is checked"

"Identity" says a row's key is a path of one or more names, and that the same id read by two carriers is the same row, reported with every place. "What is checked" adds a row of an undeclared kind and a value not of its field's type, and says the generated JSON schema is what an editor reads and gates nothing; its last paragraph, which gave the schema as the one implementation of the contract, is rewritten to give the reader as that one.

Verification: the section lists `undeclared-kind`; the sentence "Everything a JSON Schema can express ... is checked by running the generated schema through a TOML validator instead" is gone.

## CHANGE: `docs/USAGE_GUIDE.md`, the migration of the old declaration

The command table gains `cargo mock migrate namespaces-to-schema-files [--dry-run]`, which writes the schema files from a config's `[[registry.namespace]]` tables and removes them from the config.

Verification: the command is in the table.

## The flat topics this round inherits

Every flat topic in `mock/design_rounds/` on `dev`, with what this round changes of it.

- `202611111000_topic.the-registry-as-its-own-crate.md`: kept. The crate, its line against the engine and its one trait for the project's facts stand; what a declaration is and where it lies changes (`[registry]`'s namespaces become schema files found through `include`), and the crate gets the design documents above.
- `202611110830_topic.files-of-a-shared-directory-on-a-ref.md`: nothing changes. It is about which files of a directory a ref holds; the carriers read a file's bytes whichever store holds them.
- `202608151338_topic.the-validation-that-does-not-validate.md`: nothing changes; it is the bench harness's validation.
- `202608151339_topic.where-the-bench-configuration-lives.md`: nothing changes; it is the bench configuration's.
- `202608151340_topic.one-record-and-every-writer-a-projection.md`: nothing changes; it is the bench record's.
- `202608151900_topic.what-the-framework-costs-the-person-using-it.md`: nothing changes; it is the bench framework's ergonomics.
- `202608241100_topic.a-round-cannot-carry-a-merge.md`: nothing changes here; it bears on landing this branch if `dev` moves under the round.

## What the source changelist will owe

Not part of this changelist, named so the lock knows what follows it: the tests of the four topics' "Tests this topic owes"; the deletion of `NAMESPACE_KEYS`, `FIELD_KEYS`, `UNREAD_NAMESPACE_KEYS` and the two tests of `validate_tests.rs` that hold them; `bounds.rs`'s checks moved into the reading of a declaration with its tests; `builtin_vocab` and `builtin_reference` replaced by shipped schema files; the skip of an undeclared namespace in `load.rs` replaced by the finding; no new dependency on `toml` or `toml_edit`, the schema files being read by the table carrier of `rw-01b`.

One order follows from that last line. A schema file on disk is read only once the table carrier exists, so the source of this round builds `Kinds` from declarations handed to it, and the shipped builtins and the `include` array are read when `rw-01b`'s carrier lands. The two rounds' sources land together, or this round's source waits for that carrier; neither writes a reader for the other.
