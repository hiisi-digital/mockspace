# Sketch findings: what cargo and cargo-nextest do with a profile flag, a repeated --test and an aborted test binary, and whether two crates in two directories share a dependency's build

**Date:** 2026-12-08
**Outcome:** WORKS
**Unblocks:** the design of how `mock test` reads `--profile` under nextest, of what `mock bench test` does with a binary that aborts and with `--test`, and of the per-worktree copy of the generated lint crate.

## Hypothesis
Cargo and nextest both read `--profile` and mean different things by it; cargo stops at the first failed test binary unless told not to, and an aborted binary prints no `test result:` line; `cargo test --test` with no value is refused by cargo itself; and two crates in two directories that name one dependency at one setting compile it once in one target directory. Each would be settled by a run of the tool, and the fixture is able to fail: `runner/tests/a_aborts.rs` aborts only where `SKETCH_ABORT` is set.

## What was tried, in order
All under the repository's pinned toolchain from `mock/research/sketches/<this directory>/`, with `CARGO_TARGET_DIR=/home/user/target CARGO_INCREMENTAL=0`, offline. Outputs are `out/NN_*.out`; the versions are in `out/00_versions.out` (cargo 1.98.0-nightly, nextest 0.9.148).
- 10 control, `cargo test` with no abort: both binaries print their `test result: ok` lines, exit 0.
- 11 `SKETCH_ABORT=1 cargo test`: "running 1 test", then "error: test failed, to rerun pass `--test a_aborts`" and "process didn't exit successfully ... (signal: 6, SIGABRT: process abort signal)", exit 101. No `test result:` line for that binary, and `b_passes` is not run.
- 12 the same with `--no-fail-fast`: `b_passes` runs and prints its result line; "error: 1 target failed".
- 13 `cargo test --test` with no value: `error: "--test" takes one argument.` and the list of targets, exit 101. 14 `--test b_passes`: runs that binary. 29 `--test b_passes --test a_aborts`: both run.
- 20 control under nextest: 3 tests pass. 21 `SKETCH_ABORT=1 cargo nextest run --no-fail-fast`: `SIGABRT ... a_aborts aborts_when_asked`, "(test aborted with signal 6: SIGABRT)", the other binary passes, "3 tests run: 2 passed, 1 failed", exit 100.
- 22 `cargo nextest run --profile dev-nda`: "error: profile `dev-nda` not found (known profiles: default, default-miri)", exit 96. 26 `cargo nextest list --profile dev-nda`: the same. 33 `-P dev-nda`: the same. 34 `NEXTEST_PROFILE=dev-nda`: the same refusal, exit 96. 35: nextest's help names `--cargo-profile <NAME>` ("Build artifacts with the specified Cargo profile") and `-P, --profile <PROFILE>` ("The nextest profile to use", env NEXTEST_PROFILE).
- 23 `cargo nextest run --cargo-profile dev-nda`: builds the `dev-nda` profile and passes. 25 `nextest list --cargo-profile dev-nda`: lists. 24 `cargo test --profile dev-nda`: builds and passes.
- 27 nextest `--test b_passes --test a_aborts`: both binaries run. 28 `--test=b_passes`: that binary only.
- 30 `share/one` build: "Compiling fnv v1.0.7" then the crate. 31 `share/two`, another directory, same dependency and setting, same target directory: only "Compiling share-two", fnv not compiled again. 32 `share/three`, the control with `codegen-units = 8`: "Compiling fnv v1.0.7" again.

## The result
- `--profile` is nextest's own profile in `cargo nextest run`, `list`, and `-P`, and cargo's profile in `cargo test`; a cargo profile reaches nextest only as `--cargo-profile`. Nextest's profile is also set by `NEXTEST_PROFILE`.
- A test binary that aborts prints no `test result:` line; cargo reports it by "error: test failed ... (signal: 6, SIGABRT ...)" and exit 101, and stops before later binaries unless `--no-fail-fast` is given. Under nextest it is a named failed test and the run goes on.
- `cargo test --test` with no value is cargo's own refusal, `"--test" takes one argument.`
- A registry dependency named by crates in two directories is compiled once in a shared target directory and again only where the build setting differs.

## What is NOT established
- Other versions of cargo or nextest than those in `out/00_versions.out`.
- A git dependency or a path dependency shared across directories (the generated lint crate has both); the fixtures used a registry dependency.
- How a binary that exits with a code of its own, not a signal, appears; doc tests; the order cargo runs binaries in on other platforms.
- The probes do not time anything.
