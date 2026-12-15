//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock bench index`: write the index over every run, from the runs.
//!
//! The index is generated on the machine that reads it and is in no commit:
//! git ignores it, every `mock bench run` writes it at its end, and this verb
//! writes it without a run, for a fresh clone, after a merge of runs or a pull.
//! It reads each run's `summary.tsv` and `measures.tsv` once and builds
//! nothing. It always renders the whole file from the run directories, so a
//! copy left from before is replaced and never read. It prints the path of
//! what it wrote.

use std::process::ExitCode;

use mockspace_bench_harness::layout;

use crate::config::Config;

/// Run `mock bench index`. It takes no arguments.
pub fn cmd(cfg: &Config, args: &[&str]) -> ExitCode {
    if let Some(a) = args.first() {
        eprintln!("error: `mock bench index` takes no arguments, not `{a}`");
        return ExitCode::FAILURE;
    }
    let bench_dir = cfg.mock_dir.join("benches");
    if !bench_dir.is_dir() {
        eprintln!(
            "error: {} does not exist; `mock bench init` makes a bench tree",
            bench_dir.display()
        );
        return ExitCode::FAILURE;
    }
    let results = bench_dir.join(layout::RESULTS_DIR);
    match mockspace_bench_harness::write_index(&results) {
        Ok(Some(path)) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        },
        Ok(None) => {
            eprintln!("no runs yet: {} does not exist, so there is no index", results.display());
            ExitCode::SUCCESS
        },
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        },
    }
}
