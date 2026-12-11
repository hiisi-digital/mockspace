# Sketch findings: a write of new bytes over an executable file leaves it plain on both backends of the store

Recorded outputs here are cut of the machine's paths: a build directory reads `target`, and a path in the repository is written from its root.

**Date:** 2026-12-10
**Outcome:** FAILS WITH the file's executable mode lost on both backends, and `put_exec` not honoured on the directory backend
**Unblocks:** the design says a rewrite of known bytes must take the mode of the state written on, and that the directory backend must honour `put_exec`; a plain `put` is left as it is.

## Hypothesis

A `put` over an existing executable file, and a `put_exec` of a new file on a directory, leave the executable mode in place. The three tests assert it.

## What was tried, in order

`cargo test --offline` (`out/01_cargo_test.out`), 0 passed and 3 failed:

- `a_put_over_an_executable_file_on_the_directory_backend` printed `directory backend, put over a 0755 file, mode after: 644` and failed with "the file lost its executable bits".
- `a_put_marked_executable_on_the_directory_backend` printed `directory backend, put_exec of a new file, mode after: 644` and failed with "put_exec wrote a file that is not executable".
- `a_put_over_an_executable_file_on_the_ref_backend` printed `ref backend, put over a 100755 file, entry after: 100644 blob 77bfbb07... run.sh` and failed with "the file lost its executable mode".

## The result

- On a directory, `DirStore::apply` renames a freshly written file over the target and sets no permissions. The target's mode is lost and `put_exec` is never read there.
- On a ref, the mode of an entry comes only from the edit's executable set (`ref_ops.rs:223`), so a `put` without `put_exec` writes 100644 over a 100755 file.
- A splice-based rewrite must therefore take the mode from the state written on, or it strips scripts of their mode.

## What is NOT established

- Behaviour on a platform without a mode bit.
- A symlink target's mode on a directory write.
- Git's `core.fileMode` handling of an instance.
