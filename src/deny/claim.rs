//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a caller says of the dependency inputs of a push, and whether it is so.
//!
//! `--deps-unchanged=<from>..<to>,...` says no dependency input ([`INPUTS`]) changes in these ranges
//! of commit ids. The engine takes the diff of each itself, and the dependency gate stands down only
//! where that is so.

use std::fmt;
use std::path::Path;
use std::process::Command;

/// The flag, which takes its ranges after a `=`.
pub(crate) const FLAG: &str = "--deps-unchanged";

/// The dependency inputs: the files of the repository, wherever in it, that settle what cargo-deny
/// finds in the ordinary case, as pathspecs of git. They are manifests, lockfiles, its own config, the
/// exceptions it takes from beside a workspace's manifest, the text it reads the licence of a crate
/// from where the manifest names none, and cargo's config, where `[source]` and `[patch]` sit. They
/// are not all that can change the outcome, and the guide names some that are left out. The generated
/// pre-push hook reads a pushed range against this list too.
pub(crate) const INPUTS: [&str; 7] = [
    "*Cargo.toml",
    "*Cargo.lock",
    "*deny.toml",
    "*deny.exceptions.toml",
    "*LICENSE*",
    "*COPYING*",
    "*.cargo/config*",
];

/// What git reads from its environment on how to read a pathspec, each of which has [`INPUTS`] match
/// something else than it says. The hook and the engine both compare a range without them.
pub(crate) const PATHSPEC_VARIABLES: [&str; 4] = [
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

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
/// be compared.
///
/// An end is the whole id of a commit: git resolves it to a commit of that very id, so a name that
/// may move is none, whatever it is spelled like. The inputs are those of the whole repository,
/// wherever in it `repo_root` is, and are compared as they are and not as a replacement of a commit
/// has them.
fn changed_inputs(range: &str, repo_root: &Path) -> Option<Vec<String>> {
    let (from, to) = range.split_once("..")?;
    let is_hex = |end: &str| !end.is_empty() && end.bytes().all(|b| b.is_ascii_hexdigit());
    if !is_hex(from) || !is_hex(to) {
        return None;
    }
    let commit = |end: &str| format!("{end}^{{commit}}");
    let read = git_says(repo_root, &[
        "rev-parse",
        "--show-toplevel",
        &commit(from),
        &commit(to),
    ])?;
    let [top, from_id, to_id] = read.as_slice() else {
        return None;
    };
    if from_id != from || to_id != to {
        return None;
    }
    let mut diff = vec!["diff", "--name-only", "--no-renames", from, to, "--"];
    diff.extend(INPUTS);
    git_says(Path::new(top), &diff)
}

/// The lines git prints for `args`, or nothing where it fails.
fn git_says(dir: &Path, args: &[&str]) -> Option<Vec<String>> {
    let mut git = Command::new("git");
    git.arg("--no-replace-objects").args(args).current_dir(dir);
    for variable in PATHSPEC_VARIABLES {
        git.env_remove(variable);
    }
    let out = git.output().ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::super::lock_tests::git;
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

    /// A repository of two commits, the second of which writes `file`, and the ids of the two.
    fn two_commits(file: &str) -> (tempfile::TempDir, String, String) {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        git(root, &["init", "-q", "-b", "dev"]);
        let commit = |name: &str| {
            std::fs::write(root.join(name), "x\n").unwrap();
            git(root, &["add", name]);
            git(root, &["commit", "-q", "-m", "chore: a file"]);
            git(root, &["rev-parse", "HEAD"]).trim().to_string()
        };
        let (from, to) = (commit("sub/a.md"), commit(file));
        (tmp, from, to)
    }

    #[test]
    fn a_range_that_is_not_two_whole_ids_is_not_read() {
        // In a repository where git can compare what each of these names.
        let (tmp, from, to) = two_commits("b.md");
        let not_read = [
            "HEAD~1..HEAD".to_string(),
            format!("{from}.."),
            format!("..{to}"),
            format!("{from}...{to}"),
            from.clone(),
            format!("{}..{}", &from[.. 39], &to[.. 39]),
            format!("--output=x..{to}"),
        ];
        for range in not_read {
            assert_eq!(
                refuted(std::slice::from_ref(&range), tmp.path()),
                Some(Refuted::Unread(range))
            );
        }
        assert_eq!(
            refuted(&[String::new()], tmp.path()),
            Some(Refuted::NoRange)
        );
        assert_eq!(refuted(&[format!("{from}..{to}")], tmp.path()), None);
    }

    #[test]
    fn a_name_spelled_like_an_id_of_the_other_hash_is_not_an_end() {
        let (tmp, from, to) = two_commits("b.md");
        let (one, two) = ("a".repeat(64), "b".repeat(64));
        git(tmp.path(), &["branch", &one, &from]);
        git(tmp.path(), &["branch", &two, &to]);
        let range = format!("{one}..{two}");
        assert_eq!(
            refuted(std::slice::from_ref(&range), tmp.path()),
            Some(Refuted::Unread(range))
        );
    }

    #[test]
    fn a_replacement_of_a_commit_hides_no_changed_input() {
        let (tmp, from, to) = two_commits("Cargo.toml");
        git(tmp.path(), &["replace", &from, &to]);
        let range = format!("{from}..{to}");
        assert_eq!(
            refuted(std::slice::from_ref(&range), tmp.path()),
            Some(Refuted::Changed(range, vec!["Cargo.toml".to_string()]))
        );
    }

    #[test]
    fn an_input_above_the_directory_the_engine_works_from_is_seen() {
        let (tmp, from, to) = two_commits("Cargo.toml");
        let range = format!("{from}..{to}");
        assert_eq!(
            refuted(std::slice::from_ref(&range), &tmp.path().join("sub")),
            Some(Refuted::Changed(range, vec!["Cargo.toml".to_string()]))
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
