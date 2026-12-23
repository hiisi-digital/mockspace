//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a command line asks of mockspace, told from its words alone.
//!
//! The launcher prepares a repository before there is an engine to ask, and the engine prepares it
//! again. Both read this, so a call one of them leaves alone is left alone by the other.
//!
//! What is a query is a list, and what is not on it is work. A verb added later is work until it is
//! listed, so the gate is set up once too often and never once too seldom.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What a call is, for what is set up before it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// It asks. It writes no hook and no configuration.
    Query,
    /// A hook or git makes it, in the middle of something: a git hook of the gate, a merge, or a
    /// hook of an agent, whose clone may have no gate yet. None is the moment to set one up.
    OfAHook,
    /// It takes the gate down, which is not to be set up in front of it.
    Deactivate,
    /// Anything else, a name that is not known included. The gate is kept current for it.
    Work,
}

/// When a verb is what its row says: on every call, or on the ones whose next word is one of these,
/// or on the ones that carry the flag.
enum When {
    Always,
    Then(&'static [&'static str]),
    With(&'static str),
}

/// The verbs that only ask, and when.
const QUERIES: &[(&str, When)] = &[
    ("bench", When::Then(&["list"])),
    ("check", When::Always),
    (
        "data-refs",
        When::Then(&["paired", "status", "trailers", "verify"]),
    ),
    ("lints", When::Always),
    ("links", When::Always),
    ("migrate", When::With("--dry-run")),
    ("panel", When::Then(&["status"])),
    ("query", When::Always),
    ("round-id", When::Always),
    ("search", When::Always),
    ("sketches", When::Always),
    ("status", When::Always),
    ("test", When::With("--read-only")),
    ("test-units", When::Always),
    ("tools", When::Always),
];

/// The verbs a hook or git calls.
const OF_A_HOOK: &[&str] = &[
    "check-edit",
    "check-message",
    "check-test-history",
    "gate-report",
    "merge-additions",
    "merge-registry",
    "merge-round-meta",
    "merge-test-history",
    "rows-gate",
];

const DEACTIVATE: &str = "deactivate";

/// The flags that take the word after them, the launcher's own among them. That word is neither a
/// verb nor a call for help. A word that starts with a dash is never taken, as the launcher reads
/// it, so a flag left without its value hides no `--help`.
pub const VALUE_FLAGS: &[&str] =
    &["--cfg", "--dir", "--engine", "--mockspace-lint-rules-dep", "--scope"];

/// Whether `arg` asks for help in any of its spellings.
#[must_use]
pub fn is_help(arg: &str) -> bool {
    matches!(arg, "help" | "--help" | "-h" | "-?")
}

/// The words of a call that are no flag's value, in their order. `args` is without the program.
pub fn words(args: &[String]) -> impl Iterator<Item = &str> {
    let mut is_value = false;
    args.iter().map(String::as_str).filter(move |a| {
        let was_value = is_value && !a.starts_with('-');
        is_value = !was_value && VALUE_FLAGS.contains(a);
        !was_value
    })
}

/// The verb of a call: its first word that is no flag.
#[must_use]
pub fn verb(args: &[String]) -> Option<&str> {
    words(args).find(|a| !a.starts_with('-'))
}

/// Whether the call asks for help. It may anywhere among its words, so that a verb that acts never
/// does where somebody meant to ask. The call of a hook carries words that are nobody's question, a
/// file's name or a command, so there only the word after the verb is one.
#[must_use]
pub fn asks_for_help(args: &[String]) -> bool {
    match verb(args) {
        Some(v) if OF_A_HOOK.contains(&v) => {
            words(args)
                .skip_while(|a| *a != v)
                .nth(1)
                .is_some_and(is_help)
        },
        _ => words(args).any(is_help),
    }
}

/// What the call is. `args` is without the program.
#[must_use]
pub fn of(args: &[String]) -> Call {
    if asks_for_help(args) {
        return Call::Query;
    }
    let Some(verb) = verb(args) else {
        // the gates of a hook have no verb, and taking source down is no gate
        let of_a_hook = words(args).any(|a| a == "--lint-only")
            && !words(args).any(|a| a == "--nuke" || a.starts_with("--nuke="));
        return if of_a_hook { Call::OfAHook } else { Call::Work };
    };
    if verb == DEACTIVATE {
        return Call::Deactivate;
    }
    if OF_A_HOOK.contains(&verb) {
        return Call::OfAHook;
    }
    let rest: Vec<&str> = words(args)
        .skip_while(|a| *a != verb)
        .skip(1)
        .take_while(|a| *a != "--")
        .collect();
    let asks = QUERIES
        .iter()
        .filter(|(name, _)| *name == verb)
        .any(|(_, when)| {
            match when {
                When::Always => true,
                When::Then(next) => {
                    rest.iter()
                        .find(|a| !a.starts_with('-'))
                        .is_some_and(|a| next.contains(a))
                },
                When::With(flag) => rest.contains(flag),
            }
        });
    if asks { Call::Query } else { Call::Work }
}

/// Every query as the words that make it one, for a test that runs each.
#[must_use]
pub fn queries() -> Vec<Vec<&'static str>> {
    QUERIES
        .iter()
        .flat_map(|(verb, when)| {
            match when {
                When::Always => vec![vec![*verb]],
                When::Then(next) => next.iter().map(|n| vec![*verb, *n]).collect(),
                When::With(flag) => vec![vec![*verb, *flag]],
            }
        })
        .collect()
}

/// Where cargo checks sources out to, under its home. The rest of the home is no such place: it may be
/// set above a workspace, with clones of a person's own in it.
const CHECKOUTS: &[&str] = &["git/checkouts", "registry/src"];

/// Whether `root` is a repository cargo checked out for itself. Links are followed on both sides, and
/// a path that cannot be followed is compared as it is written.
#[must_use]
pub fn is_cargos(root: &Path) -> bool {
    let here = std::env::current_dir().unwrap_or_default();
    cargo_home(
        std::env::var_os("CARGO_HOME"),
        std::env::var_os("HOME"),
        &here,
    )
    .is_some_and(|home| is_checked_out_under(root, &home))
}

/// Why a call is refused in such a repository.
#[must_use]
pub fn refusal_in_cargos(root: &Path) -> String {
    format!(
        "{} is a repository cargo checked out for itself. Cargo builds it, takes it for unchanged and \
         writes over it, so nothing is run in it or set up there. Run this in a clone of your own. \
         `cargo mock deactivate` takes the gate off, where an earlier run left one.",
        root.display()
    )
}

/// Cargo's home from the two variables it reads: `CARGO_HOME`, read against `here` where it is
/// relative and taken for unset where it is empty, else `.cargo` in the home directory.
fn cargo_home(named: Option<OsString>, home: Option<OsString>, here: &Path) -> Option<PathBuf> {
    let set = |v: &OsString| !v.is_empty();
    match named.filter(set) {
        Some(v) => Some(here.join(v)),
        None => home.filter(set).map(|h| PathBuf::from(h).join(".cargo")),
    }
}

fn is_checked_out_under(root: &Path, home: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let root = real(root);
    CHECKOUTS
        .iter()
        .any(|c| root.starts_with(real(&home.join(c))))
}

#[cfg(test)]
mod tests;
