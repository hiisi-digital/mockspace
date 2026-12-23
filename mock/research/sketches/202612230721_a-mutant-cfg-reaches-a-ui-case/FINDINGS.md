# A mutant cfg reaches a ui case

**Outcome:** WORKS

A cfg set for one package of a workspace, so that the package's ordinary tests and its `trybuild` cases are both built with it, and no dependency outside the workspace is built again.

`fixture/` is a workspace of two members. `probe` declares three mutants as the values of one cfg: `sum` is shown by an ordinary test, `bound` only by a `compile_fail` case, `silent` by no test. `other` is a dependency of `probe`. `wrappers/` holds, for each mutant, a wrapper script and a cargo configuration.

Run in `fixture/` with cargo 1.98.0-nightly (2026-05-26), nextest 0.9.148 and `trybuild` 1.0.128 on x86_64 Linux. Holds for that host and those versions; no other target was run, and no run gave `--target`.

## What each way does

| Way | `sum` | `bound` | `silent` | Built again |
|---|---|---|---|---|
| `RUSTFLAGS='--cfg ...'` | not run | passes, wrongly | not run | every dependency, 23 crates |
| `RUSTC_WORKSPACE_WRAPPER` alone | not run | passes, wrongly | not run | `other` and `probe` |
| the wrapper, and `[env]` of a cargo configuration | red | red | green | `other` and `probe` |

- `trybuild` starts a cargo of its own for its cases. It takes `RUSTFLAGS` out of that cargo's environment and gives it `build.rustflags` and `target.<host>.rustflags` by `--config`. So under `RUSTFLAGS` a `compile_fail` case is built without the cfg, and passes.
- Cargo joins `target.<triple>.rustflags` from `--config` with the variable `CARGO_TARGET_<TRIPLE>_RUSTFLAGS`. `trybuild` leaves that variable be, so a cfg in it reaches the cases beside the flags `trybuild` sets.
- That variable set for the outer cargo would take the place of a `build.rustflags` of the repository, since cargo reads one of the two. Set in `[env]` of a `--config` file, it reaches the processes cargo or nextest starts and not the outer cargo's own configuration. With a `build.rustflags` beside it the case still turns red.
- The outer build gets the cfg from the wrapper, which adds it to each call of the compiler for the one package. Cargo keeps what a workspace wrapper built apart by the wrapper's path, so each mutant needs a path of its own. One path for all of them was not run.
- `cargo nextest run` gives the same three results as `cargo test`, `bound` and `silent` run: exit 100 for the red one, 0 for the green one.
- An inline table is refused in `--config key=value`, so the configuration is a file.

## Commands

```sh
RUSTC_WORKSPACE_WRAPPER=$PWD/../wrappers/bound \
    cargo test -p probe --tests --no-fail-fast --config ../wrappers/bound.toml
```

The red case says `Expected test case to fail to compile, but it succeeded.`
