# Sketch findings: a row is built only from a declared kind, and one contract suite holds every carrier

Recorded outputs here are cut of the machine's paths: a build directory reads `target`.

**Date:** 2026-12-05
**Outcome:** WORKS
**Unblocks:** design round `202612050145-wbph` can name a row type that holds its kind by a borrow of the kinds table, one carrier trait, and one generic contract suite every carrier instantiates, with a compile-fail test for a row built without its kind.

## Hypothesis

Three things were believed, each with the case that must fail.

1. A row can be built only through the kinds table. A row holding its kind as a borrow of the table (`Row<'k>`, its fields private, `Kinds::row` its only constructor) cannot be written from a bare kind name, and cannot outlive the table it was built from. The failing case: either `compile_fail` doc test compiles.
2. Every carrier reads through one trait with an associated type for the file it reads (`Carrier`), and hands back rows with the place each was read and the refusals it made, never judging a second row of one id itself.
3. One generic suite (`contract::suite<C: Fixture>`) holds every carrier to the same laws: a round trip of every field shape, the file is no part of a row's identity, a second row of one id is handed back, and an undeclared kind, an undeclared field and a value of the wrong shape are each refused by name. The failing case: a carrier that breaks a law passes the suite.

The carriers of the sketch read an already split stand-in for a file, so nothing here parses TOML or a header. That keeps the sketch from writing a reader the stack already has a crate for.

## What was tried, in order

1. `cargo test` in this directory, under the repository's pinned toolchain (`out/01_cargo_test.out`): four unit tests and three doc tests pass. The two carriers, `Table` and `Header`, each pass the suite; the two broken carriers are refused (`tests::a_carrier_that_breaks_a_law_is_refused`); one id read through two carriers is one key of a map with both places kept (`tests::a_registry_holds_the_rows_of_every_carrier_by_id_and_finds_the_second`).

   ```
   test tests::a_registry_holds_the_rows_of_every_carrier_by_id_and_finds_the_second ... ok
   test tests::the_table_carrier_holds_every_law ... ok
   test tests::a_carrier_that_breaks_a_law_is_refused ... ok
   test tests::the_header_carrier_holds_every_law ... ok
   test src/lib.rs - Row (line 163) - compile fail ... ok
   test src/lib.rs - Row (line 156) - compile fail ... ok
   ```

2. The two `compile_fail` doc tests were pinned to their error codes, `E0451` (a private field written in a struct expression) and `E0597` (a value that does not live long enough), so a test failing for another reason does not count (`out/02_doc_tests_with_codes.out`). Both pass with the codes pinned.

3. The case that must fail, shown failing: the three fields of `Row` were made `pub` and the doc tests run again (`out/03_doc_tests_with_the_fields_made_public.out`). The first compile-fail test then builds, and rustdoc refuses it:

   ```
   ---- src/lib.rs - Row (line 156) stdout ----
   Test compiled successfully, but it's marked `compile_fail`.
   ```

   The fields were made private again and the source restored from its copy.

4. The suite's own failing case is in the tests: `Dedupes` drops a second row of one id, as today's loader does before any registry sees it, and `NoPlace` gives every row one place. The suite refuses both, naming the law (`was dropped`, `place`).

## The result

- A row type whose kind is a borrow of the kinds table compiles, and with private fields and one constructor, building a row from a bare kind name does not compile (E0451), nor does keeping a row past its table (E0597).
- One trait with an associated file type is enough for a table carrier and a header carrier to share one suite with no code of either inside it.
- The suite catches a carrier that drops a duplicate and one that loses where a row was read.

## What is NOT established

- The `E0597` test was not shown failing in a broken state: the sketch did not build a variant whose row owns its kind. What it shows is only that the borrow form refuses the case.
- Whether a registry holding `Row<'k>` beside the `Kinds` it borrows from is comfortable for every caller: the sketch keeps the table outside the registry, in two phases (kinds first, rows after). A registry owning both would need the table pinned or an index brand instead of a borrow; that is not tried here.
- Nothing about reading real bytes: spans, a parse failure by name, and the speed of either carrier are the carriers' own rounds, through `tomlfuse-parse`.
- The value shapes here are four. The design's list (the time types, a citation, a selector, lists) is not exercised.
