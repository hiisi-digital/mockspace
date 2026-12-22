//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The measure pass: one worker process per arm reports every declared measure
//! at every seed of the run's range, and the orchestrator reads them back.
//!
//! A worker prints, on stdout:
//!
//! ```text
//! MDECL\t<name>\t<unit>\t<depends>\t<better>           once per declared measure
//! MVAL\t<arm>\t<index>\t<seed>\t<value>...             once per seed, a value per measure
//! MFAIL\t<reason>                                      once, instead of the rest, on a refusal
//! ```
//!
//! Before it prints a seed's values it checks them: every value finite, and for
//! the first `check` seeds of the range, each measure declared to depend only on
//! the seed measured a second time to the same bits. A failed check refuses the
//! arm: a value that is not a number, or one that moves under a declaration
//! saying it cannot, would be pooled across machines as if it were the
//! quantity.

use std::process::Command;

use super::{Catalogue, Decl, Depends, Row, Seeds};
use crate::core::measure::{Measure, MeasureFn, MeasuresFn};
use crate::core::{AbiHashFn, BenchNameFn, abi_hash};
use crate::spec::RoutineSpec;

/// Whether the arm at `dylib_path` exports measures. Loads it and looks for
/// both exports; a load that fails answers `false`, which the preflight has
/// already refused with its reason.
#[must_use]
pub fn exports_measures(dylib_path: &str) -> bool {
    // SAFETY: loading an arm runs its initialisers, as every path that times or
    // measures one does; only the presence of two symbols is read.
    let Ok(lib) = (unsafe { libloading::Library::new(dylib_path) }) else {
        return false;
    };
    // SAFETY: the symbols are looked up and not called.
    unsafe {
        lib.get::<MeasuresFn>(b"bench_measures").is_ok()
            && lib.get::<MeasureFn>(b"bench_measure").is_ok()
    }
}

/// An arm loaded for measuring: its name, its checked declarations and its
/// report function. The library is leaked so the pointers stay valid for the
/// worker's life.
struct Loaded {
    name:    String,
    decls:   Vec<Measure>,
    measure: MeasureFn,
}

/// # Safety
///
/// `dylib_path` is an arm built against this `mockspace-bench-core`; the hash
/// check confirms the layout before any declaration is read.
unsafe fn load(dylib_path: &str) -> Result<(libloading::Library, Loaded), String> {
    // SAFETY: the caller's contract.
    let lib = unsafe { libloading::Library::new(dylib_path) }
        .map_err(|e| format!("dlopen failed: {e}"))?;
    // SAFETY: each symbol is read at the type `bench-core` declares it at.
    let (hash, name_fn, list_fn, measure) = unsafe {
        let hash: AbiHashFn = *lib
            .get::<AbiHashFn>(b"bench_abi_hash")
            .map_err(|e| format!("missing bench_abi_hash symbol: {e}"))?;
        let name_fn: BenchNameFn = *lib
            .get::<BenchNameFn>(b"bench_name")
            .map_err(|e| format!("missing bench_name symbol: {e}"))?;
        let list_fn: MeasuresFn = *lib.get::<MeasuresFn>(b"bench_measures").map_err(|e| {
            format!("missing bench_measures symbol: {e}; an arm reporting measures uses export_measures!")
        })?;
        let measure: MeasureFn = *lib.get::<MeasureFn>(b"bench_measure").map_err(|e| {
            format!(
                "missing bench_measure symbol: {e}; an arm reporting measures uses export_measures!"
            )
        })?;
        (hash, name_fn, list_fn, measure)
    };
    let (found, expected) = (hash(), abi_hash());
    if found != expected {
        return Err(format!(
            "ABI hash mismatch: arm has {found:#x}, harness expects {expected:#x}. Rebuild the arm \
             against the current mockspace-bench-core."
        ));
    }
    // SAFETY: `bench_name` returns a NUL-terminated static string.
    let name = unsafe { crate::harness::variant_name(name_fn) };
    let list = list_fn();
    let (ptr, len) = (list.ptr, list.len);
    if ptr.is_null() || len == 0 {
        return Err("bench_measures declares no measure".into());
    }
    // SAFETY: the export hands its static list's pointer and length.
    let raw = unsafe { std::slice::from_raw_parts(ptr, len) };
    let mut decls = Vec::with_capacity(len);
    for (i, m) in raw.iter().enumerate() {
        // SAFETY: the texts point into the arm, which stays loaded.
        let checked = unsafe { Measure::read(m) }.ok_or_else(|| {
            format!("measure {i} of bench_measures is malformed: a bad name, unit or code")
        })?;
        decls.push(checked);
    }
    let mut cat = Catalogue::default();
    cat.add(&name, &decls.iter().map(Decl::of).collect::<Vec<_>>())?;
    Ok((lib, Loaded {
        name,
        decls,
        measure,
    }))
}

/// Load an arm in this process, run the checks the measure worker runs on load,
/// and unload it, answering its name and its declarations. The report function
/// is never called.
pub fn preflight_measures(dylib_path: &str) -> Result<(String, Vec<Decl>), String> {
    // SAFETY: loading an arm runs its initialisers, as measuring it does; only
    // its hash, its name and its declarations are read.
    let (lib, arm) = unsafe { load(dylib_path) }?;
    let decls = arm.decls.iter().map(Decl::of).collect();
    drop(lib);
    Ok((arm.name, decls))
}

/// Run as a measure worker: load the arm, print its declarations, then its
/// values at every seed of `seeds`, the first `check` of them measured twice.
/// Prints `MFAIL` and stops on the first refusal.
pub fn run_worker_measure(
    routine: &RoutineSpec,
    dylib_path: &str,
    seeds: Seeds,
    n: usize,
    check: usize,
    threaded: bool,
) {
    if !threaded {
        crate::core::counter::pin_to_perf_cores();
    }
    // SAFETY: the arm was built by the same run against this bench-core.
    let arm = match unsafe { load(dylib_path) } {
        Ok((lib, a)) => {
            // The report function points into the arm for the rest of the worker.
            std::mem::forget(lib);
            a
        },
        Err(e) => {
            println!("MFAIL\t{e}");
            return;
        },
    };
    for d in &arm.decls {
        println!(
            "MDECL\t{}\t{}\t{}\t{}",
            d.name(),
            d.unit(),
            d.depends().word(),
            d.better().word()
        );
    }
    let k = arm.decls.len();
    let call = |seed: u64| -> Vec<f64> {
        let input = (routine.bridge.input_builder)(seed);
        let mut values = vec![f64::NAN; k];
        // SAFETY: `input` is readable for its length and `values` holds one slot
        // per declared measure, as the export requires.
        unsafe { (arm.measure)(seed, input.as_ptr(), input.len(), n, values.as_mut_ptr()) };
        values
    };
    for (pos, (index, seed)) in seeds.iter().enumerate() {
        let values = call(seed);
        if let Some(j) = values.iter().position(|v| !v.is_finite()) {
            println!(
                "MFAIL\t`{}` reported {} for `{}` at seed index {index}; a measure's value is a finite number",
                arm.name,
                values[j],
                arm.decls[j].name()
            );
            return;
        }
        if pos < check {
            let again = call(seed);
            for (j, d) in arm.decls.iter().enumerate() {
                if d.depends() == Depends::Seed && again[j].to_bits() != values[j].to_bits() {
                    println!(
                        "MFAIL\t`{}` measured `{}` at seed index {index} as {} and then {}: a measure \
                         declared to depend only on the seed gives the same value every time",
                        arm.name,
                        d.name(),
                        values[j],
                        again[j]
                    );
                    return;
                }
            }
        }
        let cols: Vec<String> = values.iter().map(f64::to_string).collect();
        println!("MVAL\t{}\t{index}\t{seed}\t{}", arm.name, cols.join("\t"));
    }
}

/// What one worker reported, read from its stdout.
#[derive(Debug, PartialEq)]
pub(crate) struct Report {
    pub(crate) arm:   String,
    pub(crate) decls: Vec<Decl>,
    pub(crate) rows:  Vec<Row>,
}

/// Read a measure worker's stdout. A refusal, a line that does not read, a
/// value count that is not the declared count, or a seed of the range left out
/// is an error, which drops the arm.
pub(crate) fn read_report(stdout: &str, seeds: Seeds) -> Result<Report, String> {
    let mut decls = Vec::new();
    let mut rows = Vec::new();
    let mut indices = std::collections::BTreeSet::new();
    let mut arm = String::new();
    for line in stdout.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "MFAIL" => return Err(f[1 ..].join("\t")),
            "MDECL" if f.len() == 5 => {
                decls.push(Decl {
                    name:    f[1].to_string(),
                    unit:    f[2].to_string(),
                    depends: Depends::from_word(f[3])
                        .ok_or_else(|| format!("bad line `{line}`"))?,
                    better:  super::Better::from_word(f[4])
                        .ok_or_else(|| format!("bad line `{line}`"))?,
                });
            },
            "MVAL" if f.len() >= 4 => {
                if f.len() - 4 != decls.len() {
                    return Err(format!(
                        "`{line}` carries {} values for {} measures",
                        f.len() - 4,
                        decls.len()
                    ));
                }
                arm = f[1].to_string();
                let index: u64 = f[2].parse().map_err(|_| format!("bad line `{line}`"))?;
                let seed: u64 = f[3].parse().map_err(|_| format!("bad line `{line}`"))?;
                if !seeds.contains(index) {
                    return Err(format!(
                        "`{line}` reports seed index {index}, outside the range it was given"
                    ));
                }
                if seed != super::seed_at(seeds.master(), index) {
                    return Err(format!(
                        "`{line}` reports seed {seed} at index {index}, which is not the seed there"
                    ));
                }
                if !indices.insert(index) {
                    return Err(format!("`{line}` reports seed index {index} a second time"));
                }
                for (d, v) in decls.iter().zip(&f[4 ..]) {
                    let value: f64 = v.parse().map_err(|_| format!("bad line `{line}`"))?;
                    rows.push(Row {
                        arm: arm.clone(),
                        measure: d.name.clone(),
                        index,
                        seed,
                        value,
                    });
                }
            },
            _ => {},
        }
    }
    let got = indices.len() as u64;
    if decls.is_empty() || got != seeds.count() {
        return Err(format!(
            "the worker reported {got} of {} seeds and {} measures; it stopped early",
            seeds.count(),
            decls.len()
        ));
    }
    Ok(Report {
        arm,
        decls,
        rows,
    })
}

/// What the measure pass over a cell's arms gives: the catalogue, every row,
/// and the arms it refused with why.
#[derive(Debug, Default)]
pub struct Measured {
    /// The measures of the cell.
    pub catalogue: Catalogue,
    /// Every value.
    pub rows:      Vec<Row>,
    /// The arms refused, by path, with the reason.
    pub dropped:   Vec<(String, String)>,
}

/// Run the measure worker over each of `arms`, one process each, and gather
/// what they report. `bench_name`, `n` and `threaded` are passed to the worker
/// as the timed workers get them.
pub fn measure_arms(
    arms: &[String],
    bench_name: &str,
    n: usize,
    seeds: Seeds,
    check: usize,
    threaded: bool,
) -> Result<Measured, crate::error::BenchError> {
    let exe = std::env::current_exe()
        .map_err(|e| crate::error::BenchError::io("locating own binary", e))?;
    let mut out = Measured::default();
    for path in arms {
        let mut cmd = Command::new(&exe);
        if threaded {
            cmd.arg("--threaded");
        }
        let output = cmd
            .args([
                "--worker",
                path,
                "--bench-name",
                bench_name,
                "--mode",
                "measure",
                "--n",
                &n.to_string(),
                "--seed",
                &seeds.master().to_string(),
                "--seed-start",
                &seeds.start().to_string(),
                "--seed-count",
                &seeds.count().to_string(),
                "--check",
                &check.to_string(),
            ])
            .output()
            .map_err(|e| crate::error::BenchError::io("spawning a measure worker", e))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let result = if output.status.success() {
            read_report(&stdout, seeds)
        } else {
            Err(format!(
                "the measure worker failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        };
        match result.and_then(|r| out.catalogue.add(&r.arm, &r.decls).map(|()| r)) {
            Ok(r) => out.rows.extend(r.rows),
            Err(reason) => out.dropped.push((path.clone(), reason)),
        }
    }
    Ok(out)
}
