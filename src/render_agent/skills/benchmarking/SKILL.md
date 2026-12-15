# Benchmarking

Any number that feeds a decision comes from `{mock_dir}/benches/`. Never hand-roll an `Instant::now()` loop.

## Workflow

1. `cargo mock bench init` once: root `bench.toml`, a `README.md`, a `sample` bench to copy.
2. `cargo mock bench add <bench> [<arm>]` (or `<bench>/<arm>`): one bench is one question, its arms the competing answers.
3. Arm code in `<bench>/arms/<arm>/src/lib.rs`, inside `timed! { run { ... } }`. Its manifest is generated; a hand-written `Cargo.toml` there takes over. Shared code: `<bench>/support/` or root `support/`, plain library crates.
4. `<bench>/bench.toml`: `title`, `workload`, `arms`, `points`, `baseline` (every delta is against it), `floor` (null-cost arm, subtracted first).
5. `cargo mock bench run [<bench>...]`: generates the driver, builds each arm and the driver with the pinned release profile in the workspace's shared target, validates, measures, writes the run, then removes the arm and driver builds it made (`--keep-builds` keeps them for a second run). `cargo mock bench list` shows what is registered.
6. Write the findings note (below) and commit it with the run.

An arm that has no path of its own for a target (a SIMD arm with no kernel there) runs the code that target does have, under the same arm name. That result is valid and wanted: on that target the approach buys nothing as the code stands. Never rename the arm, gate it off the target or drop its run for it. When the path for the target is written, the next run shows the win.

## The hooks library

The generated driver is the only runner. What your own driver would do goes in `{mock_dir}/benches/src/lib.rs`, compiled into the driver:

```rust
use mockspace_bench_harness::driver::{AfterCell, CellVerdict, Hooks};

pub fn hooks() -> Hooks {
    Hooks { routine_for: Some(routines), after_cell: Some(check), ..Hooks::default() }
}
```

- `routine_for`: a routine for a cell whose input is not plain bytes (build with `routine_table!`); `None` falls through to the byte dispatch.
- `after_cell`: after each cell's artifacts are staged; its verdict feeds the exit code.
- `on_init`: once after the manifest loads, before building; may abort.
- `after_init`: once after every cell resolves and preflight passes.

`run`, `report`, `test` and the lint `a-bench-runs-only-on-the-generated-driver` refuse any other runner: a `Cargo.toml` or `src/main.rs` at the bench root, a crate with a binary, cargo bench or example, a script (`.sh`, `.bash`, `.zsh`, `.py`, `.nu`, any shebang), `Makefile`, `justfile`, or `.cargo/config.toml` aliases or `runner`.

## Commands

- `cargo mock bench init|add <bench> [<arm>]|run [<bench>...]|list` as above.
- `report`: renders a report for a run that has none; never touches one the run wrote.
- `test`: `cargo test` in every crate under the bench tree (a bare `cargo test` at the root sees only the driver). A name narrows by path; flags after it go to cargo. Counts print with their profile.
- `cargo mock bench migrate [--machine-class <class>] [--dry-run]`: moves an older results layout into run directories.
- `cargo mock bench disasm <bench> <arm> <symbol>`: builds the arm as a run does and writes one exported function's disassembly to `results/<bench>/disasm/<machine class>/<run>/<arm>/<symbol>.txt`, tracked, never replaced. The evidence that a function compiles to what its design claims; name the symbol as `#[no_mangle]` or `#[export_name]` gives it.

## The layers

- `mockspace-bench-core`, what an arm links: `FfiBenchCall`, `timed!`, `timed_calibrated!`, `abi_hash`, `byte_routine_dispatch!`, `measure` (`Measure`, `Measures`, `Unit`, `Depends`, `Better`, `export_measures!`). An arm cdylib exports `bench_entry`, `bench_name`, `bench_abi_hash`, `bench_output_size`; `#[bench_variant]` generates them. A hand-written arm adds `extern "C" fn bench_output_size(n: usize) -> usize` or is refused. An arm whose output size differs from the resolved routine's buffer is refused; a bench missing from `routine_for` falls through to bytes at `[dispatch] out`, unnoticed if the sizes match.
- `mockspace-bench-harness`, transport: cdylib-per-arm isolation, subprocess driver, workloads, validation, analysis, history, codegen (`MatrixSpec` / `expand` / `render` / `generate`). It does not judge honesty. It records how busy the machine was around a cell's timed passes and compares that with the bounds a bench declares; the verdict is about the machine, never about an arm. A driver timing arms from a shared target dir runs from a staged build: `<dir>/release/`, `binaries.sha256`, `build.txt`; `staging::StagedBuild::of_current_exe` refuses an unstaged driver, `verify` checks digests, `link_into` (feature `stage-link`) returns a `StageLink` removed on drop.
- `mockspace-bench-matrix`: any comparison over more than one axis.

What the framework already does, never re-rolled: per-arm release, fat LTO, one codegen unit, own subprocess; a realistic workload around the call; validation over deterministic seeds before timing (a mismatch is the finding); disassembly dedup before timing, with one disassembler per run (`llvm-objdump`, the `llvm-tools` one, GNU or Apple `objdump`, `otool`, `dumpbin`, in that order), symbols spelled as the library's own object format spells them; quintiles, autocorrelation, bootstrap CIs, sign test, Benjamini-Hochberg; per-run `summary.tsv` compared only within one machine class.

## Measures

A measure is a named quantity of an arm with a unit, what it depends on and which way is better. Time, `instructions` and `cycles` are the harness's own; an arm declares more and reports one value of each per seed: an error against a reference, a count, memory, recall, a settle time in simulated seconds. Never a loop, a log or a file of your own for one.

```rust
use mockspace_bench_core::measure::{Better, Depends, Measure, Measures, Unit};

const ERROR: Measure = Measure::new("abs_error", Unit::RATIO, Depends::Seed, Better::Lower);
const SETTLE: Measure = Measure::new("settle_time", Unit::new("sim_s"), Depends::Seed, Better::Lower);
static MEASURES: Measures<2> = Measures::new([ERROR, SETTLE]);

fn report(seed: u64, input: &[u8], n: usize) -> [f64; 2] { /* one value per measure, in order */ }

mockspace_bench_core::export_measures!(MEASURES, report);
```

- A malformed name or unit, a name twice, `time`/`instructions`/`cycles`, or a report function returning another count does not build. Names are lowercase `snake_case`; a value is finite.
- `Depends::Seed`: the value is fixed by the seed, so runs on every machine pool their seeds at one commit. The harness measures the first `determinism_check_seeds` seeds twice and refuses an arm whose value moves. `Depends::Machine` (peak memory, anything timed): compared within one machine class.
- Two arms declaring one name agree on its unit, dependence and direction, or the whole cell is refused before it is timed or measured, and the run fails.
- `seeds = <count>` in `bench.toml` (default 16, zero does not parse); each run takes the first block of that many seed indices no accepted run of the commit measured. `--seed-block <k>` on `cargo mock bench run` takes block `k`: give each machine its own.
- `timed = false`: an experiment. Its arms export `bench_name`, `bench_abi_hash` and the measures, no `bench_entry`; nothing is timed, outputs are not compared, and the run writes no `samples.csv` or `summary.tsv`.
- A timed bench whose arms export measures gets the measure pass after the timed passes, in its own worker process per arm.
- Differences from `baseline` are paired by seed. Quote a measure with its run directory, its seeds and its interval; a pooled number from `results/INDEX.md` with its commit, seeds and classes. The index is in no commit: on a fresh clone or worktree, or after runs were merged or pulled, run `cargo mock bench index` before reading it.

## Hardware counters

`PerfSnapshot` has `instructions`, `cycles`, `ipc()`. `cache_misses` and `branch_misses` are unwired zeros: never report them. Only with feature `perf-counters`, Apple Silicon macOS, as root; check `setup()` returned true. `teardown()` on every exit path.

## The matrix layer

- One `bench_matrix!` block (`name`, `crate_path`, `crate_dep`, `extra_deps`, `seed`, `sweep`, `sizes`, `baseline`, `floor`, `regime` = `warm` | `cold_cycle(M)`) in a `pub mod bench` of the library, plus a short generator binary. Each `(sweep value, cell, size)` is its own cdylib and subprocess.
- Cells are real typed functions, passed as a generic parameter, never a `fn` pointer.
- The scaffold owns, never reintroduced: the anti-hoist `acc` chain, the shared sixteen-seed table, one keep-alive per iteration, the setup/iteration split (breakeven `k* = (S_b - S_a) / (I_a - I_b)`), the fidelity digest. Pick `warm` or `cold_cycle(M)` by the deployment and say which.

## Configuration

- Root `{mock_dir}/benches/bench.toml`: `[timing]`, `[dispatch]`, `[build]`, `[workload.*]`, optional `[bench.<name>]`, and membership in `[benchspace]` (`members = ["**"]` default, `exclude = []`; globs or literal dirs, a literal must exist).
- A bench's `bench.toml` has fields at top level: `title`, `workload`, `arms`, `points`, `master_seed`, `may_differ`, `required`, `threaded`, `timed`, `seeds`, `baseline`, `floor`, `delta`, and a `timing` override (`passes`, `runs_per_pass`, `batch_size`, `harness_runs`, `cooldowns_ms`, `validation_seeds`, `determinism_check_seeds`). `[sweep.<name>]` overrides both.
- Set `may_differ = false`, `required = true` unless stated otherwise. An expensive arm lowers the seed counts; zero is refused.
- What a bench needs of the machine is `[quiet]` (root) or a `quiet` override of one bench, where `timing` is overridden: `cpu_pressure_max` (percent, over the timed passes), `processes_max` (at their start and end), `processes` (default `cargo`, `rustc`); `[sweep.<name>]` overrides it too, and the levels merge key by key as `timing` does. No bound ships. A cell always runs and carries its verdict (`met`, `unmet`, `unknown`, `undeclared`). The USAGE_GUIDE section on bench runs has the rest.

## Deliverable

- Each run lands in `results/<bench>/<sweep>_n<point>/<machine class>/<run>/` (`samples.csv`, `meta.json`, `report.md`, `summary.tsv`, and where arms declare measures `measures.csv` and `measures.tsv`, hook output), run = `<UTC start>-<commit>`.
- `measures.csv` holds every value (`variant,measure,seed_index,seed,value`); `measures.tsv` one row per arm and measure (`# measures_v1`: unit, depends, better, seeds, median, 95% interval, mean, min, max); `meta.json` the group `measures` (`timed`, `harness`, `catalogue`, `seeds`, `analysis`, `dropped`). An `unmet` cell keeps its rows of measures of the seed and withholds those of the machine. `results/INDEX.md` pools each cell's measures at its newest commit, only what each run's `measures.tsv` took in; it is generated where it is read, by every run and by `cargo mock bench index`, ignored by git through `results/.gitignore` and in no commit, so a run commits its own directory and, the first time, `results/.gitignore`, and changes no shared file. A run is written once, tracked, never replaced; reruns sit beside it. Output anywhere else is refused by the lint `bench-results-live-in-the-harness-layout`.
- The recorded commit is `-dirty` only when a file the arms build from differs.
- `meta.json` holds the readings under `observed`, the bounds under `config.quiet`, the verdict under `execution.quiet`, and at `analysis.<arm>.warm` each arm's median of every warm batch, its bounds from the worker processes, `workers`, `workers_short` and `coverage`. An `unmet` cell writes no `summary.tsv`; the row keeps its nine columns. A number quoted from a run is quoted with its verdict, its `workers` and its `coverage`.
- A findings note in `{mock_dir}/research/`: what was measured, the numbers with run directory and profile, what it decides and what it does not. Quote the absolute delta, not only the ratio.

A feasibility question is a sketch (the `sketching` skill); a question with both halves splits.
