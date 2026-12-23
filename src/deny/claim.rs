//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a caller says of the dependency inputs of a push, and whether it is so.
//!
//! `--deps-unchanged=<from>..<to>,...` says that no `Cargo.toml`, `Cargo.lock`, `deny.toml` or
//! `.cargo/config*` changes in the ranges it names. The engine takes the diff of each range itself,
//! and the dependency gate stands down only where that is so.

use std::fmt;
use std::path::Path;
use std::process::Command;

/// The flag, which takes its ranges after a `=`.
pub(crate) const FLAG: &str = "--deps-unchanged";

/// What cargo-deny reads from the repository, wherever in it, as pathspecs of git: manifests,
/// lockfiles, its own config, and cargo's, where `[source]` and `[patch]` sit. The generated
/// pre-push hook reads a pushed range against this list too.
pub(crate) const INPUTS: [&str; 4] =
    ["*Cargo.toml", "*Cargo.lock", "*deny.toml", "*.cargo/config*"];

/// What the caller says of the dependency inputs of a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Claim {
    /// Nothing.
    None,
    /// That none changes in these ranges, each as it was given. A flag with no range is one empty
    /// range, which nothing can be read in.
    DepsUnchanged(Vec<String>),
}

/// Why a claim is not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refuted {
    /// It names no range, so there is nothing to compare.
    NoRange,
    /// A range that is not two commits git can compare here.
    Unread(String),
    /// A range that changes these files.
    Changed(String, Vec<String>),
}

impl fmt::Display for Refuted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRange => write!(f, "it names no range"),
            Self::Unread(range) => write!(f, "git cannot compare {range}"),
            Self::Changed(range, files) => {
                write!(f, "{range} changes {}", files[0])?;
                if files.len() > 1 {
                    write!(f, " and {} more", files.len() - 1)?;
                }
                Ok(())
            },
        }
    }
}

impl Claim {
    /// The claim an argument vector makes, every flag of it taken together.
    pub(crate) fn of(args: &[String]) -> Self {
        let mut ranges = Vec::new();
        for arg in args {
            let Some(rest) = arg.strip_prefix(FLAG) else {
                continue;
            };
            if rest.is_empty() {
                ranges.push(String::new());
            } else if let Some(named) = rest.strip_prefix('=') {
                ranges.extend(named.split(',').map(str::to_string));
            }
        }
        if ranges.is_empty() { Self::None } else { Self::DepsUnchanged(ranges) }
    }
}

/// Why the claim over `ranges` is not so, or nothing where it is.
pub(super) fn refuted(ranges: &[String], repo_root: &Path) -> Option<Refuted> {
    ranges.iter().find_map(|range| {
        if range.is_empty() {
            return Some(Refuted::NoRange);
        }
        match changed_inputs(range, repo_root) {
            None => Some(Refuted::Unread(range.clone())),
            Some(files) if files.is_empty() => None,
            Some(files) => Some(Refuted::Changed(range.clone(), files)),
        }
    })
}

/// The dependency inputs that differ between the two ends of `range`, or nothing where they cannot
/// be compared. The ends are ids and nothing else, so no end is read as an option or as a name that
/// may move.
fn changed_inputs(range: &str, repo_root: &Path) -> Option<Vec<String>> {
    let (from, to) = range.split_once("..")?;
    let is_id = |end: &str| !end.is_empty() && end.bytes().all(|b| b.is_ascii_hexdigit());
    if !is_id(from) || !is_id(to) {
        return None;
    }
    let out = Command::new("git")
        .args(["diff", "--name-only", "--no-renames", from, to, "--"])
        .args(INPUTS.map(|input| format!(":(top){input}")))
        .current_dir(repo_root)
        .output()
        .ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(args: &[&str]) -> Claim {
        Claim::of(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    fn unchanged(ranges: &[&str]) -> Claim {
        Claim::DepsUnchanged(ranges.iter().map(|r| r.to_string()).collect())
    }

    #[test]
    fn a_claim_is_read_with_every_range_it_names() {
        assert_eq!(
            claim(&["mock", "--strict", "--scope", "infra"]),
            Claim::None
        );
        assert_eq!(claim(&["--deps-unchanged-not"]), Claim::None);
        assert_eq!(claim(&["--deps-unchanged=a..b"]), unchanged(&["a..b"]));
        assert_eq!(
            claim(&["--deps-unchanged=a..b,c..d", "--strict", "--deps-unchanged=e..f"]),
            unchanged(&["a..b", "c..d", "e..f"])
        );
        // One that names no range stays seen beside one that does.
        assert_eq!(claim(&["--deps-unchanged"]), unchanged(&[""]));
        assert_eq!(claim(&["--deps-unchanged="]), unchanged(&[""]));
        assert_eq!(
            claim(&["--deps-unchanged=a..b", "--deps-unchanged"]),
            unchanged(&["a..b", ""])
        );
    }

    #[test]
    fn a_range_that_is_not_two_ids_is_not_read() {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        for range in ["HEAD~1..HEAD", "a..", "..a", "a...b", "abc", "--output=x..a", "a..b c"] {
            assert_eq!(
                refuted(&[range.to_string()], tmp.path()),
                Some(Refuted::Unread(range.to_string())),
                "{range}"
            );
        }
        assert_eq!(
            refuted(&[String::new()], tmp.path()),
            Some(Refuted::NoRange)
        );
    }

    #[test]
    fn what_refutes_a_claim_is_said_in_a_line() {
        let changed = |files: &[&str]| {
            Refuted::Changed("a..b".into(), files.iter().map(|f| f.to_string()).collect())
                .to_string()
        };
        assert_eq!(changed(&["Cargo.toml"]), "a..b changes Cargo.toml");
        assert_eq!(
            changed(&["Cargo.lock", "Cargo.toml", "x/Cargo.toml"]),
            "a..b changes Cargo.lock and 2 more"
        );
        assert_eq!(
            Refuted::Unread("a..b".into()).to_string(),
            "git cannot compare a..b"
        );
        assert_eq!(Refuted::NoRange.to_string(), "it names no range");
    }
}
