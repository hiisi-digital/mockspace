# Sketch findings: a directory write that stages every file and renames last leaves every file as it was when a later one fails

Recorded outputs here are cut of the machine's paths: a build directory reads `target`, a path in the repository is written from its root, and the temporary directory of a run reads `<tmp>`.

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** the design of the directory backend of `mockspace-store` can say that a failed edit of puts of plain files into directories that exist changes no file; today's behaviour is recorded. For removals, new directories, the swaps and a killed write, it is superseded by `202612110124_a-staged-directory-write-puts-back-removals-new-directories-and-both-swaps`.

## Hypothesis

A directory write is a series of renames after every file is already written beside its target. A failure while writing leaves only temporary files, which are removed. A failure of a rename can be undone from the bytes read before. Without staging, a later failure leaves earlier files written. The tests that hold this fail where staging or the rollback is left out.

## What was tried, in order

1. `cargo test --offline` (`out/01_cargo_test.out`): 4 passed.
   - `the_store_today_leaves_the_earlier_files_written_when_a_later_one_fails`: `DirStore::apply` with files a, b and a third that is a link into a directory that is not there fails with `writing '<tmp>/.../missing/deeper/.mockspace-store-tmp-N-2': No such file or directory`, and a and b hold their new bytes.
   - `a_staged_write_leaves_every_file_as_it_was_when_a_later_one_cannot_be_written`: same fixture, `writing '<tmp>/.../missing/deeper/.sketch-tmp-N-2': No such file or directory`, a and b hold their old bytes, no temporary file is left.
   - `a_staged_write_puts_back_what_the_renames_before_a_failed_one_had_changed`: the third file is a link to a directory, so its rename fails with `renaming into '<tmp>/.../dir': Is a directory (os error 21)`; a and b are put back, `dir/x` is intact, no temporary file is left.
   - `a_staged_write_that_can_be_made_writes_every_file_and_leaves_nothing_beside_them`.
2. `--features write_in_place` (`out/02_with_write_in_place.out`), writing the targets directly: 2 passed, 2 failed (`left: "a1"`, `right: "a0"` in both failing tests).
3. `--features skip_rollback` (`out/03_with_skip_rollback.out`): 3 passed, 1 failed, the rollback test (`left: "a1"`, `right: "a0"`).

## The result

For an edit of puts of plain files into directories that exist, staging and then renaming puts the two failure paths of a directory write under the rule that a failed edit changes no file. The fault of the third file in step 1's staging test is one the store's `DirStore` also meets. The fault of the rename test is not: through the store, a put over a link to a directory that holds files is refused by `check_against` as invalid before anything is written, so this fault reaches only the sketch's own write. The sketch's write has no hook, no guard and no mode handling.

## What is NOT established

- The sketch writes each file beside the target it resolves to through links, the way `DirStore` does, but it is not `DirStore`.
- Removals, puts into a directory that is not there yet, a file that becomes a directory and a directory that becomes a file are not run. Staged beside its target, a put under a file the edit removes cannot be staged at all; see the superseding sketch.
- The putback is from bytes the call holds, which a removal does not hold; see the superseding sketch.
- A rename that fails while the rollback also fails is not tested.
- A concurrent writer between the staging and the renames is not tested.
- A kill between two renames, and durability, are not tested.
