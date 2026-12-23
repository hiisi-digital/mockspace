# The ui cases of one crate under its own mutant

**Outcome:** WORKS

A cfg set for one crate and no other, in the crate's own build and in the build its `trybuild` cases are made with, a proc macro among the crates. This corrects `202612230721_a-mutant-cfg-reaches-a-ui-case`, which set the cfg in `trybuild`'s build by the target's rustflags: they reach every crate of that build but a proc macro.

`fixture/` is a workspace whose lint table declares two mutants. `shared` is named by `other`, where it takes a bound away, and by `probe`, where no test sees what it changes. `open` takes the refusal out of `pm`, a proc macro. Each of `probe` and `pm` has one `compile_fail` case.

`run.sh <directory>` makes a copy there and runs it. With cargo 1.98.0-nightly (2026-05-26), nextest 0.9.148 and `trybuild` 1.0.128 on x86_64 Linux it says:

| Mutant | Set in the ui build by | The ui case | It should be |
|---|---|---|---|
| `shared` in `probe` | rustflags in `[env]` | red | green, since no test of `probe` sees its own change |
| `open` in `pm` | rustflags in `[env]` | green | red |
| `open` in `pm` | `RUSTC_WRAPPER` in `[env]`, over an earlier build | green | red |
| `open` in `pm` | the same, `target/tests` removed first | red | red |
| `shared` in `probe` | the same, `target/tests` removed first | green | green |
| `open` in `pm` | the same, where a configuration sets `build.build-dir` | green | red |
| `open` in `pm` | the same, and `CARGO_BUILD_BUILD_DIR` in `[env]` at a new directory | red | red |

- `trybuild` hands its cargo `--target`, and cargo then gives no rustflags to a proc macro or a build script. Rustflags reach every other crate of the build, so another member that names the same cfg changes too.
- `RUSTC_WRAPPER` calls the script for each crate, which adds the cfg by the package's name. Cargo keeps nothing apart by that variable, so what an earlier run built is taken for fresh.
- Removing `trybuild`'s directory is not enough. Where a configuration sets `build.build-dir`, what is built between is kept there. A directory of its own for each run ends that, wherever the configuration points, and it leaves nothing of one mutant for the next.
- The outer build is made with `RUSTC_WORKSPACE_WRAPPER` as before, whose path cargo does keep apart.
- nextest gives the same last line as `cargo test`.

Holds for that host and those versions. No run gave `--target`, no repository had rustflags of its own, and no compiler cache was in use.
