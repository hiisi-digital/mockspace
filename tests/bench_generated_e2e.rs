//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! End-to-end proof of the generated bench path: a nested tree with
//! no consumer driver crate, one bench, one manifest-less arm, and a
//! hooks library, driven start to finish by `mock bench run`.
//!
//! This is the claim the whole consolidation rests on ("a consumer
//! with only byte-shaped benches owns zero Rust in the driver path"),
//! so it is established by running it rather than asserted: the tool
//! generates the arm manifest and the driver crate, builds both
//! against this repository via the `[build] mockspace` path spec,
//! runs a real (tiny) measurement, and promotes each cell's run directory
//! with the hook's own artifact in it. Run twice, the second run lands
//! beside the first and replaces nothing.

use std::path::{Path, PathBuf};

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

/// The arm: the starter's hand-written export shape, no macro, so
/// the test exercises the generated manifest rather than bench-macro.
const ARM_LIB: &str = r#"
use mockspace_bench_core::{abi_hash, timed, FfiBenchCall};

fn plusone_impl(input: &u64, output: &mut u64) {
    *output = input.wrapping_add(1);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    input_ptr: *const u8,
    output_ptr: *mut u8,
    _n: usize,
) -> FfiBenchCall {
    let input = unsafe { &*(input_ptr as *const u64) };
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        run { plusone_impl(input, output); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"plusone\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    OUTPUT_SIZE
}
"#;

/// The hooks library: `after_cell` first asserts the cell's samples
/// and report are already staged (the ordering guarantee: moving the
/// hook before the writes turns this run red), then drops a marker
/// into the staged directory, and fails the `gate` bench so the
/// withheld-ledger behaviour is measured rather than documented.
const HOOKS_LIB: &str = r#"
use mockspace_bench_harness::driver::{AfterCell, CellVerdict, Hooks};

fn after_cell(cell: &AfterCell<'_>) -> CellVerdict {
    for staged in ["samples.csv", "meta.json", "report.md"] {
        assert!(
            cell.out_dir.join(&staged).is_file(),
            "after_cell fired before {staged} was staged"
        );
    }
    let marker = cell.out_dir.join("hook-marker.txt");
    std::fs::write(&marker, "after_cell ran\n").expect("marker writes");
    if cell.config.bench == "gate" {
        CellVerdict::Fail("gated: this cell must not reach the ledger".into())
    } else {
        CellVerdict::Note("marker written".into())
    }
}

pub fn hooks() -> Hooks {
    Hooks {
        after_cell: Some(after_cell),
        ..Hooks::default()
    }
}
"#;

#[test]
fn a_config_only_nested_tree_runs_end_to_end_through_the_generated_driver() {
    let repo = env!("CARGO_MANIFEST_DIR");
    let repo_toml = mockspace_manifest::toml_text::basic_string(repo);
    let root_guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = root_guard.path().to_path_buf();
    let mock_dir = root.join("mock");
    let bench_dir = mock_dir.join("benches");

    // ── the whole consumer authorship for this tree ──
    write(
        &bench_dir.join("bench.toml"),
        &format!(
            r#"
[build]
mockspace = '{{ path = {repo_toml} }}'
opt-level = 0
lto = "off"
codegen-units = 16

[timing]
passes = 1
runs_per_pass = 20
batch_size = 5
harness_runs = 1
cooldowns_ms = [0]
"#
        ),
    );
    for bench in ["hash", "gate"] {
        // The `hash` bench runs three passes, so its arm has three worker
        // processes and the interval between their medians is a real one.
        let timing = if bench == "hash" { "\n[timing]\npasses = 3\n" } else { "" };
        write(
            &bench_dir.join(bench).join("bench.toml"),
            &format!(
                r#"
title = "Plus one"
workload = "default"
arms = ["plusone"]
points = [64]
master_seed = 7
{timing}"#
            ),
        );
        write(
            &bench_dir
                .join(bench)
                .join("arms")
                .join("plusone")
                .join("src")
                .join("lib.rs"),
            &ARM_LIB.replace("OUTPUT_SIZE", "8"),
        );
    }
    write(&bench_dir.join("src").join("lib.rs"), HOOKS_LIB);

    // ── run it exactly as the command would. The gate bench's Fail
    // verdict must fail the exit code; every artifact must still be
    // on disk, which is what tells this failure apart from a run
    // that never completed. ──
    let cfg = mockspace::config::Config::from_dir(&mock_dir);
    let code = mockspace::bench::cmd(&cfg, &["run"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::FAILURE),
        "the gate bench's Fail verdict must fail the run"
    );

    // ── everything the run promised is on disk, for both benches, in one
    // run directory each ──
    for bench in ["hash", "gate"] {
        let runs = runs_of(&bench_dir, bench);
        assert_eq!(runs.len(), 1, "{bench}: one run, {runs:?}");
        for file in ["samples.csv", "meta.json", "report.md", "hook-marker.txt"] {
            assert!(
                runs[0].join(file).is_file(),
                "missing promoted artifact {file} in {}",
                runs[0].display()
            );
        }
        assert_eq!(
            mockspace_bench_harness::layout::place(
                &runs[0]
                    .join("samples.csv")
                    .strip_prefix(&bench_dir)
                    .unwrap(),
                |_| true
            ),
            mockspace_bench_harness::layout::Placement::InLayout
        );
    }
    let hash_run = runs_of(&bench_dir, "hash").remove(0);
    // the metadata records the profile that was actually passed,
    // which this tree overrides; the old hardcoded literal would
    // have recorded opt-level=3 here, and it names its run and class
    let meta = std::fs::read_to_string(hash_run.join("meta.json")).unwrap();
    assert!(
        meta.contains("opt-level=0") && meta.contains("codegen-units=16"),
        "the recorded profile must be the overridden one: {meta}"
    );
    assert!(!meta.contains("opt-level=3"), "{meta}");
    let run_id = hash_run.file_name().unwrap().to_string_lossy().into_owned();
    let class = hash_run
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(meta.contains(&format!("\"run\":\"{run_id}\"")), "{meta}");
    assert!(
        meta.contains(&format!("\"machine_class\":\"{class}\"")),
        "{meta}"
    );

    // the accepted cell carries its summary; the gated-out one does not
    let summary = hash_run.join("summary.tsv");
    assert!(
        std::fs::read_to_string(&summary)
            .unwrap()
            .contains("plusone"),
        "the summary rows carry the arm's exported name"
    );
    assert!(
        !runs_of(&bench_dir, "gate")[0].join("summary.tsv").exists(),
        "a Fail verdict withholds the cell's summary"
    );

    // the_row_the_driver_writes_is_the_arm_s_analysis: the record holds the arm's
    // numbers at `analysis.<arm>.warm` with its six keys, and the row of the
    // summary is that entry: the same median and
    // bounds, three worker processes behind them, and the least and greatest
    // worker median as the bounds, so the lower bound is not the median.
    let record: serde_json::Value = serde_json::from_str(&meta).expect("the record is JSON");
    let entry = &record["analysis"]["plusone"]["warm"];
    let mut keys: Vec<&str> = entry
        .as_object()
        .expect("analysis.plusone.warm")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["ci_hi_ns", "ci_lo_ns", "coverage", "median_ns", "workers", "workers_short"],
        "{meta}"
    );
    assert_eq!(
        entry["workers"], 3,
        "three passes, three worker processes: {meta}"
    );
    assert_eq!(entry["workers_short"], 0, "{meta}");
    assert_eq!(entry["coverage"], 0.75, "{meta}");
    let (lo, med, hi) = (
        entry["ci_lo_ns"].as_f64().unwrap(),
        entry["median_ns"].as_f64().unwrap(),
        entry["ci_hi_ns"].as_f64().unwrap(),
    );
    assert!(lo <= med && med <= hi, "{lo} <= {med} <= {hi}");
    let summary_text = std::fs::read_to_string(&summary).unwrap();
    let row: Vec<&str> = summary_text
        .lines()
        .find(|l| l.contains("\tplusone\t"))
        .expect("the arm's row")
        .split('\t')
        .collect();
    assert_eq!(
        row.len(),
        9,
        "the row keeps its nine columns: {summary_text}"
    );
    let read = |s: &str| s.parse::<f64>().expect("a number");
    assert_eq!(
        (read(row[6]), read(row[7]), read(row[8])),
        (med, lo, hi),
        "the row the driver writes is the arm's analysis: {summary_text} against {meta}"
    );
    assert!(
        record.get("analysis").is_some() && record["cpus_online"].is_u64(),
        "the keys of today stand beside the group: {meta}"
    );

    // Every key of the group of the machine is in a real run's record: two
    // readings of three keys each, the window, and the bounds and the verdict. No
    // bound is declared by default, so the verdict is `undeclared` with no check
    // and the list is the default one.
    let observed = &record["observed"];
    for side in ["start", "end"] {
        for key in ["cpu_pressure_total_us", "load_1m", "processes"] {
            assert!(
                observed[side].get(key).is_some(),
                "observed.{side}.{key}: {meta}"
            );
        }
    }
    assert!(
        observed["window_s"].as_f64().is_some_and(|w| w > 0.0),
        "{meta}"
    );
    assert!(observed.get("window_cpu_pressure").is_some(), "{meta}");
    let quiet = &record["config"]["quiet"];
    assert!(
        quiet["cpu_pressure_max"].is_null() && quiet["processes_max"].is_null(),
        "{meta}"
    );
    assert_eq!(
        quiet["processes"],
        serde_json::json!(["cargo", "rustc"]),
        "{meta}"
    );
    assert_eq!(
        record["execution"]["quiet"]["verdict"], "undeclared",
        "{meta}"
    );
    assert_eq!(
        record["execution"]["quiet"]["checks"],
        serde_json::json!([]),
        "{meta}"
    );
    #[cfg(target_os = "linux")]
    assert!(
        observed["start"]["processes"].is_u64() && observed["end"]["processes"].is_u64(),
        "the processes `/proc` lists are counted on Linux: {meta}"
    );
    assert!(
        !bench_dir.join("history").exists(),
        "no ledger is written beside the runs"
    );

    // ── a second run lands beside the first and replaces nothing ──
    let first_samples = std::fs::read(hash_run.join("samples.csv")).unwrap();
    let _ = mockspace::bench::cmd(&cfg, &["run", "hash"]);
    let runs = runs_of(&bench_dir, "hash");
    assert_eq!(
        runs.len(),
        2,
        "the re-run is a second run directory: {runs:?}"
    );
    assert_eq!(
        std::fs::read(hash_run.join("samples.csv")).unwrap(),
        first_samples,
        "the earlier run's samples stand untouched"
    );
    assert!(runs[1].join("summary.tsv").is_file(), "{:?}", runs[1]);
    let index = std::fs::read_to_string(bench_dir.join("results/INDEX.md")).unwrap();
    assert!(index.contains("2 run(s)"), "{index}");

    // an_unmet_cell_writes_its_record_and_no_row: a bench that declares no process
    // of the list may run outside the driver's own tree, on a machine where the
    // test keeps one running outside it, writes its record with the verdict
    // `unmet` and no row, its report and its record promoted, the exit status
    // success, and the index counts and links the run.
    #[cfg(target_os = "linux")]
    {
        struct Reap(std::process::Child);
        impl Drop for Reap {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        // The test's own child, named `sleep`, a sibling of the driver's tree.
        let _busy = Reap(
            std::process::Command::new("sleep")
                .arg("600")
                .spawn()
                .expect("a process to keep running"),
        );
        write(
            &bench_dir.join("busy").join("bench.toml"),
            r#"
title = "Plus one"
workload = "default"
arms = ["plusone"]
points = [64]
master_seed = 7

[quiet]
processes_max = 0
processes = ["sleep"]
"#,
        );
        write(
            &bench_dir
                .join("busy")
                .join("arms")
                .join("plusone")
                .join("src")
                .join("lib.rs"),
            &ARM_LIB.replace("OUTPUT_SIZE", "8"),
        );
        // the_exit_status_does_not_change_with_the_verdict: this run's only
        // finding is an unmet cell, and it exits as a run with none does.
        let code = mockspace::bench::cmd(&cfg, &["run", "busy"]);
        assert_eq!(
            format!("{code:?}"),
            format!("{:?}", std::process::ExitCode::SUCCESS),
            "the verdict does not change the exit status"
        );
        let busy = runs_of(&bench_dir, "busy");
        assert_eq!(busy.len(), 1, "{busy:?}");
        for file in ["samples.csv", "meta.json", "report.md", "hook-marker.txt"] {
            assert!(
                busy[0].join(file).is_file(),
                "an unmet cell still promotes {file}"
            );
        }
        assert!(
            !busy[0].join("summary.tsv").exists(),
            "an unmet cell writes no row"
        );
        let rec: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(busy[0].join("meta.json")).unwrap())
                .unwrap();
        assert_eq!(rec["execution"]["quiet"]["verdict"], "unmet", "{rec}");
        assert_eq!(
            rec["config"]["quiet"]["processes"],
            serde_json::json!(["sleep"]),
            "{rec}"
        );
        let checks = rec["execution"]["quiet"]["checks"]
            .as_array()
            .expect("checks");
        assert_eq!(checks.len(), 2, "{rec}");
        assert!(
            checks
                .iter()
                .any(|c| c["reading"] == "start" && c["value"].as_f64().is_some_and(|v| v >= 1.0)),
            "the running process was counted at the start: {rec}"
        );
        assert!(
            rec["analysis"]["plusone"]["warm"]["median_ns"].is_number(),
            "the arm's numbers stay: {rec}"
        );
        let index = std::fs::read_to_string(bench_dir.join("results/INDEX.md")).unwrap();
        let section = index
            .split("## busy/")
            .nth(1)
            .expect("the cell has a heading");
        let section = section.split("\n## ").next().unwrap();
        assert!(
            section.contains("1 run(s)"),
            "the unmet run is counted: {section}"
        );
        assert!(section.contains("report.md"), "and linked: {section}");
        assert!(
            !section.contains("Latest:"),
            "no row, so no table: {section}"
        );
    }

    // nothing wrote into the consumer's source area
    assert!(
        !bench_dir
            .join("hash")
            .join("arms")
            .join("plusone")
            .join("Cargo.toml")
            .exists(),
        "the generated arm manifest stays out of the consumer's tree"
    );
}

/// An arm writing more than the routine it resolved to allocates is refused
/// before it runs, and only that arm: a bench beside it in the same tree, and
/// a fitting arm in the same bench, still run and are promoted. The arms are
/// the same code apart from the size they declare and their name, so the
/// refusal can only be that size. Without it the wide arm would write past the
/// harness's buffer on every call, which is how a bench left out of a tree's
/// routine table crashed its worker at exit with the heap corrupted.
#[test]
fn an_arm_declaring_another_output_size_than_its_routine_is_refused() {
    let repo = env!("CARGO_MANIFEST_DIR");
    let repo_toml = mockspace_manifest::toml_text::basic_string(repo);
    let root_guard = mockspace_manifest::scratch::tempdir().unwrap();
    let root = root_guard.path().to_path_buf();
    let mock_dir = root.join("mock");
    let bench_dir = mock_dir.join("benches");

    write(
        &bench_dir.join("bench.toml"),
        &format!(
            r#"
[build]
mockspace = '{{ path = {repo_toml} }}'
opt-level = 0
lto = "off"
codegen-units = 16

[timing]
passes = 1
runs_per_pass = 20
batch_size = 5
harness_runs = 1
cooldowns_ms = [0]
"#
        ),
    );
    // The byte routine is eight bytes here, `[dispatch] out` being unset.
    for (bench, declared) in [("fits", "8"), ("wide", "32")] {
        write(
            &bench_dir.join(bench).join("bench.toml"),
            r#"
title = "Plus one"
workload = "default"
arms = ["plusone"]
points = [64]
master_seed = 7
"#,
        );
        write(
            &bench_dir
                .join(bench)
                .join("arms")
                .join("plusone")
                .join("src")
                .join("lib.rs"),
            &ARM_LIB.replace("OUTPUT_SIZE", declared),
        );
    }
    // Three more ways to be refused, one bench each: a size the arm does not
    // declare, no size export at all, and a stale hash with no size export,
    // where the hash has to be what is reported.
    let unexported = ARM_LIB.replace(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn bench_output_size(_n: usize) -> usize {\n    OUTPUT_SIZE\n}\n",
        "",
    );
    assert!(
        !unexported.contains("bench_output_size"),
        "the export was taken out"
    );
    let stale = unexported.replace("    abi_hash()\n", "    abi_hash() ^ 1\n");
    assert_ne!(stale, unexported, "the hash was changed");
    for (bench, lib) in [
        ("undeclared", ARM_LIB.replace("OUTPUT_SIZE", "0")),
        ("unexported", unexported.clone()),
        ("stale", stale),
    ] {
        write(
            &bench_dir.join(bench).join("bench.toml"),
            r#"
title = "Plus one"
workload = "default"
arms = ["plusone"]
points = [64]
master_seed = 7
"#,
        );
        write(
            &bench_dir
                .join(bench)
                .join("arms")
                .join("plusone")
                .join("src")
                .join("lib.rs"),
            &lib,
        );
    }
    // One bench holding both: the fitting arm and a wide one under its own name.
    write(
        &bench_dir.join("mixed").join("bench.toml"),
        r#"
title = "Plus one"
workload = "default"
arms = ["plusone", "wideone"]
points = [64]
master_seed = 7
"#,
    );
    for (arm, declared) in [("plusone", "8"), ("wideone", "32")] {
        write(
            &bench_dir
                .join("mixed")
                .join("arms")
                .join(arm)
                .join("src")
                .join("lib.rs"),
            &ARM_LIB
                .replace("OUTPUT_SIZE", declared)
                .replace("b\"plusone", &format!("b\"{arm}")),
        );
    }

    // `--keep-builds`: the preflight below reads the arms the run built, which a
    // run removes otherwise.
    let cfg = mockspace::config::Config::from_dir(&mock_dir);
    let code = mockspace::bench::cmd(&cfg, &["run", "--keep-builds"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::FAILURE),
        "a refused arm must fail the run"
    );
    for bench in ["fits", "mixed"] {
        let runs = runs_of(&bench_dir, bench);
        assert!(
            runs.len() == 1 && runs[0].join("samples.csv").is_file(),
            "{bench}: the arm that fits its routine still runs and is promoted: {runs:?}"
        );
    }
    assert!(
        runs_of(&bench_dir, "fits")[0].join("summary.tsv").is_file(),
        "the fitting bench carries its summary"
    );
    let mixed =
        std::fs::read_to_string(runs_of(&bench_dir, "mixed")[0].join("samples.csv")).unwrap();
    assert!(
        mixed.contains("plusone"),
        "the fitting arm was measured: {mixed}"
    );
    assert!(
        !mixed.contains("wideone"),
        "the refused arm left no sample beside it: {mixed}"
    );
    for bench in ["undeclared", "unexported", "stale"] {
        assert!(
            runs_of(&bench_dir, bench)
                .iter()
                .all(|r| !r.join("samples.csv").exists()),
            "{bench}: a refused arm is not measured"
        );
    }

    // Each refusal says why, which the run only prints. The arms are built by
    // now, so ask the preflight the driver ran, at the byte routine's 8 bytes.
    let arm = |bench: &str, arm: &str| {
        bench_dir
            .join("target")
            .join("mock-arms")
            .join(bench)
            .join(arm)
            .join("release")
            .join(format!(
                "{}{arm}{}",
                std::env::consts::DLL_PREFIX,
                std::env::consts::DLL_SUFFIX
            ))
            .display()
            .to_string()
    };
    let refusal = |bench: &str, name: &str| {
        mockspace_bench_harness::harness::preflight_variant(&arm(bench, name), 64, 8)
            .expect_err(&format!("{bench}/{name} must be refused"))
    };
    assert!(
        mockspace_bench_harness::harness::preflight_variant(&arm("fits", "plusone"), 64, 8).is_ok(),
        "the control: the fitting arm passes the same preflight"
    );
    let wide = refusal("wide", "plusone");
    assert!(
        wide.contains("writes 32 bytes") && wide.contains("allocates 8"),
        "{wide}"
    );
    let undeclared = refusal("undeclared", "plusone");
    assert!(undeclared.contains("declares no size 64"), "{undeclared}");
    let unexported = refusal("unexported", "plusone");
    assert!(
        unexported.contains("missing bench_output_size") && unexported.contains("hand-written"),
        "{unexported}"
    );
    let stale = refusal("stale", "plusone");
    assert!(stale.contains("ABI hash mismatch"), "{stale}");
    assert!(
        !stale.contains("bench_output_size"),
        "the hash is checked before the size export: {stale}"
    );
    assert!(
        runs_of(&bench_dir, "wide").is_empty(),
        "the bench whose arm declares 32 bytes against an 8-byte routine is refused, and \
         nothing of it is promoted"
    );

    // A run without the flag removes what it built. One bench that runs clean
    // succeeds, and then its arm's link under the bench tree and the driver in
    // the target cargo built it in are gone.
    let shared = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| mock_dir.join("target"));
    let driver = mockspace::bench_gen::driver_name(&bench_dir);
    let driver_files = |dir: &Path| -> Vec<String> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(&driver) || n.starts_with(&driver.replace('-', "_")))
            .collect()
    };
    assert!(
        !driver_files(&shared.join("release")).is_empty(),
        "the kept run left its driver"
    );
    let code = mockspace::bench::cmd(&cfg, &["run", "fits"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::SUCCESS),
        "a plain run of the bench that fits must succeed"
    );
    assert!(
        !bench_dir
            .join("target")
            .join("mock-arms")
            .join("fits")
            .exists(),
        "the arm's link stays after a plain run"
    );
    let left: Vec<String> = ["release", "release/deps"]
        .iter()
        .flat_map(|d| driver_files(&shared.join(d)))
        .collect();
    assert!(
        left.is_empty(),
        "the driver stays after a plain run: {left:?}"
    );

    // the refused arms still fail a run of everything, which then removes the
    // rest of what the kept run built
    let code = mockspace::bench::cmd(&cfg, &["run"]);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::FAILURE),
        "the refused arms fail a plain run of everything"
    );
    assert!(
        !bench_dir.join("target").exists(),
        "the per-arm links stay after a plain run"
    );
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;

/// Every run directory of a bench's cells, oldest first.
fn runs_of(bench_dir: &Path, bench: &str) -> Vec<PathBuf> {
    mockspace_bench_harness::layout::runs(&bench_dir.join("results"))
        .into_iter()
        .filter(|r| r.bench == bench)
        .map(|r| r.dir)
        .collect()
}
