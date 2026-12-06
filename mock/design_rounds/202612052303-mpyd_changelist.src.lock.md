# Source changelist: what a gate reads, what it cannot read, and where a reference stands

**Date:** 2026-12-05
**Doc changelist:** `202612052303-mpyd_changelist.doc.lock.md`

Each change is green before the next. Every test below says how it was seen to fail without its piece, or that it guards behaviour that already held. The faults were seen with the engine as it stood before the round, a build of the branch before it, over repositories made for each: a tracked file deleted from the working tree, one with a path that is not UTF-8 and one whose text is not UTF-8 each passed the commit gate with nothing said; a reference to a field declared internal passed the commit gate and a generation run, and the page held the braces; the key of a `reference` row through a template stayed literal and nothing said it; a typed key on line 4 and a list item on line 10 were named at lines 1 and 6; a fence in a blockquote and a code span over two lines were read, and a placeholder after an escaped backslash was not; a placeholder naming an undeclared namespace, planted in a research note a data ref holds, passed the commit gate with nothing said. The same repositories give the findings the design says with the engine after the round.

## CHANGE: `crates/mockspace-refnames/src/fence.rs`, `src/fence_tests.rs`

- `Fences::prose` takes the `>` of each blockquote and the blanks beside them off a line before it reads a fence, and, outside a fence, the marker of each list item; a fence closes only at the depth of blockquotes it opened at. The renderer, the citation reader and the reader of references read fences through it, so they agree.
- Tests: rows of the table for a fence in a blockquote, in a list inside one, on the line of a list marker, after an ordered marker, a quoted fence line inside an unquoted fence, and a marker with no blank after it.

## CHANGE: `crates/mockspace-registry/src/resolver/computed.rs`, `src/resolver/mod.rs`, `src/resolve.rs`

- New: `Computed`, the fields the renderer computes, `Id` of every row and `Citation` of a `reference` row, with `Computed::of`, `Computed::name` and `Computed::kind`. `Miss::is_computed_field` asks `Computed::of`, and the renderer asks it in both arms that read a field, computing the key for `Id` on every kind, a `reference` row included, where it looked the field up among the row's own before.
- New: `Miss::FieldWithheld`, the answer of `Resolver::resolve` for a field the kind declares internal. The renderer writes `Found::Hidden` in its place, so no page carries the braces.

## CHANGE: `crates/mockspace-registry/src/unresolved/`, `src/typed/carrier.rs`, `src/typed/table.rs`, `src/rowref/mod.rs`

- `text.rs`: a document is read paragraph by paragraph, so a code span over the lines of one is blanked with its line breaks kept; a run of backticks that never closes opens none; an escape is an odd run of backslashes.
- `rows.rs`: a key of a field typed as a kind and an item of a `ref` field are placed at the line their value stands on, found quoted first, the nth of equal texts at its nth place, as a placeholder in a field is. The text of a file is asked for only on a miss and kept, with its `Lines` and the ranges of its values.
- `carrier.rs`: `Lines`, the line starts of a file's bytes, in place of `line_of`, which counted from the first byte each call; `table.rs` makes one for each read and for `value_ranges`, which takes it.
- `rowref`: `Nearest` keeps the keys of each kind, ordered by length, and each answer, so a run asks a kind's keys once and compares a key only with those of a length close enough; `nearest` asks a fresh one. `References` holds one.
- The tests that held the old place or the old rendering say the new: a dangling key of a typed field at the line of its value in `unresolved/tests.rs` and in `tests/without_the_engine.rs`, and a field declared internal rendered as nothing in `tests/fixtures/renders_as_before.txt` and in the engine's `registry` tests.
- Tests, in `unresolved/reading_tests.rs`: a key and each item of a list over several lines at their own lines; a fence in a blockquote, in a list in one and in a list, read as neither a document nor a template, and the quote after the fence read; a code span over two lines, and the paragraph break that ends one; a run that never closes; an escaped backslash and an escaped brace; a field declared internal a miss of the resolver and a finding saying it is withheld; every `Computed` answered by the resolver and the renderer.

## CHANGE: `src/entry/reference_files.rs`, `src/entry/reference_files_tests.rs`, `src/entry/dispatch.rs`

- `reference_files::tracked` lists from the index under the mock directory and the docs directory, and returns the names whose path is not UTF-8 beside the files. `findings` takes what the data refs hold (`RefFiles`), reads every template and document of both lists, the templates under `agent/` and the hand pages under `docs/` among them, and reports `references-not-read` for a file the listing names that is not in the working tree, is no file there, has a path or a text that is not UTF-8, or cannot be read; a held file its instance removed is not read. A listing that cannot be made, of git or of the data refs, is the same finding.
- `registry_gate` hands `findings` what the data refs hold where the run already asked them, as the lint run does; on the generation run and the rows gate `findings` asks them once itself. Its comments no longer say a run chooses which findings it blocks on, and `dispatch.rs` keeps its length. `reference_files_tests.rs` carries the licence header.
- Test: a path that is not UTF-8 is named by the listing and the file beside it listed.

## CHANGE: `src/render_agent/skills/reference-syntax/SKILL.md`

- The examples of a link name neutral spaces; the bullet on links says the hand pages under `docs/` are read and names `references-not-read`.

## CHANGE: the root tests

- `tests/common/mod.rs` holds `push_base`, `stderr` and `taplo_present` beside `write`; `tests/reference_gate/mod.rs` holds only the repository and the runs, which every binary that includes it uses; `tests/registry_findings_block_every_run.rs` and the binaries of the gates of references use the common ones.
- `tests/registry_unresolved_reference_gate.rs`: the plants of a typed field and a `ref[]` item assert the line of their value; the test that held `docs/` unread holds a hand page under `docs/` and a template under `agent/` read on both gates and a plain run, with a code span in each left alone; a reference to a field declared internal fails both gates and a generation run, saying it is withheld, and the page carries no braces.
- `tests/registry_reference_files.rs`: a tracked file deleted from the working tree, a tracked file with a path that is not UTF-8 and a tracked document that is not UTF-8 each fail the commit gate, the push gate and a plain run as `references-not-read`.
- `tests/registry_reference_files_held_by_a_data_ref.rs` is new: a template and a document a data ref holds, each naming a row no row has, fail both gates and a plain run at their lines, with the control green.
- `tests/registry_reference_in_the_old_spelling.rs` is new: what each place does with a reference in the spelling before the standard, as the hand page says.

## CHANGE: the repository's own pages

Every reference that answers nothing in the repository's own tracked templates, documents and hand pages is put right.

## Tests run before the source lock

`cargo test -p mockspace-registry --features test-support --no-fail-fast`, `cargo test -p mockspace-refnames`, the engine's `--lib -- registry:: entry::`, the root test targets touched, `cargo mock --lint-only --commit`, `cargo mock --lint-only --strict`, `cargo mock`.
