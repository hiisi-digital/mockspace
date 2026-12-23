//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a run of `cargo test` came to, read from what cargo and libtest print.
//!
//! nextest writes a report that says which test failed in which binary. `cargo test` has the
//! same in three parts: the records of its build name each executable with the target it is
//! built from, the run names each executable it starts and says after it whether it failed, and
//! libtest lists what failed in it. A test may start a cargo of its own and let its output
//! through, so only an executable of the build is one of ours, and of what is printed while it
//! runs the last word is its own.

use std::path::{Path, PathBuf};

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
fn started<'b>(line: &str, built: &'b [Built]) -> Option<&'b Built> {
    let (_, path) = line.trim().strip_prefix("Running ")?.rsplit_once(" (")?;
    let name = Path::new(path.strip_suffix(')')?).file_name()?;
    built
        .iter()
        .find(|(file, _)| file.file_name() == Some(name))
}

/// The tests that failed in a run, in the order they were run. A binary that has none to name,
/// or that ended before it named one, is there whole.
pub fn failed(log: &str, built: &[Built]) -> Vec<Witness> {
    let lines: Vec<&str> = log.lines().collect();
    let runs: Vec<(usize, &Built)> = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| started(line, built).map(|b| (at, b)))
        .collect();
    let ends = runs.iter().skip(1).map(|(at, _)| *at).chain([lines.len()]);
    runs.iter()
        .zip(ends)
        .flat_map(|((at, (file, target)), end)| {
            let of = |test: Option<&str>| {
                Witness {
                    target: target.clone(),
                    test:   test.map(str::to_string),
                }
            };
            match failed_in(&lines[at + 1 .. end], file, target) {
                None => Vec::new(),
                Some(names) if names.is_empty() => vec![of(None)],
                Some(names) => names.into_iter().map(|n| of(Some(n))).collect(),
            }
        })
        .collect()
}

/// The names of what failed in one binary, from what was printed while it ran and after, or
/// nothing where it did not fail.
fn failed_in<'l>(said: &[&'l str], file: &Path, target: &Target) -> Option<Vec<&'l str>> {
    // cargo's word on a binary that failed, which is after all the binary itself printed
    let word = said.iter().rposition(|l| {
        l.strip_prefix("error: test failed, to rerun pass `")
            .and_then(|l| l.split('`').next())
            .is_some_and(|l| l.ends_with(&target.flags().join(" ")))
    })?;
    let count = said.iter().rposition(|l| l.starts_with("test result: "));
    if count.is_some_and(|count| count > word) {
        return None;
    }
    // One that ended by itself has no count of its own, whatever count was let through before.
    let ended = file.file_name().is_some_and(|name| {
        let name = name.to_string_lossy();
        said[word ..]
            .iter()
            .any(|l| l.contains("process didn't exit successfully: `") && l.contains(&*name))
    });
    let list = count
        .filter(|&count| !ended && said[count].starts_with("test result: FAILED"))
        .and_then(|count| {
            let from = said[.. count].iter().rposition(|l| *l == "failures:")?;
            Some(&said[from + 1 .. count])
        });
    Some(
        list.unwrap_or_default()
            .iter()
            .filter_map(|l| l.strip_prefix("    "))
            .collect(),
    )
}

/// The test a binary was at when it ended by itself, where its tests ran one after another:
/// libtest then prints the name of each before it starts it, and how it came out when it is over. One
/// with its end beside its name was let through by the test the binary was at.
pub fn was_at(log: &str) -> Option<&str> {
    let ended = ["ok", "FAILED", "ignored"];
    let name = log
        .lines()
        .rev()
        .filter_map(|l| l.strip_prefix("test ")?.split_once(" ... "))
        .find(|(_, end)| !ended.iter().any(|e| end.starts_with(e)))
        .map(|(name, _)| name)?;
    Some(name.strip_suffix(" - should panic").unwrap_or(name))
}

/// Whether a run of one binary that ended well ran a test: nothing where the binary counts none,
/// having no tests to name. The count is the last one printed, which is the binary's own.
pub fn ran(log: &str) -> Option<bool> {
    log.lines()
        .rev()
        .find_map(|l| l.strip_prefix("test result: ok. "))
        .map(|counts| !counts.starts_with("0 passed"))
}

#[cfg(test)]
#[path = "plain_tests.rs"]
mod tests;
