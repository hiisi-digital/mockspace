# Source changelist: a round's design is withdrawn and written again any number of times, and every changelist it set aside stays frozen in it

**Date:** 2026-12-11
**Doc changelist:** `202612110755-eomj_changelist.doc.lock.md`

The doc changelist's parts 0 to 6 are built in this half in that order, each part its own commits, each green alone and pushed before the next begins. A section below is written when its part lands and says of the tree only what is true of it at that commit. Parts 0 to 3 have landed; parts 4 to 6 have not.

## Where the tests run

- The engine and its lint crate are members of the repository's root workspace, which `cargo mock test` does not reach: it runs the members of the `mock/` workspace, and `-p mockspace-lint-rules` is refused there as matching no package. The tests of this half run by `cargo test -p mockspace --lib <filter>` and `cargo test -p mockspace-lint-rules <filter>` from the repository root.

## Part 0: the suite the design rests on

No behaviour changes in this part. Nothing outside tests is edited, and the verbs, the lints and the guards are as they were.

### CHANGE: `src/design_round/tests/harness.rs`, created

`Scratch`: a repository in a scratch directory with one crate (a design template and one source file) and the flat files of a round, everything committed. It writes files, commits, lists the round's files with their texts, reads the phase, and shows `git status`. `Scratch::drive` runs `lock`, `deprecate` or `unlock` over it and returns whether it succeeded and everything it wrote to standard error. A verb prints with `eprintln!`, which a test's own output capture swallows, so the verb runs in a child process of the test binary: the one ignored test at the end of the file, `the_child_of_the_harness_runs_the_verb_it_is_given`, started by `drive` and by nothing else, which ends the process with the verb's status.

### CHANGE: `src/design_round/tests/seal.rs`

Its own copy of the git helper is the harness's.

### CHANGE: `src/design_round/tests.rs`

Declares the two new test modules, `harness` and `reopen`.

### CHANGE: `src/design_round/tests/reopen.rs`, created

- Over the harness: `a_verb_is_driven_over_a_committed_repository_and_what_it_said_is_read`.
- Pinning today's phases, each case holding that no text is lost: `unlock_from_draft_impl_and_closed_lands_in_the_phase_it_lands_in_today` (DOC after each, the src changelist deprecated where there is one, the doc lock active) and `deprecate_in_doc_and_in_impl_lands_in_the_phase_it_lands_in_today` (TOPIC after `deprecate` in DOC, DOC after `deprecate` in IMPL). Part 4 rewrites them to the new phases.
- Each fault as a test asserting the outcome the design gives, run on the engine as it is and failing, then landed with `#[ignore = "red until part <n>: <fault>"]` naming the part that turns it green: `a_second_deprecate_in_doc_keeps_the_first_deprecated_text` (part 2), `a_second_unlock_keeps_the_first_deprecated_src_text` (part 2), `an_unlock_with_a_src_stray_beside_the_src_lock_keeps_both_texts` (part 2), `an_unlock_with_a_doc_stray_beside_the_doc_lock_keeps_both_texts` (part 4), `an_unlock_over_uncommitted_source_moves_nothing_and_names_the_files` (part 5), `an_unlock_over_an_untracked_source_file_moves_nothing` (part 5), `a_transition_over_an_uncommitted_changelist_edit_moves_nothing` (part 5), `an_unlock_in_impl_keeps_the_src_changelist_active` (part 4).

### CHANGE: `lint-rules/src/changelist_immutability.rs`, tests only

- `the_immutability_lint_refuses_each_edit_by_phase_and_status`: every cell of `check_changelist_edit` over both kinds, the three statuses and the five phases, with the sentence each refusal says.
- `every_status_transition_is_classified` becomes `every_status_transition_is_classified_for_both_kinds`, the same table over the doc kind and the src kind.

### CHANGE: `lint-rules/src/changelist_helpers.rs`, tests only

- `every_kind_and_status_of_a_changelist_name_parses`: the six names, each read as its kind and status, with the filename it was read from.

### Tests of part 0 and what they were shown to do

- The three tests of the lint crate pass on the tree, and each was shown failing under a mutant of the code it holds: `check_changelist_edit` refusing a doc changelist in DOC and not in CLOSED, `is_status_suffix_rename` admitting deprecated to active, and the parser reading `lock.md` as active.
- The three tests of the engine that hold today's behaviour pass. The eight fault tests were run with `--ignored` on the engine as it is and each failed, on the assertion for its own fault: the overwritten text, the missing numbered name, the verb that went on over uncommitted source or an edit, the src changelist deprecated in IMPL.

## Part 1: the name grammar and the phase table, read only

Nothing is written under a number yet: every transition still deprecates under the first name, `deprecated.md`. What changes is how a name is read and how the phase is derived.

### CHANGE: `lint-rules/src/changelist_helpers.rs`

- `DeprecationNo`, which of its kind a deprecated changelist is: `FIRST` has no number in its name and `new(n)` for `n` of two and over is spelled `deprecated.<n>`.
- `ClStatus::Deprecated` carries that number. `ClStatus::FIRST_DEPRECATED` is the first, `is_deprecated` asks for any, and `name_end_ere` gives the pattern a status ends a name with, the deprecated one taking every number its grammar allows.
- `ChangelistName`, the one reader and writer of a changelist's name: `parse`, `new`, `with_status`, `file_name`. It refuses `deprecated.0`, `deprecated.1`, a leading zero, a sign, a non-digit, a second number and a number past `u32`. `ParsedChangelist` is made from it, and `parse_changelist` is its parse.
- The phase rule is one declared table, `PHASE_TABLE`, over four `Facts` (an active doc, a locked doc, an active src, a locked src changelist) with `phase_of` evaluating it by the first row whose facts all hold. `current_phase` reads the facts of the round's changelists and asks it; a deprecated changelist, of any number, holds none.
- `deprecated_in_order` lists the deprecated changelists of a kind by number, then by id.

### CHANGE: `lint-rules/src/changelist_immutability.rs`, `changelist_seal.rs`, `deprecation_comparison.rs`

The immutability lint's own split of a name's suffix is gone: a rename is a transition when `ChangelistName` reads both names with one directory, id and kind, and the statuses are active to locked, active to deprecated of any number, locked to active or locked to deprecated of any number. The other two read a deprecated status by `is_deprecated` and match `Deprecated(_)`. The table of the lint's transitions is otherwise as it was.

### CHANGE: `src/design_round/files.rs`, `archive.rs`, `mod.rs`

`rename_cl` writes the new name through `ChangelistName::with_status` and the suffix writer `rewrite_filename` is gone. The legacy converter writes its changelist name through `ChangelistName`. `close` and `archive` tell a changelist by `ChangelistName::parse`, so a numbered deprecated changelist is the round's like the first. Every call of `rename_cl` that deprecates passes `ClStatus::FIRST_DEPRECATED`.

### CHANGE: `src/render_agent/guard_phase.rs`, created; `builtins.rs`

The write guard's tracked-file queries, its table from the four facts to a phase, and its patterns for a frozen and an active changelist and for the stray check are written by the generator from `PHASE_TABLE` and `name_end_ere`. The guard keeps no table or pattern of its own. Its input is as it was, the tracked changelists. Its phase differs from what it read before wherever a src changelist is present without a locked doc changelist: the old table read a locked src changelist as CLOSED and an active one as IMPL whatever the doc changelist was, and the table now reads them as the round's other readers do (an active doc changelist beside an active src one is DOC, and a src changelist with no doc changelist is TOPIC).

### Tests of part 1

In the lint crate, `lint-rules/src/changelist_name_tests.rs`: `a_changelist_name_reads_back_as_written_for_every_kind_status_and_number`, `a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two` (with `deprecated.0`, `deprecated.1`, `deprecated.01` and `deprecated.x` refused, and the others above), `the_phase_table_gives_each_combination_its_phase` (the table read against the rule written out by hand), `the_phase_reading_ignores_every_deprecated_number` and `a_round_with_several_bare_deprecated_names_of_different_ids_orders_them_by_id`. `every_status_transition_is_classified_for_both_kinds` takes the numbered deprecated names as targets and as sources.

In the engine: `src/render_agent/write_guard_reopen_tests.rs` holds `the_phase_table_and_the_generated_guard_table_agree_over_every_combination` (the guard script run over the sixteen combinations tracked in a repository), `the_write_guard_treats_a_numbered_deprecated_changelist_as_frozen` and `the_guards_pattern_and_the_parser_read_every_name_alike`. `src/design_round/tests/numbered.rs` holds `close_takes_every_numbered_deprecated_changelist`, `rename_round_carries_numbered_deprecated_changelists` and `a_round_open_under_the_earlier_names_reads_the_same_phase_and_closes_as_before`.

Each was shown failing under a mutant: the generated pattern for a deprecated number cut to one digit (the two guard tests over a name, not the table test), a table row weakened (`the_phase_table_gives_each_combination_its_phase`), a deprecated number of two and over counted as an active doc changelist (`the_phase_reading_ignores_every_deprecated_number`), `deprecated.1` read as a name (`a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two`), and a parser that reads no number (the close, the rename and the pattern test). No test of part 0 turns green in this part and none loses its `ignore`.

What the guard's table test holds is the table and not the input: over an untracked or a deleted changelist the guard and the engine can still give two phases.

## Part 2: renames that cannot replace

Every transition (`lock`, `deprecate`, `unlock`) now plans its renames, checks the plan, makes each rename by a call that refuses an existing target, and takes the next deprecated number of its kind. A file is never written over.

### CHANGE: `src/design_round/transition.rs`, created; `files.rs`, `mod.rs`

- `Renamer`, the one seam every rename of a transition goes through, with `NoReplace` as the system's refusing rename: `renameat2` with `RENAME_NOREPLACE` on Linux, `renamex_np` with `RENAME_EXCL` on macOS, `MoveFileExW` with no flags on Windows, each behind its target's gate, and a hard link then a removal where the system answers that it has no such call or on any other target. The macOS and Windows calls are written from their documentation and were not built or run here.
- `RenamePlan`, with private fields, made only by `RenamePlan::check`: it refuses a target that exists and two renames to one name, naming the file in the way. `RenamePlan::apply` makes the renames one by one through a `Renamer`; where one fails it moves the done ones back in reverse order, and where moving one back fails as well the error names every file of the plan and where its text is.
- `Transition`, the renames of one verb: `set` for a status, `deprecate` for the next deprecated number of the changelist's kind (counting the round's deprecated changelists and those the same transition already gave), `run` and `run_through` for the check and the renames. `rename_cl` and `deprecate_cl` are a transition of one step. `rename_cl` leaves `files.rs` for this file, where it no longer renames by itself.
- `cmd_lock`, `cmd_deprecate` and `cmd_unlock` build one transition each and run it once, so a rename that fails part way leaves the round as it was. A deprecation takes the next number of its kind: every `ClStatus::FIRST_DEPRECATED` outside the legacy converter is gone from the verbs.
- `Cargo.toml`: `libc` is a normal dependency on Linux and macOS, where it was a dev-dependency on Linux. No feature gates the call: the hard link and removal stand where it is not offered.

### CHANGE: `lint-rules/src/changelist_helpers.rs`

`next_deprecation_no`: one past the highest number of the kind among the changelists given, whatever their ids, the first where there is none, `None` where the numbers are spent.

### Tests of part 2

- `src/design_round/tests/transition.rs`: `no_transition_renames_onto_a_file_that_exists_and_nothing_moves_when_one_would` (the plan, and the unlock over a doc changelist beside the lock), `a_rename_refuses_a_target_made_after_the_plan_was_checked`, `a_rename_failing_part_way_moves_the_done_ones_back`, `a_move_back_that_fails_names_every_file_and_where_its_text_is`, and `a_plan_with_nothing_in_the_way_is_made_whole` as the control.
- `lint-rules/src/changelist_name_tests.rs`: `the_next_number_is_one_past_the_highest_of_its_kind_whatever_the_ids`.
- Shown failing under a mutant: the rename made by `std::fs::rename` (the target made after the check), the move back over no renames (the part-way and the move-back tests), the check of an existing target switched off (the first test), and the highest number read from the first deprecated changelists only (the next-number test).
- In `src/design_round/tests/reopen.rs`, `a_second_deprecate_in_doc_keeps_the_first_deprecated_text`, `a_second_unlock_keeps_the_first_deprecated_src_text` and `an_unlock_with_a_src_stray_beside_the_src_lock_keeps_both_texts` lose their `ignore` here and pass.
- Not held by a test: the macOS and Windows calls, and the hard link fallback, which no filesystem of this machine needs.

## Part 3: the comparison

A deprecated changelist is answered by a later one, and the live changelist of a kind answers the rest in one section. Only the texts of the changelists are read.

### CHANGE: `lint-rules/src/deprecation_comparison.rs`, `deprecation_comparison_tests.rs`

- `live_of_kind`: the active changelist of a kind, or else the locked one. The lint took the first one that was not deprecated, in the order of the listing.
- `unanswered`: the deprecated changelists of a kind in the order of their numbers and then their ids, less each that says nothing but a bare title and each for which a changelist after it holds a comparison section that passes the comparison check against it. A stub holds no section, so one deprecated after a text answers nothing, and a stub owes nothing.
- `errors_of_kind`: the live changelist is checked against every unanswered deprecated changelist, so its one section holds a `###` subheader for each `##` header and each backticked name of each. With no section and more than one owed, one error names them all.
- The lint runs this per kind over the round's changelists and keeps its `SHAME` escape keyed by the live changelist's name.

### CHANGE: `src/design_round/owed.rs`

The note a deprecation prints says that a later changelist of the kind answers the deprecated text and that the live changelist answers every one nothing came after.

### Tests of part 3

`a_deprecated_changelist_answered_by_a_later_one_is_owed_nothing_more`, `the_live_changelist_answers_every_unanswered_deprecated_changelist_of_its_kind`, `a_stub_deprecated_beside_a_lock_is_no_way_round_the_comparison` and `the_live_changelist_of_a_kind_is_the_active_one_before_the_locked_one`, in `deprecation_comparison_tests.rs`. Shown failing under a mutant: no later changelist read as answering (the first and the live-selection tests, with the live changelist chosen locked first), a later stub read as answering (the stub test), and only the last owed changelist checked (the one-section test). The whole lint crate passes, and the earlier tests of the lint are unchanged. No test of part 0 changes in this part.
