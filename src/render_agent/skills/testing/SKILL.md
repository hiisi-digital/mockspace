# Testing

`cargo mock test` is the test command. It runs each tree mockspace owns separately, reruns only what moved since it last passed, and records what passed in `{mock_dir}/test-history/`. A bare `cargo test` in `{mock_dir}/` reaches the members only.

## The trees

- Members of the mock workspace: under cargo-nextest where installed, else `cargo test` (`--plain` forces it and reaches doc tests).
- Tool crates under `{mock_dir}/tools/`.
- Bench crates under `{mock_dir}/benches/`: run only when their inputs moved since they last passed, or with `--benches`, `--full` or `--no-cache`. With `-p` they are left out unless `--benches` is given. `cargo mock bench test` runs them on their own.
- The generated lint crate carrying `{mock_dir}/lints/*.rs`: every verb that loads the lint pack writes it when it starts, `cargo mock test` included, and writes a copy in the same hold of its lock to `{mock_dir}/target/mockspace-lints/crate/`, which the run tests with `cargo test --locked`. A run with no lint file, or an engine started without the launcher's dependency, writes no copy and says so.

## What reruns

- A member runs when its fingerprint moved: its own files, the paths outside it its sources name as `../` literals, the same for members compiled into its tests, and the lockfile, toolchain and cargo configuration.
- Inside a member the unit is the test binary. Each `tests/<name>.rs` and `tests/<name>/main.rs` is built from its own file, the modules it declares, the files its string literals name inside the member, and the member's library and dependencies. A binary that passed at unmoved inputs is left out (`reuse`).
- Shared, and so moving every binary of the member: the library and its unit tests, the manifest, the build script, and any file under `tests/` no binary claims.
- Wide, and so rebuilt on every claimed file of the member: a binary that reads the environment (`env!`, `option_env!`, `std::env`) or `file!()`, declares a module inside a macro or an inline module, or does not parse.
- A filter after `--`, a test name or an `-E` runs but records nothing as passed whole.

## Organising tests so selection works

- One concern per integration test binary. A change to one concern then reruns one binary.
- Shared helpers are a module each binary declares: `tests/common/mod.rs` and `mod common;` in the binary. A loose file under `tests/` nobody declares is shared and moves everything.
- Name a fixture by a literal path relative to the member or the test file (`"tests/fixtures/x.toml"`). A path built from `env!`, `std::env` or `file!()` makes the binary wide.
- A read outside the member is a `../` literal, so it is fingerprinted.
- Unit tests in the library rerun with every library change; keep the slow ones in integration binaries.
- `cargo mock test-units [<member>...]` reports each member's binaries, which are wide, and the files under `tests/` no binary claims. It changes nothing.

## Heavy tests

- A test that took `[test] heavy_after_secs` (10) or longer last time is heavy. Heavy tests run `[test] heavy_threads` (1) at a time, and one that passed at its binary's current fingerprint is skipped as cached.
- Every test is killed after `[test] timeout_secs` (900). The run ends with the slowest tests.

## Mutants

- A mutant is a cfg that breaks one thing a crate promises, so a test can be seen to fail for it. Declare it in the crate's `[lints.rust]`: `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(mutant_no_carry)'] }`. The name has the word `mutant`; `values("a", "b")` makes one of each value.
- `cargo mock test --full` and `--mutants` run the member's tests once more under each and fail naming one that no test shows. A test shows it that fails under it, passes with none set and fails again. A test that does not build shows nothing.
- A `trybuild` case is built with the cfg, a proc macro's too. Write no runner of your own for them.
- A mutant behind a feature needs the feature: `[test.mutant_features]` maps the member to a list of sets.
- A line that is not `shown` names the log that says why.

## Flags

- `--full` runs every member asked for, every binary. `--no-cache` also runs cached heavy tests and left-out binaries. Run `--full --no-cache` once at the end of a piece of work and once after merging the trunk.
- `--cheap` defers every heavy test that has passed before; deferred members stay owing them.
- `-p <member>` and `--workspace` choose members as in cargo.
- `--debug=<crate,...>` builds those with symbols and runs them; `--no-debug` gives none. Members build without debug info otherwise, except a member whose tests failed last time.
- A word cargo reads goes to cargo: `cargo mock test --release`, `cargo mock test -- --nocapture`. A word only nextest reads (`--retries`, `--no-capture`, `--max-fail`, `-P`) goes to a nextest run and to no `cargo test`; a tree under plain cargo says which word it left out, and where no tree is under nextest the word is refused before anything runs.
- `--profile <name>` is cargo's profile under either runner (given to nextest as `--cargo-profile`; nextest's own is `-P` or `NEXTEST_PROFILE`). The four spellings record under one flavour. A named profile reaches a tool, lint or bench tree only where its own manifest or a cargo configuration declares it; the others run in their own test profile and say so. `--release` reaches every tree.
- Every `cargo test` the verb starts is given `--no-fail-fast` unless you gave it, so a failed binary does not stop the ones after it.
- `cargo mock bench test [<name>...]` runs `cargo test` in each bench crate a name selects, reads each run as one stream split at `Running <target>` and `Doc-tests`, and counts a binary that aborts, exits midway or ends with no `test result:` line as `aborted`; a flag that takes a value takes the next word as it.
- `cargo mock test` ends 0 when every tree passed or stands, 1 when a tree failed, 3 when there is no tree to test and 4 when it could not run (a lint pack that will not build, a maker tool that failed before any tree started, a word refused before anything started, a tree whose cargo could not be started).
- `--read-only` selects and runs as the verb does and writes no record another run selects by: no `test-history/` file, no push to a history ref, no `failed.json`, no benches record, no maker tool. What failed is listed in `<mock>/target/mockspace-check/failed.txt`. `cargo mock check` runs it for its tests row, as the engine's own executable with none of the variables a hook sets (`GIT_DIR`, `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the rest that begin `GIT_`), keeps the output in `<mock>/target/mockspace-check/tests.log`, and starts no `cargo test` of its own.
- Neither verb limits builds: `CARGO_BUILD_JOBS` or `build.jobs` reaches every cargo they start, the build of the lint library included.
- `cargo mock help test` is the full text.

## Configuration

- `[test]` in `mockspace.toml`: `heavy_after_secs`, `heavy_threads`, `timeout_secs`, `commit` (warn runs `--cheap` at commit, error also blocks, off and info run nothing), `debug`, `lean`.
- `[test.opt_level]` maps a member to an opt level (0 to 3, `"s"`, `"z"`).
- `[test.mutant_features]` maps a member to the sets of features its mutants run under, each as `--features` takes it.
- `[test.history]` keeps the history on a git ref instead of the tree.

## The history

- `{mock_dir}/test-history/<flavour>/<member>.json`, committed with the work so a fresh clone starts warm. Never hand-edited. `--features x` has its own flavour.
- A merge or a refused commit touching it: the `test-history` skill.
