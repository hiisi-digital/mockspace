# Findings: a peer rewriting the lint crate, and an ended binary on one pipe

**Date:** 2026-12-08
**Outcome:** WORKS (the fault is shown with the installed launcher; the shapes and flag behaviours are recorded as seen)

All outputs are in `out/`, with no path of the machine running them. The scripts are `probe_peer_fault.sh`, `probe_one_pipe.sh` and `probe_flags.sh`, over `fixture/` and the first sketch's `shapes/`.

## (a) The peer fault, with the installed launcher over a scratch fixture

The fixture is a repo with a mock directory, one member whose test waits on a file, and a lint file with one test. A second worktree of it has a lint file with a failing test.

- 01: a lint run in the first worktree builds the lint crate in the key directory shared by both. The key directory's owner is the first worktree and its `src/lib.rs` names the first's lint file. The worktree's own target holds the pointer `shared-dir` and `duplicate-tools`.
- 02: a lint run in the second worktree rewrites the same key directory: its owner and its `src/lib.rs` now name the second's lint file. The pointer of the first worktree is unchanged.
- 03: a test run in the first worktree after both lint runs passes. A test run is itself a writer: its load rewrites the key directory to the first worktree's files before the lints tree runs. So the two sequential runs do not show the fault.
- 04: the control, a test run held open on the member test with nothing written meanwhile, passes.
- 05: the test run is held open on the member test, and meanwhile a lint run of the second worktree ends. The held run then tests the lints tree of the shared crate, which names the second worktree's failing lint file: the lints test FAILED, and the run prints that another worktree rewrote the lint crate while its tests ran, so the result is not of this worktree's lints. The run exits 1, "2 of 2 tree(s) failed". The test run holds no lock while the lints tree runs, so the second worktree's lint run was not kept waiting.

Reading: every verb that loads the lints writes the key directory, so a test run reading it in place can run a peer's lints, and the rewrite check after the run only reports it. A copy written in the hold, in the worktree, is what keeps the peer's write out.

## (b) The shapes of an ended bench binary on one pipe

Over the first sketch's `shapes/` fixture (three tests in one binary, a binary that exits with a code, a binary with no harness), with `cargo test --no-fail-fast` and both streams on one pipe:

- 70: one of three tests aborts: the pipe shows `running 3 tests`, the first test's `ok`, then cargo's `error: test failed` and `process didn't exit successfully ... (signal: 6, SIGABRT)`. No result line and no line for the other two. Exit 101.
- 71: three pass: three `ok` lines and `test result: ok. 3 passed`. Exit 0.
- 72: the binary exits with code 0 part way: `running 1 test` and nothing after it, no result line, no error. Exit 0.
- 73: the binary exits with code 3: `running 1 test`, then `process didn't exit successfully ... (exit status: 3)` and `note: test exited abnormally`. Exit 101.
- 74, 75: no harness: the pipe holds only the binary's own text (`e_noharness main ran`), no `running N tests` line. Passing, exit 0; aborting, the abort lines follow the text, exit 101. A no-harness binary is told by the absence of a `running` line and a result line, by text alone.
- 76 to 79: the same four shapes with every target run: cargo goes on to the later targets after a failed one under `--no-fail-fast`, and ends with `error: 1 target failed:` and the target's name. An ended binary leaves the same two-line shape in the middle of the stream, between the `Running` line of its target and the next target's. A binary exiting with code 0 part way (77) leaves a `running 1 test` line with no result and exit 0 overall.

## (c) Help, optional values, attached short forms, stop-at-failure words

- 80 to 83: `cargo test --help` shows six flags with an optional value in brackets: `-p/--package`, `--bin`, `--example`, `--test`, `--bench`, `--target`. Neither `cargo nextest run --help` nor `cargo nextest list --help` shows any.
- 84, 85: a bare `--test` is refused by cargo even before a flag: `"--test" takes one argument.` and a list of the available test targets, exit 101. The same when the next word is a flag (`--test --no-fail-fast`).
- 86, 87: `--test c_three` and `--test=c_three` both work.
- 88, 89, 92: attached short forms work in cargo: `-j2`, `-pshapes-fixture`, `-j=2`.
- 90, 91: the same attached forms work in nextest (`-pshapes-fixture`, `-j2`), with `--test` given twice.
- 91b: nextest with the target that has no harness cannot list it: `creating test list failed ... line "e_noharness main ran" did not end with the string ": test" or ": benchmark"`, exit 104. A no-harness target cannot be run by the second runner.
- 93 to 98: nextest's stop-at-failure words: `--no-fail-fast` runs all four tests (3 passed, 1 failed, exit 100); `--fail-fast` and `--max-fail 1` print "Cancelling due to test failure: 1 test still running" and the still running test is waited for and passes: also 3 passed, 1 failed, exit 100; given together, the later of `--no-fail-fast` and `--fail-fast` wins in both orders (96: the later `--fail-fast` cancels; 97: the later `--no-fail-fast` does not); `--no-fail-fast` with `--max-fail` is refused by nextest: `the argument '--no-fail-fast' cannot be used with '--max-fail <N[:MODE]>'`, exit 2.
- 99: `cargo test --fail-fast` is refused (`unexpected argument '--fail-fast'`, tip `--no-fail-fast`), exit 1.

`-j` has two meanings in the two tools' help (jobs for the build in cargo; test threads in nextest).
