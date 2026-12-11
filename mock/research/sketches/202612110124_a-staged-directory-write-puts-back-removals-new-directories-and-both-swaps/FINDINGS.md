# Sketch findings: a directory write staged in directories the edit keeps passes the swaps; its record and undo hold only for the faults this sketch ran, and are withdrawn

Recorded outputs here are cut of the machine's paths: a build directory reads `target`, the cargo home reads `<cargo-home>`, a path in the repository is written from its root, and the names in flight in a failing test's tree are shown without their bytes, which hold the paths of the run's temporary directory.

**Date:** 2026-12-11
**Outcome:** WORKS for the keeping directory, the order of the renames and the fault a directory in the way is today; INCONCLUSIVE for the record and its recovery, which are withdrawn
**Unblocks:** the design of the directory backend of `mockspace-store` can say where a staged file lies when its directory is not there yet or is a file. Superseded by `202612110215_a-directory-write-without-a-record-leaves-each-file-old-or-new`, which drops the record, the undo and the recovery and runs the whole matrix of faults.

## Hypothesis

A put staged beside its target cannot be staged where the target's directory does not exist yet, or is a file the same edit removes. Staged in the deepest directory that exists and that the edit leaves a directory, with removed files renamed aside and replaced files linked aside, every step could be undone from what the disk holds, and a record written first would let the next call finish a call that died.

## What was tried, in order

1. `cargo test --offline` (`out/01_cargo_test.out`): 11 passed. The edit holds a replace of a 0755 file, a new file in a new directory, the removal of a file and of a link, a directory that becomes a file, a file that becomes a directory, and a write through a link; a clean run makes 23 steps. The tests are `every_swap_case_of_the_store_suite_passes`, a failure at each step, a kill at each step of the write followed by the next call, every step failed from the nth on, a change before the second check, a running record against a dead one, modes, and `tests/today.rs` against the store's `DirStore`.
2. `--features stage_beside_target`, `no_rollback`, `no_recovery` and `no_second_check` (`out/02` to `out/05`): each fails the tests of its step, as recorded.

## The result

- Staging in the deepest directory that exists and that the edit leaves a directory passes every swap case of the store's suite. Staging beside the target fails them.
- A directory at a put's path that holds only a file in flight passes the store's check today and fails the write after the file before it is written. As root too, this is a fault of the public surface.
- The record, undo and recovery left the tree as it was or as the edit makes it for the faults run here: one failure at a time, every step failed from one on, and kills inside the write with a clean recovery after. Those are not every fault.

## What is NOT established

- An undo that stops part way. Run in `202612110215_...` (`tests/recorded.rs`), it leaves a record that refuses every later call while the tree is already as it was. The undo decides whether a rename was made from whether its staged name is gone, which stays true once the rename is undone.
- A kill inside an undo or inside a recovery. This was not run.
- A file written between a kill and the next call by a tool that is not the store. Run in `202612110215_...`, the next call's rollback puts the old bytes over it.
- The record, the undo and the recovery are withdrawn from the design for these reasons; what this sketch shows of them holds only for the faults it ran.
- A filesystem that refuses a hard link, a filesystem that does not honour a file's lock, power loss, and links that leave the root are not run.
