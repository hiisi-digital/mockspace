# Source changelist: a round's design is withdrawn and written again any number of times, and every changelist it set aside stays frozen in it

**Date:** 2026-12-11
**Doc changelist:** `202612110755-eomj_changelist.doc.lock.md`

The doc changelist's parts 0 to 6 are built in this half in that order, each part its own commits, each green alone and pushed before the next begins. A section below is written when its part lands and says of the tree only what is true of it at that commit. Parts 0 to 6 have landed.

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

The write guard's tracked-file queries, its table from the four facts to a phase, and the patterns by which it sorts a name into a changelist of a kind and a status, and for the stray check, are written by the generator from `PHASE_TABLE` and from `ChangelistName::ere`, which builds the whole name's pattern from the round id's own pattern (`round_id::id_ere`), the kind, and `ClStatus::name_end_ere`, whose deprecated number is every number from two up to the bound of `DeprecationNo`'s own type. The guard keeps no table or pattern of its own and no substring that sorts a name: a name no generated pattern matches is no changelist to it, as it is none to the parser. Its input is as it was, the tracked changelists. Its phase differs from what it read before wherever a src changelist is present without a locked doc changelist: the old table read a locked src changelist as CLOSED and an active one as IMPL whatever the doc changelist was, and the table now reads them as the round's other readers do (an active doc changelist beside an active src one is DOC, and a src changelist with no doc changelist is TOPIC).

### Tests of part 1

In the lint crate, `lint-rules/src/changelist_name_tests.rs`: `a_changelist_name_reads_back_as_written_for_every_kind_status_and_number`, `a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two` (with `deprecated.0`, `deprecated.1`, `deprecated.01` and `deprecated.x` refused, and the others above), `the_phase_table_gives_each_combination_its_phase` (the table read against the rule written out by hand), `the_phase_reading_ignores_every_deprecated_number` and `a_round_with_several_bare_deprecated_names_of_different_ids_orders_them_by_id`. `every_status_transition_is_classified_for_both_kinds` takes the numbered deprecated names as targets and as sources.

In the engine: `src/render_agent/write_guard_reopen_tests.rs` holds `the_phase_table_and_the_generated_guard_table_agree_over_every_combination` (the guard script run over the sixteen combinations tracked in a repository), `the_write_guard_treats_a_numbered_deprecated_changelist_as_frozen` and `the_guards_pattern_and_the_parser_read_every_name_alike`. `src/design_round/tests/numbered.rs` holds `close_takes_every_numbered_deprecated_changelist`, `rename_round_carries_numbered_deprecated_changelists` and `a_round_open_under_the_earlier_names_reads_the_same_phase_and_closes_as_before`.

Each was shown failing under a mutant: the generated pattern for a deprecated number cut to one digit (the two guard tests over a name, not the table test), a table row weakened (`the_phase_table_gives_each_combination_its_phase`), a deprecated number of two and over counted as an active doc changelist (`the_phase_reading_ignores_every_deprecated_number`), `deprecated.1` read as a name (`a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two`), and a parser that reads no number (the close, the rename and the pattern test). No test of part 0 turns green in this part and none loses its `ignore`.

What the guard's table test holds is the table and not the input: over an untracked or a deleted changelist the guard and the engine can still give two phases.

## Part 2: renames that cannot replace

Every transition (`lock`, `deprecate`, `unlock`) now plans its renames, checks the plan, makes each rename by a call that refuses an existing target, and takes the next deprecated number of its kind. A file is never written over.

### CHANGE: `src/design_round/transition.rs`, created; `files.rs`, `mod.rs`

- `Renamer`, the one seam every rename of a transition goes through, with `NoReplace` as the system's refusing rename: the system call `renameat2` with `RENAME_NOREPLACE`, made by its number, on Linux with glibc or musl, since the pinned `libc` declares the wrapper for glibc alone and the number for both; `renamex_np` with `RENAME_EXCL` on macOS, `MoveFileExW` with no flags on Windows, each behind its target's gate, and a hard link then a removal where the system answers that it has no such call or on any other target. The macOS and Windows calls are written from their documentation and were not built or run here. The musl gate was not built either, no musl target being installed: that it compiles rests on the pinned `libc` declaring `SYS_renameat2` for every musl architecture it serves, which was read in its source.
- `RenamePlan`, with private fields, made only by `RenamePlan::check`: it refuses a target that exists and two renames to one name, naming the file in the way. `RenamePlan::apply` makes the renames one by one through a `Renamer`; where one fails it moves the done ones back in reverse order, and where moving one back fails as well the error names every file of the plan and where its text is. Where the rename that failed was the fallback's and its link was made before the removal of the old name failed, the error says the text now stands under both names and names them, and does not say that nothing is changed; `link_then` is the link and the removal behind `link_then_remove`, taking the removal as an argument so a test can fail it.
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
- The fallback is held by tests that call it directly: `the_fallback_moves_by_a_link_and_a_removal_and_refuses_a_target_in_the_way`, `only_an_answer_that_says_the_call_is_not_offered_is_read_so` and `the_rename_falls_back_where_the_call_is_not_offered_and_only_there`, in `src/design_round/tests/transition.rs`, over the link and the removal, the answers read as not offered, and the choice between the call and the fallback, each shown failing under a mutant (the link replaced by `fs::rename`, and every answer read as not offered).
- Not held by a test: the macOS and Windows calls, and the musl build.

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

## Part 4: the verbs and the phase's type

Every sentence of the part holds at this commit but two, said under "Not done".

### Whether the test verb runs documentation tests

It does not reach the engine at all. `cargo mock test` runs the members of the `mock/` workspace; the engine is a member of the root workspace, and its library is not among them, so no documentation test of the engine runs under it, `--plain` included. The four compile-fail tests are therefore written where they are run: as documentation tests of the engine's library, which `cargo test -p mockspace --doc design_round` runs from the repository root, as every other test of the engine runs. The verb is not changed: making it reach the root workspace is the work on the test verb and not on a round's verbs.

### CHANGE: `src/design_round/phase.rs`, created; `refused.rs`, created; `mod.rs`, `verbs.rs`

- `Topic`, `Doc`, `Draft`, `Impl` and `Closed` are the marks of a phase (the sealed trait `Mark`), and `Round<M>` is a round read in the phase `M` stands for, made only by `ReadRound::read`, which reads the phase once and gives the round back as the variant of its mark. The marks, `Round`, `ReadRound`, `CheckedTree`, `Landed`, `Step`, `RenamePlan`, `Renamer`, `NoReplace` and `RenameResult` are public in the engine's library, which is the crate that reads the phase from the directory.
- `unlock` is a method of the `Unlockable` marks, `Draft`, `Impl` and `Closed`; `deprecate` of `Doc`, `Impl` and `Topic`; `lock` of `Doc` and `Impl`; `retire_stubs` of every mark. The command still reads the phase at its entry, since the phase is read at run time.
- `Round<Topic>::deprecate` takes the plan as a value, a `KeptPlan`, which only `Round<Topic>::kept_plan` builds, by looking for the src changelist `unlock` kept. A round in TOPIC with none kept returns `None` there, where the command gives its refusal, and reaches no rename: the mark is the phase's, and a kept plan is a fact of the directory, not a sixth phase. `lock` of a round read in DOC is two methods, `lock_with_plan` and `lock_without_plan`, each taking the plan or the `NoPlan` that `Round<Doc>::plan` found and the tree checked for the phase that case leads to, and `deprecate` of a round read in DOC takes that plan as well. A plan holds the directory of the round it was found in, and a verb of another round refuses it before anything moves; `lock_with_plan` also refuses where the changelist the plan kept is gone, and `deprecate` in DOC withdraws the changelist its plan names and does not look for one again. A plan of none is refused, by `lock_without_plan` and by `deprecate` in DOC, before anything moves, where a src changelist now stands beside the doc changelist; the refusal names it and says to read the round again.
- A verb that renames takes a `&CheckedTree<M>`, `M` the mark of the phase the verb leads to, so a tree checked for another phase does not compile. `CheckedTree` has a private field and `CheckedTree::check` returns it; no phase is compared at run time. The check holds, at this commit, one refusal: the one `lock` made over doc templates not committed, asked when the transition leads to DRAFT or IMPL. The refusals of part 5 are not in it yet.
- Each verb plans its renames in one `Transition` and runs it once, through the plan of part 2.
- `unlock` in DRAFT, IMPL and CLOSED deprecates the doc lock, and the doc changelist beside it first where there is one, so the lock is the newest of its kind; an open src changelist in IMPL stays active; in CLOSED the src lock is deprecated too, after a src changelist beside it. The round reads TOPIC after it.
- `deprecate` in DOC withdraws the doc changelist and a src changelist kept beside it, to TOPIC; in IMPL the src changelist, the doc changelist staying locked, to DRAFT; in TOPIC a kept src changelist, TOPIC staying. A stub beside a lock of its kind is retired in any phase, the phase kept. DRAFT and CLOSED with no stub are refused, naming `unlock`.
- `lock` in DOC goes to IMPL where a src changelist is open and to DRAFT where none is.
- `refused.rs` holds the compile-fail documentation tests as private items named for them, which the documentation test run reaches and the library's public surface does not carry: `an_unlock_of_a_round_read_in_doc_does_not_compile` (`E0599`), `a_close_of_a_round_read_in_draft_does_not_compile` (`E0599`), `a_plan_built_by_hand_does_not_compile` (`E0451`), `a_checked_tree_built_by_hand_does_not_compile` (`E0451`), `a_kept_plan_built_by_hand_does_not_compile` (`E0451`), `a_renaming_verb_without_a_checked_tree_does_not_compile` (`E0061`), `a_topic_deprecated_with_no_plan_does_not_compile` (`E0061`) and `a_tree_checked_for_another_phase_does_not_compile` (`E0308`).
- `rename_cl` and `deprecate_cl` are gone from `transition.rs`: no verb renames one changelist outside a transition it plans.

### CHANGE: `lint-rules/src/changelist_immutability.rs`

- The table of lifecycle renames is active to locked, active to deprecated of any number, and locked to deprecated of any number. Locked to active is out of it.
- A rename that makes a locked or a deprecated changelist active is reported with what it was, and refused in every phase: an active doc changelist is editable in DOC, so without the mark the rename would pass there.

### CHANGE: the texts that say what the verbs do

`src/render_agent/templates.rs` (the generated skill: the names, `lock`, the rule on revising, the phase table's note), `src/entry/help.rs` (`lock`, `unlock`, `deprecate`), the module documentation of `src/design_round/mod.rs`, `unlock`'s warning and `deprecate`'s refusals in `src/design_round/verbs.rs`, `src/design_round/subjects.rs` (the commit subjects of `unlock` and of `deprecate`), the seal lint's two messages in `lint-rules/src/changelist_seal.rs`, and two words in `lint-rules/src/deprecation_comparison.rs`.

### Tests of part 4

- `src/design_round/tests/reopen.rs`: `an_unlock_in_draft_deprecates_the_doc_lock_and_goes_to_topic`, `an_unlock_in_impl_keeps_the_src_changelist_active_and_owes_nothing_for_it`, `an_unlock_from_closed_deprecates_both_locks`, `an_unlock_leaves_the_lock_renamed_whole`, `a_deprecate_in_impl_returns_to_draft_with_the_doc_still_locked`, `a_deprecate_in_doc_withdraws_a_kept_src_changelist_beside_it`, `a_deprecate_in_topic_withdraws_a_kept_src_changelist` and `a_doc_lock_beside_an_active_src_changelist_returns_to_impl`.
- `src/render_agent/write_guard_reopen_tests.rs`: `the_write_guard_lets_a_topic_be_written_after_unlock`, over a round unlocked from each of DRAFT, IMPL and CLOSED and committed.
- `lint-rules/src/changelist_immutability_tests.rs`: `a_locked_changelist_renamed_to_active_is_refused` (the three names a frozen changelist has, in the phase that edits its kind), and the table of `every_status_transition_is_classified_for_both_kinds` with locked to active refused.
- Part 0's phase test of the unlock is rewritten to the new phases as the three tests of the unlock per phase, `an_unlock_in_draft_deprecates_the_doc_lock_and_goes_to_topic`, `an_unlock_in_impl_keeps_the_src_changelist_active` and `an_unlock_from_closed_deprecates_both_locks`, over one helper that holds the phase, the files, the texts and what the verb says, and it stands under its own name as one test, `unlock_from_draft_impl_and_closed_lands_in_the_phase_it_lands_in_today`, that runs the three phases over that helper and adds no assertion beyond the phase each lands in. The design owes that one claim under both sets of names, and the tree holds both. Its deprecate counterpart is rewritten to the new phases and keeps its name, `deprecate_in_doc_and_in_impl_lands_in_the_phase_it_lands_in_today`, which the new phases make true again. `an_unlock_with_a_doc_stray_beside_the_doc_lock_keeps_both_texts` and `an_unlock_in_impl_keeps_the_src_changelist_active` lose their `ignore` here and pass. The verb half of part 2's `no_transition_renames_onto_a_file_that_exists_and_nothing_moves_when_one_would` asked an unlock over a doc changelist beside the lock to refuse; the design now deprecates that changelist first, so the test asserts the unlock keeps both texts, and the plan's refusals it also holds are unchanged.

### What the runs gave

- Shown failing under a mutant, then restored: the src lock left out of an unlock from CLOSED (the closed test, the phase test and the two stray and second-unlock tests that read it), and `lock` leading to DRAFT whatever is kept (the test of the doc lock beside a src changelist). The four documentation tests are pinned: one with its code changed to another failed.
- `cargo test -p mockspace --lib` whole: 2003 passed, 4 failed, 35 ignored; the four are the known ones outside this round (`suggest_subcommand_declines_far_words` and the three `bench_builds::tests::a_sweep_*`), and `the_peers_lint_fails` of its own binary fails as before. `cargo test -p mockspace --doc design_round`: 4 passed. `cargo test -p mockspace-lint-rules` whole: 659 passed, 8 ignored; doc tests 4 passed, 4 ignored; integration 3 passed.

### Not done

- The test verb does not run the library's documentation tests, and the four compile-fail tests, and those written beside them, run under `cargo test -p mockspace --doc design_round` from the repository root. Making the verb reach them is not a change of a round's verbs: the verb selects and records by the packages and test binaries of the mock directory's workspace, and a tree of its own for the root workspace's library needs a unit, a fingerprint and a record that the verb's design does not give.

`close` is a method of the round read in CLOSED, `Round<Closed>::close`, which the command calls once the round reads that phase; `archive` runs in every phase and takes no mark, as the verbs' topic says.

## Part 5: the refusals of every renaming verb

`lock`, `unlock` and `deprecate` (and the retiring of a stub) now refuse before anything moves, naming each file once and saying what to do with it. The check of a tree holds what the topics give it, in place of the one refusal of part 4.

### CHANGE: `lint-rules/src/changelist_required.rs`, `changelist_doc_gate.rs`, `changelist_lock.rs`

- Each gate takes the phase as an argument: `changelist_required::refused_in`, `changelist_doc_gate::refused_in` and `changelist_lock::frozen_in` (which gives the doc templates and the source its locks freeze) are the files the gate refuses with the round in a phase, each with how it differs from `HEAD`. The lint of each asks its function with the phase the round is in and puts its message on each file, as it did; the verbs ask with the phase they lead to.
- `pending_doc_templates` is private to the doc gate and no longer exported: `lock`'s own refusal over uncommitted templates is the doc gate's, asked with the phase `lock` leads to.

### CHANGE: `lint-rules/src/changelist_verb_refusals.rs`, created; `lib.rs`

- `changelists_differing_from_head`: the changelists of the round that differ from `HEAD`, staged, unstaged or untracked, read through the one reader of changed files the gates use. A text a transition left under two names differs, for the name it made is in no commit.
- `gate_refusals`: the files the three gates refuse in a phase, each once under the first of `changelist-required`, `changelist-doc-gate` and `changelist-lock` that names it.

### CHANGE: `src/design_round/phase.rs`, `src/entry/help.rs`

- `CheckedTree::check` refuses, with one message naming every file, a changelist of the round that differs from `HEAD` and every file `gate_refusals` gives for the phase the verb leads to. For a changelist it says to commit it first, except one unlocked beside the lock of its kind, which no commit takes while the seal lint sees the two together: of that it says to copy its text aside, remove the file, run the verb again and write the text into the changelist opened next. For source it says to commit it while the phase it is in takes it, or set it aside. For templates what it says is chosen by the verb and the phase it runs in, with the `Act` it is given and never by the phase led to alone: `lock` in DOC says the lock ends the window they can be committed in, so commit them first; `deprecate` in DOC and `unlock` say the edits of a design being withdrawn are not committed and are set aside or written again in the next doc window; any other, `lock` and `deprecate` in IMPL and the retiring of a stub, says the doc window is closed while the locked design stands, so the edits are set aside. Source is told from a template by the gate that refused it, `GateRefusal` carrying its `Gate` and its `Work`, taken from the way the gates already split what they refuse, and not from the ending of a file. `retire_stubs` asks for its own phase.
- `lock`, `unlock` and `deprecate` in the command help say that they refuse, naming each file and moving nothing.

### Tests of part 5

- `src/design_round/tests/refusals.rs`: `a_renaming_verb_refuses_a_staged_source_file_the_phase_it_leads_to_refuses` (an unlock, a deprecate and a lock from IMPL, and a lock that leads to DRAFT), `a_deprecate_from_doc_refuses_an_uncommitted_template_and_says_to_set_it_aside`, `a_lock_refuses_a_changelist_edit_not_committed` (unstaged, staged and untracked, with the committed edit as the control), `a_renaming_verb_lets_through_what_the_gates_of_the_phase_it_leads_to_take`, `a_refusal_names_each_file_and_moves_nothing` and `a_text_left_under_two_names_is_refused_by_the_next_transition`.
- In `src/design_round/tests/reopen.rs`, `an_unlock_over_uncommitted_source_moves_nothing_and_names_the_files`, `an_unlock_over_an_untracked_source_file_moves_nothing` and `a_transition_over_an_uncommitted_changelist_edit_moves_nothing` lose their `ignore` here and pass.
- Shown failing under a mutant, then restored: the check returning nothing (the five refusal tests, the three tests of part 0, and the seal tests over a template), and the gates asked with TOPIC whatever the verb leads to (the test of what the gates of the phase let through).
- A test of the seal changed: `a_src_lock_does_not_ask_about_templates` held that a src lock over an uncommitted template succeeds. The design asks the gates with the phase the verb leads to, and the doc gate refuses a template in CLOSED as it does in IMPL, so it is `a_src_lock_is_refused_over_a_template_the_doc_gate_refuses_in_closed` and holds the refusal and that nothing moves.

## Part 6: `undocumented-type` asks a crate's own design documents

A type defined in a crate must be named in that crate's own `README.md.tmpl`, `DESIGN.md.tmpl` or a `DEEPDIVE_*.md.tmpl`, the three as one set. A name in another crate's documents documents nothing, and nor does one in `SHAME.md.tmpl`.

### CHANGE: `lint-rules/src/undocumented_type.rs`

- The documented names are gathered per crate, from the crate's own `doc_templates()`, where they were gathered once over every crate handed to the lint, `SHAME.md.tmpl` included. A type that was named only in another crate's document, or only in a `SHAME.md.tmpl`, is now refused.
- The `SHAME.md.tmpl` entry is asked for the type as its own entry: fifty words or more downgrade the finding to a warning and a shorter one is an error. Before, a `## <Type>` header in the shame document counted as naming the type, so neither branch of the entry check could be reached.
- It still reads structs, enums and traits of a crate's `src/lib.rs`, as it did, and only that file: a type defined in another module file of the crate is not seen, and a crate with no `src/lib.rs` has nothing read. The module documentation says so. A `SHAME.md.tmpl` entry is a whole `## <type>` heading and runs to the next heading of its level or above: a longer name that begins with the type's, and a `###` heading holding `## <type>`, are no entry for it. A function, a constant, a macro or a method that a correction gave up and left standing is refused by nothing, and a type taken out of one document and still named in another document of the same crate passes. The module documentation says both.

### CHANGE: `src/lint/scope_tests.rs`

Three tests held that a scoped run must read the design documents of every crate so that a type another crate's document names is not refused. The lint no longer reads another crate's documents, so each now holds the law that the scoped and the unscoped run agree over the crate's own documents: `a_type_documented_in_an_unscoped_crate_is_documented` is `a_type_is_documented_by_its_own_crates_design_whatever_the_scope`, `a_doc_only_scoped_run_reads_the_documents_of_every_crate` is `a_doc_only_scoped_run_reads_the_documents_of_its_crate`, and in `every_scope_reaches_the_verdict_of_the_unscoped_run_in_every_mode` each crate's own document names its type. Each keeps the control that the lint is live where nothing names the type, and gains the case of a name only in another crate's document.

### Tests of part 6

- `lint-rules/src/undocumented_type.rs`: `a_type_named_only_in_another_crates_design_is_reported`, `a_type_named_in_its_own_crates_design_passes` (the three documents as one set), `a_type_a_correction_gave_up_and_left_standing_is_reported` (with the two things it does not hold) and `a_shame_entry_makes_the_finding_advisory` (and a short entry does not).
- Shown failing under a mutant, then restored: the names gathered over every crate and the shame document as before (the first, the third and the fourth test; the second holds a case that passes under both).

### Every crate of this repository the narrowing finds

None. Three crates under `mock/crates` define structs, enums or traits in their `src/lib.rs` outside test modules, `mockspace-builtin-lints`, `mockspace-refnames` and `mockspace-test-fixtures`, and each names every one in its own design documents. The engine built from this tree, run on this repository with `--dir mock --lint-only --strict`, the push severity, passes. The repository's own launcher pins the engine to its trunk and so did not run the narrowed lint: the pass above is the engine of this tree run directly.

### What the runs gave, at the end of part 6

- `cargo test -p mockspace-lint-rules` whole: 663 passed, 8 ignored; doc tests 4 passed, 4 ignored; integration 3 passed.
- `cargo test -p mockspace --lib` whole: 2012 passed, 4 failed, 32 ignored; the four are the known ones outside this round, as at part 4. `cargo test -p mockspace --doc design_round`: 4 passed. The three ignored tests of part 0 that part 5 turned green are no longer among the ignored.

## After the parts: what was added to them, and what is not built

- `close` is a method of the round read in CLOSED, and `rename-round` writes a changelist's name through `ChangelistName` for each name the grammar spells, moving the rest of a round's files by the id at their head.
- The write guard and the parser read every name alike: `round_id::id_ere`, `ChangelistName::ere` and `DeprecationNo::name_number_ere` give the guard's patterns from the grammar and the bound of the number's own type, and the guard sorts a name by those and by no substring.
- The rename that refuses an existing target is made by the system call by number on glibc and musl, and by the hard link and removal elsewhere on Linux; the fallback and what counts as the call not being offered are held by tests that call them.
- A changelist unlocked beside its lock and not committed is told how to leave the tree; the advice for a template is chosen by the verb and its case; a `SHAME.md.tmpl` entry is a whole heading, found by one function, `shame_entry::find_shame_entry`, which `undocumented-type`, `design-doc-source-mismatch` and `deprecation-comparison` all ask, and the comparison lint finds its section by the whole of the heading the design names, `## Comparison to deprecated changelist`, in any case and no other: the lint reads only the flat changelists of the open round, and none of them writes another heading.
- `design-doc-source-mismatch` is a lint no part of this round names. Its lookup of a `SHAME.md.tmpl` entry was mended in this round all the same, because it matched a heading by a prefix of it as the lint on undocumented types did, and the class of that lookup is one: the three lints now ask one function.
- A kept plan is tied to the round it was found in: it holds the round's directory, the verbs of `Round<Doc>` and `Round<Topic>` that take one refuse a plan of another round, and the verb that withdraws the doc changelist uses the plan it is given where it looked again. The tie is a comparison made at run time, since the plan is a fact of a directory and the round is a value of one; making a plan the round's own by type would take the plan into the round's value and change the verbs' signatures the topics name.
- A changelist unlocked beside the lock of its kind, once removed as the refusal advises, is held by the lints that gate a commit of the round: the seal, the immutability lint, the required, doc-gate and lock gates, run over the tree with the removal staged, say nothing, and say the seal's refusal while the changelist sits beside the lock. The commit of the removal is not made with hooks in the tests of the verbs: their scratch repository has no mockspace configuration, no hook installed and none of the crate documents the engine's whole lint run asks for, and the engine's run is the launcher's, which runs the trunk's engine.
- A parsed changelist is its `ChangelistName` and nothing beside it: the file name, the kind and the status are asked of the name, and the name is never optional. How a file differs from `HEAD` is a type at its source, `src_layout::Differs` (staged, unstaged, untracked, changed on its ref), which the walk returns, the three gates and `GateRefusal` carry, and which says the words a refusal prints as it always did. Whether a refused file is source or a template is `GateRefusal`'s `Work`, given by the gate that refused it and held by a test over `gate_refusals` in each phase.
- The number a deprecated name takes is held at its bound: the parser reads the largest number the type holds and refuses the next, and the guard's pattern and the guard itself read the numbers around that bound as the parser does.
- The immutability lint carries a rename out of a frozen name as a variant of the change (`Change::RenamedFromFrozen`) and not as a word in a string; the tests of it and of the comparison lint moved to files of their own, and the comparison lint's whole run is held by tests over a round's directory: the order by number, the live changelist of each kind, and the loop over both kinds.
- Tests that restated another or tested a helper of their own were deleted or made to hold what the rest do not: the three tests of the removed `rewrite_filename`, the duplicated parse tests, the table of the unlock's phases that restated the three tests of the unlock, now the one test over their helper that the design owes under its own name, and the four integration tests of the comparison lint that simulated the lint, replaced by whole runs of it. The one ignored test of the harness is the entry of its child process and says so.
- Every test the locked doc changelist names is in the tree under its name, the four compile-fail ones as documentation tests of `src/design_round/refused.rs`. The two phase tests of part 0 whose names say "today" are held in the new phases: the unlock's as one test over the helper the three tests of part 4 share, and the deprecate's rewritten in place. The design owes the one claim of the unlock under both sets of names, and the tree holds both. Two names of part 0 and part 4 are one test each, `an_unlock_in_impl_keeps_the_src_changelist_active` for the files and `an_unlock_in_impl_keeps_the_src_changelist_active_and_owes_nothing_for_it` for what is said.
- Not built: the test verb does not run the library's documentation tests, as said under part 4. The macOS and Windows calls and the musl build are held by no test, as said under part 2.
- Whole runs after these changes: the lint run through the launcher, which runs the trunk's engine and so shows nothing of this branch's lints, passes with the warnings it had; the engine of this tree run directly (`--dir mock --lint-only --strict`) passes, and fails with `undocumented-type` naming a type put in a crate's root file and named in no document, which is its control. `cargo test -p mockspace-lint-rules` whole: 669 passed, 8 ignored; doc tests 4 passed, 4 ignored; integration 3 passed. `cargo test -p mockspace --lib` whole: 2022 passed, 4 failed, 32 ignored, the four the known ones outside this round, and the `the_peers_lint_fails` test of its own binary failing as before. `cargo test -p mockspace --doc design_round`: 8 passed.

## What the round leaves

- A deletion of a locked or a deprecated changelist is not refused: the immutability lint looks up only the changelists still in the directory, so a staged deletion is never matched. `a_staged_deletion_of_a_locked_or_a_deprecated_changelist_is_refused`, in `lint-rules/src/changelist_immutability_deletion_tests.rs`, is ignored for it, and run with `--ignored` it fails on the deletion of a locked and of a deprecated changelist and holds the removal of an active changelist beside its lock.
