//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! One run of a member's tests, or of one of them, with a mutant set or with none.
//! What a run of `cargo test` came to, read from what cargo and libtest print.
//!
//! nextest writes a report that says which test failed in which binary. `cargo test` has the
//! same in two parts: the records of its build name each executable with the target it is
//! built from, and the run names the executable it starts. A test may start a cargo of its
//! own and let its output through, so only an executable of the build is one of ours, and the
//! last list of failures before the end is that of the binary that ended the run.

use std::path::{Path, PathBuf};

use super::trial::Came;
use super::witness::{Target, Witness};

/// A test executable of a build, and what it is built from.
pub type Built = (PathBuf, Target);

/// The test executables in cargo's `compiler-artifact` records.
pub fn built(records: &str) -> Vec<Built> {
    records
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|v| v["reason"] == "compiler-artifact" && v["profile"]["test"] == true)
        .filter_map(|v| {
            let target = &v["target"];
            Some((
                PathBuf::from(v["executable"].as_str()?),
                Target::of_kind(target["kind"][0].as_str()?, target["name"].as_str()?),
            ))
        })
        .collect()
}

/// Which of the test executables a line says cargo starts.
fn started<'b>(line: &str, built: &'b [Built]) -> Option<&'b Target> {
    let (_, path) = line.trim().strip_prefix("Running ")?.rsplit_once(" (")?;
    let name = Path::new(path.strip_suffix(')')?).file_name()?;
    built
        .iter()
        .find(|(file, _)| file.file_name() == Some(name))
        .map(|(_, target)| target)
}

/// What a run that ended in failure came to. Cargo stops at the first binary that fails, so
/// that is the last one it started. One that ended with no list of what failed is named whole.
pub fn red_of(log: &str, built: &[Built]) -> Came {
    let lines: Vec<&str> = log.lines().collect();
    let last = lines
        .iter()
        .enumerate()
        .rev()
        .find_map(|(at, line)| started(line, built).map(|target| (at, target)));
    let Some((at, target)) = last else {
        return Came::NotRun("the run ended before a test binary was started".to_string());
    };
    let said = &lines[at ..];
    let failures = said
        .iter()
        .rposition(|l| l.starts_with("test result: FAILED"))
        .and_then(|end| {
            let list = said[.. end].iter().rposition(|l| *l == "failures:")?;
            said[list + 1 .. end]
                .iter()
                .find_map(|l| l.strip_prefix("    "))
        });
    Came::Red {
        test: Witness {
            target: target.clone(),
            test:   failures.map(str::to_string),
        },
        hung: false,
    }
}

/// Whether a run of one binary that ended well ran a test. The count is that of the last line
/// that gives one: a test before it may have let one of its own through.
pub fn ran(log: &str) -> bool {
    log.lines()
        .rev()
        .find_map(|l| l.strip_prefix("test result: ok. "))
        .is_some_and(|counts| !counts.starts_with("0 passed"))
}

#[cfg(test)]
#[path = "plain_tests.rs"]
mod tests;
