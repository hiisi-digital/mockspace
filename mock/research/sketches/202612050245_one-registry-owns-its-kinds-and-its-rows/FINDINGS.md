# Sketch findings: one registry owns its kinds and its rows, every value is typed in one place, and one suite holds every carrier

**Date:** 2026-12-05
**Outcome:** WORKS
**Unblocks:** the revised doc changelist of round `202612050145-wbph` can name a registry that owns its kinds table and its rows in one value with no lifetime, a carrier trait that is handed bytes and hands back a raw form, a table carrier reading through `tomlfuse-parse`, the fold of declarations across layers by `renki_config::meet`, path keys with the proper-prefix refusal and the fold of a key into fields, a value type whose resolved state cannot hold an expression, and a contract suite of seven laws each shown refusing a carrier that breaks it.

It supersedes one conclusion of `202612050155_a-row-is-built-only-from-a-declared-kind`: that sketch held a row's kind as a borrow of the kinds table (`Row<'k>`) and left open a registry that owns both. This one builds that registry and does not use the borrow. What the earlier sketch showed of private fields and one constructor still holds; its carriers read pre-typed stand-ins, which this one replaces with bytes.

## Hypothesis

Each with the case that must fail.

1. A registry can own its kinds table and every row in one value, `Registry<S>`, with no lifetime: a row is reached only as `RowRef<'r>`, a borrow of the registry that holds it, so a row cannot be put in another registry (E0451 on a struct update naming another registry), a closed registry takes no row (E0599), and a registry still gathering gives none (E0599).
2. A resolved value cannot hold an expression: `Value<X>` holds `Expr(X)`, and `Resolved` is an empty enum (E0308 where an `Expr` is put in a `Value<Resolved>`).
3. A carrier handed only a path and bytes can hand back a raw form tagged by its own types, and one function of the registry types every value of every declared type from it, refusing each misfit by name. Fails if a type cannot be read without the kind's declaration inside the carrier.
4. Declarations in the config's own `[[registry.namespace]]` form fold across layers, shipped kinds lowest, by the stack's merge rule (`renki_config::meet`): a key holding one value takes the higher layer's, `values` appends, fields are appended and folded by name. A key the declaration struct does not name refuses the layer by name. Fails if a fold law needs a second statement of the rule.
5. One suite, over a fixture that writes rows in its form and can write an unreadable file, holds a table carrier and a header carrier from outside the crate, and each of its seven laws refuses a carrier built to break that law.

## What was tried, in order

1. `cargo test --offline` in this directory, under the repository's pinned toolchain (`out/01_cargo_test.out`): 10 tests of the laws, 17 of the registry, 1 doc test and 4 compile-fail doc tests pass. Dependencies are the published `tomlfuse-parse =0.0.1-rc.1`, `renki-config =0.0.3-rc.1`, `notko =0.0.1`, `letkajenkka =0.0.1-rc.1`, `serde` and `toml_edit 0.22`.

   ```
   test each_law_holds_for_the_unbroken_carrier ... ok
   test the_header_carrier_keeps_every_law_its_capacity_allows ... ok
   test the_table_carrier_keeps_every_law ... ok
   test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
   test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
   test src/lib.rs - (line 10) - compile fail ... ok
   test src/lib.rs - (line 38) - compile fail ... ok
   test src/lib.rs - (line 19) - compile fail ... ok
   test src/lib.rs - (line 29) - compile fail ... ok
   ```

   One test failed on its first run and was corrected: `a_header_carries_a_field_named_kind` asserted the row's place was line 3, and the run answered `left: 2, right: 3`. The carrier places a row at the line of its table, `[vocab]`, which is line 2 counted from the `+++` line. The assertion was wrong, not the carrier; it now says which line it means.

2. Each compile-fail test shown failing, by a feature that breaks its one guarantee, the doc tests run with it (`out/02_doc_tests_with_<feature>.out`). Each feature turns exactly its own test red and leaves the other three green:

   ```
   == open_fields          (the fields of `RowRef` made public)
   test src/lib.rs - (line 10) - compile fail ... FAILED
   Test compiled successfully, but it's marked `compile_fail`.
   == gather_when_closed   (a `gather` on `Registry<Closed>`)
   test src/lib.rs - (line 19) - compile fail ... FAILED
   == resolved_holds_expr  (`Resolved` set to `Expr`)
   test src/lib.rs - (line 38) - compile fail ... FAILED
   ```

   The fourth, reading a row of a registry still gathering, has no feature: making it compile is adding `row` to `Registry<Gathering>`, the same shape as `gather_when_closed`.

3. Each law shown failing, in `tests/laws.rs`: a carrier that is the table carrier but for one change, run against the one law that change breaks, gives `Err`; the unbroken carrier passes every law alone (`each_law_holds_for_the_unbroken_carrier`).

   | Law | The broken carrier |
   |---|---|
   | 1 round trip | turns every value to text |
   | 2 the file is no part of a row | prefixes the key with the file's stem |
   | 3 a second row of one id is handed back | drops a second row of one id |
   | 4 refusals by name | skips a row with no `id` |
   | 5 an unreadable file gives one refusal and no row | hands back nothing for an unreadable file |
   | 6 order does not matter | keeps only the first row of a file |
   | 7 the same bytes give the same rows | moves each row's line by a counter |

## The result

- A registry owning its kinds table and its rows needs no lifetime and no self-reference: `Registry<Gathering>` takes sources through any carrier as `&dyn Carrier`, `close()` runs the rules over the whole set, and `Registry<Closed>` hands out `RowRef<'r>`. A row's kind is always the kind it was typed against, because the row is never apart from its registry.
- The carrier trait needs no associated type: every carrier takes bytes and hands back `Raw` rows, so a trait object serves and the gather takes any mix of carriers. Which carrier reads which file stays the caller's.
- Typing in one place covers every type of the fixed set, scalar and list: `string`, `integer`, `boolean`, `date` (a calendar date: `2026-02-31` is refused), `time`, `datetime`, `span`, `ref`, a declared kind, each with `[]`. A moment is read from the form's own date or from text in the same form, the text read by the same TOML reader. A float, and a bare date in a text field, are the wrong type.
- Refusals carry the kind, key, field, declared type, value as written and place; the suite checks those names in the refusal, not a variant name.
- A row with a misfit is refused and the other rows of its file stay; a file the form cannot read gives one refusal and no row.
- The header carrier spells a row's kind by the name of its one table, so the shipped `vocab`, which declares a field `kind`, is carried whole.
- The same key from two origins is two rows; the same id from a table file and a header is one row with both places, reported as `duplicate-id`.
- A key that is a proper prefix of another of its kind is refused at `close`; the same keys across two kinds are not.
- A kind's `path` folds the leading names of a key into the fields it names, against the keys of their target kinds; a folded field written by hand, and a key with no reading or several, are refused.
- A whole value written as one `{{ }}` in a field that holds no text is an `Expr` once its inside parses as a letkajenkka query; in a text field the braces stay text.
- Declarations fold by `renki_config::meet` for every key: a higher layer's `required = false` lifts the lower's `true`, `values` appends, fields keep the order of their first layer. The shipped kinds are a layer of the same text: a project adding a field to `vocab` keeps every field of the shipped one. Two declarations of one key in one layer stay refused. `prefix`, a key no declaration takes, refuses its layer naming `prefix`; `console_direct` is read.
- Every unfit declaration the sketch plants is refused when the kinds are read: a bound off an integer, `min` above `max`, a listed value no value of the type holds (`2026-02-31` for a `date`), a field `id`, an unknown type, a field with no type in any layer.

## What is NOT established

- The sketch reads the declaration layers with `toml_edit::de` into serde structs, as the crate reads its config today. Reading the config and its layers through renki's manifest reader is not tried.
- `meet` is called with the shapes the declaration struct fixes; a layer that writes a key in a shape the struct does not take is refused by serde before any fold. Whether a per-entry `replace`, to narrow a closed set or take a field out, is wanted is not settled here.
- Spans: a place is a file and a line. A byte span per field, and the speed of either carrier, are not measured.
- The resolver: `Value<Resolved>` is shown unbuildable with an expression, but no resolver turns a `Registry<Closed>` of unresolved values into resolved ones.
- An expression is checked only to parse as a letkajenkka query; that its answer has the field's type is the resolver's.
- The text projection of a `Value` is shown for a date, a datetime, a list and a text; that every table the engine renders today is unchanged by it is not run against the engine.
- The fold of a key reads the keys of the target kinds of the same origin only; a key folding across origins is not tried.
