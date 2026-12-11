# Sketch findings: uncommitted source, tracked and untracked, is set aside as one binary patch and taken back whole, and over a line changed since, both sides are kept

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the parking of a round's uncommitted source weighed in round `202612110755-eomj` (`--park` and `cargo mock unpark`), which that round withdrew

## Hypothesis
Git alone can hold a round's uncommitted source as one file of the round:
- `git add -A` into a temporary index and `write-tree` give a tree holding the source as it stands; `git diff --binary --full-index HEAD <tree>` writes the patch.
- `git apply -R` puts the tree back to `HEAD`.
- `git apply` (plain, or `--3way` where a line moved) brings it back.

It would be refuted if the patch lost a mode or a binary file, if the real index changed, if ignored files were taken, or if a moved line came back as one side only.

## What was tried, in order
`nutshell probe.sh` under git 2.43.0. Every case is a scratch repository under `work/` holding: `src/lib.rs` edited, `src/new.rs` untracked, `run.sh` untracked with mode 755, `blob.bin` untracked with bytes `00 01 02 ff`, and an ignored file under `target/`.

1. Park. `out/10_park.out` exits 0. `out/11_the_patch.out` holds `new file mode 100755` for `run.sh`, a `GIT binary patch` for `blob.bin`, and the edit of `lib.rs`. `out/12_tree_after_park.out`: `git status` shows only the patch file; `lib.rs` reads "two" again; the ignored file is still there. `out/13_index_untouched.out`: the index is empty before and after.
2. Taken back with `--3way` on a clean tree after the patch was committed. `out/20_take_back.out` exits 0. `out/21_tree_after_take_back.out` shows the files staged (`A`, `M`), `run.sh` at 755, and `blob.bin` with `00 01 02 ff`.
3. (2b) Taken back with a plain apply. `out/22_take_back_plain.out` exits 0. `out/23_tree_after_plain_take_back.out`: ` M lib.rs`, `?? blob.bin`, `?? run.sh`, `?? src/new.rs`, `run.sh` at 755. This is the tree as it was before the park.
4. Taken back after a commit that changed `DESIGN.md.tmpl`. `out/30_take_back_after_another_file_moved.out` reports "Applied patch to 'mock/crates/x/src/lib.rs' cleanly." and exits 0.
5. Taken back after a commit that changed the same line of `lib.rs`. `out/40_plain_apply_over_the_same_line.out`: "error: patch failed: mock/crates/x/src/lib.rs:1", exit 1. `out/41_take_back_over_the_same_line.out`: "Applied patch to 'mock/crates/x/src/lib.rs' with conflicts.", `U mock/crates/x/src/lib.rs`, exit 1. `out/42_tree.out`: `UU` on `lib.rs`, with `<<<<<<< ours`, "TWO FROM THE TRUNK", `=======`, "TWO EDITED", `>>>>>>> theirs`.
6. The check that can fail: a patch made from another tree, checked in reverse against a tree it does not match. `out/50_reverse_of_a_patch_that_does_not_match.out` exits 1.

## The result
- A binary patch made through a temporary index holds tracked edits, new files, file modes and binary files. Making it leaves the real index untouched, and it skips ignored files.
- Applied in reverse, it takes the tree back to `HEAD` for those files, and the reverse check refuses a patch that does not match the tree.
- Applied forward, a plain apply brings the tree back exactly as it was: edits unstaged, new files untracked, modes kept.
- Where a line has moved since, the plain apply refuses, and a three-way apply stages the files and keeps both sides of the conflicting line, marked `ours` and `theirs`.

## What is NOT established
- Git versions other than 2.43.0.
- A parked rename of a tracked file, a deleted tracked file, a symbolic link, and a file larger than a few bytes are not tried.
- The engine's own code for parking does not exist yet; the probe uses the git command line.
- The no-overwrite rename by hard link, which the design also rests on, is not part of this sketch.
