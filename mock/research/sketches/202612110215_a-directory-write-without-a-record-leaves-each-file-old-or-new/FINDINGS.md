# Sketch findings: a directory write staged whole and then renamed, with no record and no undo, leaves each file as it was or as the edit makes it after a fault at any step, and nothing a later call must finish

Recorded outputs here are cut of the machine's paths: a build directory reads `target`, the cargo home reads `<cargo-home>`, and a path in the repository is written from its root. The views a failing test prints name paths under the run's own temporary directory only by their names relative to it.

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the design of the directory backend of `mockspace-store` can drop the record, the undo and the recovery, state what a failure and a kill leave, and rest on a matrix of every single fault and every pair of faults across a call and the write run again. Supersedes `202612110124_a-staged-directory-write-puts-back-removals-new-directories-and-both-swaps`.

## Hypothesis

A write that stages every file in a directory the edit keeps, checks every guard again, and only then removes, makes and renames, with no record and no undo, leaves after a fault at any step each path as it was or as the edit makes it. A fault before the first rename changes nothing a reader sees. Nothing is left that a later call must read or finish, and the write run again, computed from the tree as it stands, gives the edit. The record of the earlier model, by contrast, can refuse every later call after an undo stops part way, and can put old bytes over a file written after a kill.

## What was tried, in order

1. `cargo test --offline -- --show-output` (`out/01_cargo_test.out`): 12 passed.
   - `a_fault_at_any_step_leaves_each_path_old_or_new_and_nothing_a_later_call_must_finish`: a failure and a kill at each of the 17 steps of an edit that holds a replace in its mode, a new file in a new directory, the removal of a file and of a link, a directory that becomes a file, a file that becomes a directory, and a write through a link. Each run is followed by a clean call on another path and by the write run again. Printed: "single faults: 17 steps, 34 paths".
   - `a_fault_in_the_write_again_after_a_fault_at_any_step`: each of those 34 followed by a failure or a kill at each of 17 steps of the write run again, then a clean call. Printed: "a fault, then a fault in the write again: 1156 paths".
   - `a_failed_rename_after_two_replaces_leaves_nothing_that_refuses_a_later_call`: `replace(a).replace(b).put(c)` with the rename of c failed gives `Io { step: "rename-in", changed: ["a", "b"] }`, leaves no name in flight, and later calls succeed.
   - `every_swap_case_of_the_store_suite_passes`, `a_put_over_a_directory_holding_a_name_the_edit_does_not_remove_is_refused_before_anything`, `a_file_changed_between_the_stage_and_the_rename_is_refused`, `nested_roots_share_no_state_and_a_guard_sees_the_other_root_s_write`, `modes_follow_one_rule`, `the_edit_lands_whole_and_leaves_nothing_in_flight`.
   - `tests/recorded.rs`, against the earlier model: `an_undo_that_stops_part_way_leaves_a_record_that_refuses_every_later_call` (steps 10 and 12 failed: the first call names `["a"]`, the recovery names `["b"]` with a and b already as they were, and three later calls are refused at "recover"); `a_later_call_puts_back_over_a_file_written_after_the_kill` (a kill at step 7, a written by hand, and the next call leaves a as "a0").
   - `tests/today.rs`, against the store's `DirStore`: a directory holding only a file in flight passes the check and fails the write after the file before it is written.
2. `--features stage_beside_target --test laws` (`out/02_with_stage_beside_target.out`): 4 passed, 5 failed with `Io { step: "stage", changed: [] }`; the edit with a file becoming a directory cannot be staged.
3. `--features write_as_it_goes --test laws` (`out/03_with_write_as_it_goes.out`): 8 passed, 1 failed: "Fail at step 5 of 17: a failure while staging changed what a reader sees".
4. `--features keep_staged_on_failure --test laws` (`out/04_with_keep_staged_on_failure.out`): 6 passed, 3 failed on names in flight left after a failure (`left: 1`, `left: 5`, "a failed write left names in flight").
5. `--features no_directory_check --test laws` (`out/05_with_no_directory_check.out`): 8 passed, 1 failed: `Err(Io { step: "rmdir", changed: ["a"] })` where `Err(Holds("c"))` was asserted.
6. `--features no_second_check --test laws` (`out/06_with_no_second_check.out`): 8 passed, 1 failed: `Ok(true)` where `Err(Moved(["a"]))` was asserted.

## The result

- Staged in keeping directories, every swap case of the store's conformance suite passes.
- With every file staged and every guard checked before the first rename, a failure while staging changes nothing a reader sees.
- A fault at any step leaves each path as it was or as the edit makes it.
- A failure names exactly the paths it changed and leaves no name in flight.
- No fault leaves anything a later call must finish: every later clean call succeeds, and the write run again gives the edit, after one fault or after two.
- A put that makes a file of a directory holding a name the edit does not remove is refused before anything is written.
- Two roots one under the other share no state, and a guarded write through one refuses a file the other changed.
- The record of the earlier model can refuse every later call after an undo stops part way, and its rollback puts old bytes over a file written after a kill.

## What is NOT established

- The model is not `DirStore`. It does not model `validate`, `check_against`, the copy kept before a write, or the merge hook.
- A kill is modelled as the call ending at a step. Power loss and durability are not modelled; nothing is synced.
- A writer outside the store between the second check and a rename is run only as the one change the seam makes before the second check.
- Links that lead outside the root, and a filesystem boundary inside the root, are not run.
- The matrix runs one edit. That every other edit behaves alike rests on each step being one of the five kinds the edit holds.
