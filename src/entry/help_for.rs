//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `mock help <name>`, and `mock <name> --help`: one command described in full.
//!
//! # Why it answers in two places
//!
//! `mock help` resolves before project discovery, so it works outside a
//! project, and a builtin's description is compiled in, so `mock help lock`
//! is answered there too. A project tool's description is not: it lives in
//! the loaded pack, and the pack exists only after discovery and the cdylib
//! build. So the early help check lets `mock help <name>` through when the
//! name is not a builtin, and the dispatcher answers it once the pack is
//! loaded, from the same [`crate::tool_catalogue::render_one`] that `mock
//! tools --long` prints, so the two cannot describe one tool differently.

use std::process::ExitCode;

use mockspace_lint_rules::LintPack;
use mockspace_manifest::call;

use crate::tool_catalogue::{Source, enumerate, render_one};

/// The name a call for help asks about: the one after the word `help`, as in `mock help <name>`, or
/// the one a help flag stands after, as in `mock <name> --help`. `None` where it asks about nothing
/// in particular, the bare word `help` after a name included.
///
/// A flag's value is no name, so `mock --dir x help greet` asks about `greet` and not about `x`.
pub(crate) fn target(args: &[String]) -> Option<&str> {
    let words = args.get(1 ..).unwrap_or_default();
    if !call::asks_for_help(words) {
        return None;
    }
    let mut named = call::words(words).filter(|a| !a.starts_with('-'));
    match (named.next()?, named.next()) {
        ("help", name) => name,
        (name, _) => {
            call::words(words)
                .any(|a| a != "help" && call::is_help(a))
                .then_some(name)
        },
    }
}

/// Whether discovery would find a project, asked through the same
/// [`super::resolve::discover_mock_dir`] the dispatcher uses, so the two
/// cannot disagree.
///
/// Asked before letting `mock help <name>` through to discovery, so that the
/// request outside any project prints the general help rather than failing on
/// a missing `mockspace.toml`.
pub(crate) fn project_reachable(args: &[String]) -> bool {
    std::env::current_dir().is_ok_and(|cwd| super::resolve::discover_mock_dir(args, &cwd).is_ok())
}

/// Whether `name` is a builtin, which `mock help` can describe with no project.
pub(crate) fn is_builtin(name: &str) -> bool {
    super::help::known_commands().contains(&name)
}

/// Print a builtin's entry. Needs no project and no pack.
pub(crate) fn print_builtin(name: &str) -> ExitCode {
    let listings = enumerate(&LintPack::default());
    match listings
        .iter()
        .find(|l| l.source == Source::Builtin && l.name == name)
    {
        Some(l) => {
            print!("{}", render_one(l));
            ExitCode::SUCCESS
        },
        None => super::help::print_help(),
    }
}

/// Print a project tool's entry from the loaded pack, or say why it cannot.
///
/// `dispatchable` is every name `mock <name>` could reach, which tells a tool
/// whose directory exists and whose crate was never loaded apart from a name
/// that is nothing at all.
pub(crate) fn print_tool(pack: &LintPack, name: &str, dispatchable: &[String]) -> ExitCode {
    let listings = enumerate(pack);
    if let Some(l) = listings
        .iter()
        .find(|l| l.source == Source::Project && l.name == name)
    {
        print!("{}", render_one(l));
        return ExitCode::SUCCESS;
    }
    if dispatchable.iter().any(|n| n == name) {
        eprintln!(
            "mock: `{name}` is a tool and nothing was loaded from it, so its declaration cannot be read."
        );
        eprintln!(
            "  a project's tools are compiled into a cdylib the launcher asks for, so run \
             this through `cargo mock help {name}`."
        );
        return ExitCode::from(2);
    }
    super::help::unknown_subcommand(name, dispatchable)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn help_followed_by_a_name_asks_about_that_name() {
        assert_eq!(target(&args(&["mock", "help", "greet"])), Some("greet"));
        assert_eq!(
            target(&args(&["mock", "--dir", "x", "help", "greet"])),
            Some("greet"),
            "a global's value is not the name"
        );
    }

    #[test]
    fn a_help_flag_asks_about_the_name_before_it() {
        for flag in ["--help", "-h", "-?"] {
            assert_eq!(target(&args(&["mock", "lock", flag])), Some("lock"));
            assert_eq!(target(&args(&["mock", flag, "lock"])), Some("lock"));
            assert_eq!(
                target(&args(&[
                    "mock",
                    "--dir",
                    "x",
                    "close",
                    "--auto-commit",
                    flag
                ])),
                Some("close")
            );
            assert_eq!(target(&args(&["mock", "help", "lock", flag])), Some("lock"));
            assert_eq!(target(&args(&["mock", "help", flag])), None);
        }
        // no call for help asks about nothing
        assert_eq!(target(&args(&["mock", "lock"])), None);
        assert_eq!(
            target(&args(&["mock", "check-message", "--command", "-h"])),
            None
        );
    }

    #[test]
    fn help_alone_asks_about_nothing_in_particular() {
        // The control: these keep printing the general help, as before.
        assert_eq!(target(&args(&["mock", "help"])), None);
        assert_eq!(target(&args(&["mock", "--help"])), None);
        assert_eq!(target(&args(&["mock", "greet", "help"])), None);
    }

    #[test]
    fn a_dir_flag_without_a_value_is_no_project() {
        // The case that must fail while help and the dispatcher discover a
        // project separately: the dispatcher refuses `--dir` with no path,
        // and help counted the bare flag as a project and let the request
        // through to that refusal.
        assert!(!project_reachable(&args(&["mock", "help", "x", "--dir"])));
    }

    #[test]
    fn a_builtin_is_told_apart_from_a_tool() {
        assert!(is_builtin("lock"));
        assert!(!is_builtin("phrase-search"));
    }
}
