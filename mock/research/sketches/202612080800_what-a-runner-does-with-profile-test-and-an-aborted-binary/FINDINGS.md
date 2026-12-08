# Sketch findings: what cargo and cargo-nextest do with a profile flag, a repeated --test and an aborted test binary, and whether two crates in two directories share a dependency's build

Outputs under `out/` are cut to the part inside the repository, and to `target` for the target directory; no path of the machine that ran them is kept.

**Date:** 2026-12-08
**Outcome:** WORKS
**Unblocks:** the design of how `mock test` reads `--profile` under nextest, of what `mock bench test` does with a binary that aborts and with `--test`, and of the per-worktree copy of the generated lint crate.

## Hypothesis
Cargo and nextest both read `--profile` and mean different things by it; cargo stops at the first failed test binary unless told not to, and an aborted binary prints no `test result:` line; `cargo test --test` with no value is refused by cargo itself; and two crates in two directories that name one dependency at one setting compile it once in one target directory. Each would be settled by a run of the tool, and the fixture is able to fail: `runner/tests/a_aborts.rs` aborts only where `SKETCH_ABORT` is set.

## What was tried, in order
All under the repository's pinned toolchain from `mock/research/sketches/<this directory>/`, with `CARGO_TARGET_DIR` set to a directory outside the repository and `CARGO_INCREMENTAL=0`, offline. Outputs are `out/NN_*.out`; the versions are in `out/00_versions.out` (cargo 1.98.0-nightly, nextest 0.9.148).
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

## Second round: how a binary that does not finish shows on each stream
The fixture is `shapes/`: `c_three` has three tests, the second of which aborts the process where `SKETCH_SHAPE=abort` and the third of which runs for a second and a half; `d_exits` ends the process with the code in `SKETCH_EXIT`; `e_noharness` is a target with `harness = false` that aborts where `SKETCH_SHAPE=abort-noharness`. `probe_abort_shapes.sh` writes each probe's standard output and standard error apart, as `mock bench test` captures them, except 56 and 57, which put both on one pipe.
- 40 `cargo test --no-fail-fast --test c_three` with the abort. Standard output: `running 3 tests` and `test one_first_passes ... ok`, and nothing after it. Standard error: the `Running tests/c_three.rs` line, `error: test failed, to rerun pass`, `process didn't exit successfully: <binary> (signal: 6, SIGABRT: process abort signal)`, `error: 1 target failed`. Exit 101. Three announced, one reported, the other two neither ok nor FAILED. 41 is the control: three `ok` lines and a `test result: ok. 3 passed` line.
- 42 a test ends the process with `exit(0)`: standard output is `running 1 test` and nothing else; standard error holds only the `Running` line; exit 0. Cargo calls it a success and says nothing. The only trace is a `running N tests` line with fewer result lines than N and no `test result:` line.
- 43 `exit(3)`: standard output the same; standard error `process didn't exit successfully: <binary> (exit status: 3)` and `note: test exited abnormally`; exit 101.
- 44 and 45 the `harness = false` target: standard output is the target's own text and has no `running N tests` line and no `test result:` line, passing or not. When it aborts, standard error names the binary and the signal, exit 101; when it passes there is nothing to tell it from a target that never ran but the `Running` line on standard error.
- 56 and 57 the same targets, every target at once, on one pipe: the order they were written is kept. A `Running <target>` line comes before its binary's output; a failed binary's `error: test failed` and its `Caused by: process didn't exit successfully: <binary> (<how it ended>)` come after that output and before the next `Running` or `Doc-tests` line; a `harness = false` target is a `Running` line, its own text and no `running N tests` group. With the streams apart, the k-th `running N tests` group on standard output is not the k-th `Running` line on standard error as soon as one target has no harness (compare 40 and 44 with 56 and 57).
- 46 and 47 libtest's own events, `-- -Z unstable-options --format json`: with the abort, standard output is `suite started` with `test_count` 3, a `test started` event for each of the three, `test ok` for the first, and no end event for the suite; standard error as in 40. The control ends in a `suite ok` event. It takes `-Z unstable-options`, which the pinned nightly accepts; it names the tests started and not finished (two here, since the third was still running), not which one aborted; a `harness = false` target prints no events.
- 50 under nextest, each test in a process of its own: `SIGABRT` is named for `two_middle_aborts_when_asked`, the other two pass, `3 tests run: 2 passed, 1 failed`, exit 100. 51 `exit(0)` is a pass, 52 `exit(3)` is `FAIL` with `test failed with exit code 3`, exit 100.
- 53 and 54 nextest cannot list a `harness = false` target: `creating test list failed` and exit 104, for the control that passes as well as for the one that aborts. Under nextest such a target is not a failed binary but a run that does not start.
- 55 `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 cargo nextest run --message-format libtest-json`: events named `<crate>::<binary>$<test>`, `failed` for the aborted test, and a closing `suite` event of `failed`, 2 passed, 1 failed.
- 48 and 49 `--no-fail-fast` given twice: cargo refuses with `the argument '--no-fail-fast' cannot be used multiple times`, exit 1; nextest refuses with a usage message, exit 2.

## Third round: dependency sharing of a git and of a path dependency
`probe_dependency_sharing.sh` makes everything under a scratch directory (a local git repository for the dependency, a path dependency, consumer crates, its own cargo home and target directory) and removes it.
- 60 and 61 a git dependency on a branch, named by crates in two directories, one target directory: the second directory compiles its own crate and not the dependency again.
- 62 the dependency's branch moves on; a copy of the first crate that carries the first one's `Cargo.lock` compiles its own crate only, since the lock keeps the first commit. 63 the same copy with no lock resolves the branch afresh and compiles the dependency again at the new commit.
- 64 and 65 a path dependency named by crates in two directories: compiled once.

## What is NOT established
- Other versions of cargo or nextest than those in `out/00_versions.out`.
- A git dependency reached through a `[patch]` table that names a path, which is how the generated lint crate reaches the lint-rules crate under an `--engine <path>` run; the probes use a plain git dependency and a plain path dependency.
- Doc tests under either runner; the order cargo runs binaries in on other platforms.
- Whether cargo holds its build-directory lock while a test binary runs. Establishing it needs two cargo processes at once, which this sketch does not start.
- The probes do not time anything.
