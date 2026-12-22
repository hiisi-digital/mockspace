//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Worker-mode dispatch for the library driver: parse the worker
//! args the orchestrator passed, rebuild the routine and workload
//! from the manifest, and run the worker loop.

use std::path::Path;
use std::process::ExitCode;

use super::worker_args::{WorkerArgs, worker_args};
use super::{Cli, DriverSpec, resolve_routine};
use crate::config::BenchConfig;
use crate::harness;

/// Worker-mode dispatch: parse the worker args the orchestrator
/// passed, rebuild the routine and workload from the manifest, and
/// run the worker loop.
pub(super) fn drive_worker(spec: &DriverSpec, cli: &Cli) -> ExitCode {
    let WorkerArgs {
        dylib_path,
        bench_name,
        seed,
        cooldown_ms,
        mode,
        runs,
        batch,
        n,
        batch_k,
        max_call_us,
        threaded,
        seeds,
        measure,
    } = match worker_args(&cli.raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: worker: {e}");
            return ExitCode::FAILURE;
        },
    };

    // Rebuild the routine + workload the same way the orchestrator
    // did: the worker inherits the orchestrator's cwd, so the
    // manifest is readable at the same relative path.
    let manifest = match super::load_manifest(Path::new(".")) {
        Ok(m) => m,
        Err(e) => {
            eprintln!(
                "error: worker could not load bench.toml (cwd must be \
                 mock/benches/): {e}"
            );
            return ExitCode::FAILURE;
        },
    };
    let Some((workload_name, may_differ)) = manifest
        .bench
        .get(&bench_name)
        .map(|s| (s.workload.clone(), s.may_differ))
    else {
        eprintln!("error: worker bench `{bench_name}` not found in bench.toml");
        return ExitCode::FAILURE;
    };
    let (bench, sweep) = manifest
        .nested
        .get(&bench_name)
        .cloned()
        .unwrap_or_else(|| (bench_name.clone(), bench_name.clone()));
    let probe = BenchConfig {
        bench_name: bench_name.clone(),
        bench,
        sweep,
        workload: workload_name.clone(),
        n,
        may_differ,
        ..BenchConfig::default()
    };
    let routine = match resolve_routine(spec, &probe) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: worker routine resolution: {e}");
            return ExitCode::FAILURE;
        },
    };
    let workload = (spec.build_workload)(&workload_name, n);

    if let Some(seeds) = seeds {
        harness::run_worker_validate(&routine, &dylib_path, &seeds, n, threaded);
        return ExitCode::SUCCESS;
    }
    if let Some(m) = measure {
        let Some(range) = std::num::NonZeroU64::new(m.count)
            .and_then(|count| crate::measure::Seeds::range(seed, m.start, count))
        else {
            eprintln!(
                "error: worker: seeds from {} for {} run past the last index",
                m.start, m.count
            );
            return ExitCode::FAILURE;
        };
        crate::measure::worker::run_worker_measure(
            &routine,
            &dylib_path,
            range,
            n,
            m.check,
            threaded,
        );
        return ExitCode::SUCCESS;
    }

    harness::run_worker(
        &routine,
        &workload,
        &dylib_path,
        seed,
        cooldown_ms,
        &mode,
        runs,
        batch,
        n,
        batch_k,
        max_call_us,
        threaded,
    );
    ExitCode::SUCCESS
}
