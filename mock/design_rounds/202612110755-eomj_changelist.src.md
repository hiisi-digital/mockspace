# Source changelist: a round's design is withdrawn and written again any number of times, and every changelist it set aside stays frozen in it

**Date:** 2026-12-11
**Doc changelist:** `202612110755-eomj_changelist.doc.lock.md`

The doc changelist's parts 0 to 6 are built in this half in that order, each part its own commits, each green alone and pushed before the next begins. A section below is written when its part lands and says of the tree only what is true of it at that commit. Part 0 has landed; parts 1 to 6 have not.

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
