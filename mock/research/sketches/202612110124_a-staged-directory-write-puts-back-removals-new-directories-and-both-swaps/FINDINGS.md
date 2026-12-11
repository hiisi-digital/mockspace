# Sketch findings: a directory write planned whole, staged in directories the edit keeps, recorded and then renamed, puts back removals, new directories and both swaps, and the next call finishes a write that was killed

Recorded outputs here are cut of the machine's paths: a build directory reads `target`, the cargo home reads `<cargo-home>`, a path in the repository is written from its root, and the names in flight in a failing test's tree are shown without their bytes, which hold the paths of the run's temporary directory.

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the design of the directory backend of `mockspace-store` can say where a staged file lies when its directory is not there yet or is a file, what a failed step puts back and from which bytes, and what finds a write that was killed; it names a fault the backend meets through its public surface, as root too. Supersedes `202612101602_a-directory-write-staged-leaves-nothing-when-a-later-file-fails` for removals, new directories and the swaps.

## Hypothesis

A put staged beside its target cannot be staged where the target's directory does not exist yet or is a file the same edit removes, so the swaps of the store's conformance suite would fail in staging. Staged instead in the deepest directory that exists and that the edit leaves a directory, with removed files renamed aside there and replaced files hard linked aside, every step of the write can be undone from what the disk holds, and a record written first lets the next call finish a call that died. Each of these fails its test where it is left out.

## What was tried, in order

1. `cargo test --offline` (`out/01_cargo_test.out`): 11 passed. The model's edit holds a replace of a 0755 file, a new file in a new directory, the removal of a file and of a link, a directory that becomes a file, a file that becomes a directory, and a write through a link; a clean run of it makes 23 steps.
   - `every_swap_case_of_the_store_suite_passes`: the sequence of `tests/conformance.rs:31-166` of the store, refusals left out, on the model.
   - `a_failure_at_any_step_leaves_the_tree_as_it_was`: each of the 23 steps failed in turn; the tree, every name in flight included, is as it was, or as the edit makes it for a fault after the renames.
   - `a_kill_at_any_step_is_finished_by_the_next_call_one_way_or_the_other`: each step ended as a kill would; after the next call the tree is as it was or as the edit makes it, and both happen.
   - `an_undo_that_also_fails_names_what_it_left_and_a_later_call_puts_it_back`: every step from the nth on failed, the undo's included; the error names what it left, and a later recovery leaves the tree as it was.
   - `a_file_changed_between_the_stage_and_the_rename_is_refused`, `a_running_call_s_record_is_left_alone_and_a_dead_one_s_is_cleared`, `modes_follow_one_rule`, `the_edit_lands_whole_and_leaves_nothing_in_flight`.
   - `tests/today.rs`, against the store's own `DirStore`: `a_directory_holding_only_a_file_in_flight_fails_a_put_after_the_check_today` (the listing does not show the directory, `check_against` lets the put through, the write fails with `StoreError::Io` and the file before it stays written); `the_same_fault_under_the_design_leaves_the_tree_as_it_was` (the model fails at `rmdir` and puts the file back); `a_link_to_a_directory_holding_files_is_refused_before_anything_today` (`InvalidPath`, "it is a directory holding files", nothing written).
2. `--features stage_beside_target` (`out/02_with_stage_beside_target.out`), staging beside the target and making its directory as the earlier sketch did: 2 passed, 6 failed, each with `Io { step: "stage", not_put_back: [] }`, `every_swap_case_of_the_store_suite_passes` among them. The panic line names the test's helper closure (`tests/staged.rs:165:49`), not the call, so the output does not say which swap failed first.
3. `--features no_rollback` (`out/03_with_no_rollback.out`): 6 passed, 2 failed: `a_failure_at_any_step_leaves_the_tree_as_it_was` ("step 10 of 23 failed and the tree is not as it was", the names in flight left) and `an_undo_that_also_fails_names_what_it_left_and_a_later_call_puts_it_back` ("assertion failed: named > 0").
4. `--features no_recovery` (`out/04_with_no_recovery.out`): 5 passed, 3 failed: the kill test ("step 1 of 23: the tree is neither as it was nor as the edit makes it"), the running-and-dead record test ("a dead call's files were left"), and the double-failure test ("step 11 of 23: named [\"d\"]").
5. `--features no_second_check` (`out/05_with_no_second_check.out`): 7 passed, 1 failed, `a_file_changed_between_the_stage_and_the_rename_is_refused` (`Ok(true)`).

## The result

- Staging in the deepest directory that exists and that the edit leaves a directory passes every swap of the store's suite. Staging beside the target fails them.
- Undoing from files kept on the disk, a removed file or link renamed aside and a replaced file hard linked aside, gives back the tree exactly at every failed step: bytes, permission bits and a link's target. This is not done from bytes held in memory.
- A record written first, held under a lock of its file and marked committing and done, lets the next call tell a dead call from a running one. The next call then finishes the dead one to the tree as it was or as the edit makes it.
- The rule of modes (executable adds the bit where a class reads, plain clears it, the rest stays, the third mode keeps all) gives 0640 for a plain put over 0750, 0755 for a replace over 0755, and 0644 for a plain put of the same bytes over 0755.
- The store's directory backend meets a failure after its check through the public surface today, as any user: a directory at a put's path holding only a file in flight.

## What is NOT established

- The model is not `DirStore`. It does not model `validate`, `check_against`, the copy kept before a write, or the merge hook, and it has one guard check of whole bytes.
- A filesystem that refuses a hard link, and the copy aside the design falls back to, are not run.
- A filesystem that does not honour a file's lock is not run.
- Nothing is synced. A power loss is not modelled; a kill is modelled as the call ending at a step with its lock released.
- A writer outside the store between the second check and a rename is not run beyond the one change the seam makes before the second check.
- Links that lead outside the root, and a filesystem boundary inside the root, are not run.
