//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one table of the flags of `cargo test` and `cargo nextest run`, each with
//! whether it takes a value, and what is read from it.
//!
//! Both test verbs hand words they do not read to a runner, so both must know
//! which word is a flag's value and not a crate's name, and which flags only
//! nextest reads. That is one fact about two tools' grammar, kept here once. A
//! test compares the table with the `--help` of the installed tools, in both
//! directions, so the table does not drift from them.
//!
//! A flag one tool spells and the other does not has `None` in the other
//! column. `-j` is cargo's `--jobs` and nextest's `--test-threads`: one spelling
//! with two meanings and both valued, so it is one row with each tool's own
//! entry.

/// Whether a flag takes a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    /// No value. A value attached with `=` is part of the same word.
    Bare,
    /// A value: the next word, or the rest of the word where attached.
    Value,
    /// A value that may be left out, which cargo writes `[<NAME>]` in its help.
    /// The next word is its value where one follows and does not begin with `-`;
    /// otherwise the word is left to the flag, and cargo's own refusal of a bare
    /// one reaches the caller.
    Optional,
}

/// A tool that reads the words of a test run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runner {
    Cargo,
    Nextest,
}

/// One flag, as each tool reads it, and whether `cargo nextest list` also
/// accepts it: the flags that choose what is built or listed, and none that only
/// shape a run (`--jobs`, `--message-format`, `--retries`), which make that
/// listing exit 2.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub flag:    &'static str,
    pub cargo:   Option<Arity>,
    pub nextest: Option<Arity>,
    pub lists:   bool,
}

/// The version of `cargo nextest` the table was last compared against.
pub const NEXTEST_COMPARED_AGAINST: &str = "0.9.148";

const B: Option<Arity> = Some(Arity::Bare);
const V: Option<Arity> = Some(Arity::Value);
const O: Option<Arity> = Some(Arity::Optional);
const N: Option<Arity> = None;

const fn row(flag: &'static str, cargo: Option<Arity>, nextest: Option<Arity>, lists: bool) -> Row {
    Row {
        flag,
        cargo,
        nextest,
        lists,
    }
}

/// Every flag of the two tools. Short spellings and aliases are rows of their
/// own, as the help lists them.
pub const TABLE: &[Row] = &[
    // What both read, bare.
    row("--no-run", B, B, false),
    row("--no-fail-fast", B, B, false),
    row("--future-incompat-report", B, B, false),
    row("-v", B, B, false),
    row("--verbose", B, B, false),
    row("-h", B, B, false),
    row("--help", B, B, false),
    row("--workspace", B, B, false),
    row("--all", B, B, false),
    row("--lib", B, B, true),
    row("--bins", B, B, true),
    row("--examples", B, B, true),
    row("--tests", B, B, true),
    row("--benches", B, B, true),
    row("--all-targets", B, B, true),
    row("--all-features", B, B, true),
    row("--no-default-features", B, B, true),
    row("-r", B, B, true),
    row("--release", B, B, true),
    row("--unit-graph", B, B, false),
    row("--timings", B, B, false),
    row("--ignore-rust-version", B, B, false),
    row("--locked", B, B, true),
    row("--offline", B, B, true),
    row("--frozen", B, B, true),
    // What both read, with a value.
    row("--message-format", V, V, false),
    row("--color", V, V, false),
    row("--config", V, V, true),
    row("-Z", V, V, true),
    row("--exclude", V, V, false),
    row("-F", V, V, true),
    row("--features", V, V, true),
    row("-j", V, V, false),
    row("--jobs", V, V, false),
    row("--profile", V, V, false),
    row("--target-dir", V, V, true),
    row("--manifest-path", V, V, true),
    // Cargo writes these with an optional value, nextest with a required one.
    row("-p", O, V, false),
    row("--package", O, V, false),
    row("--bin", O, V, true),
    row("--example", O, V, true),
    row("--test", O, V, true),
    row("--bench", O, V, true),
    row("--target", O, V, true),
    // Cargo's alone.
    row("-q", B, N, false),
    row("--quiet", B, N, false),
    row("--doc", B, N, false),
    row("-m", V, N, false),
    // Nextest's alone, bare.
    row("--no-pager", N, B, false),
    row("--cargo-quiet", N, B, false),
    row("--cargo-verbose", N, B, false),
    row("--ignore-default-filter", N, B, false),
    row("--fail-fast", N, B, false),
    row("--ff", N, B, false),
    row("--nff", N, B, false),
    row("--no-capture", N, B, false),
    row("--no-output-indent", N, B, false),
    row("--hide-progress-bar", N, B, false),
    row("--no-input-handler", N, B, false),
    row("--extract-overwrite", N, B, false),
    row("--persist-extract-tempdir", N, B, false),
    row("--override-version-check", N, B, false),
    // Nextest's alone, with a value.
    row("--cargo-profile", N, V, true),
    row("-P", N, V, false),
    row("--build-jobs", N, V, false),
    row("--cargo-message-format", N, V, false),
    row("-R", N, V, false),
    row("--rerun", N, V, false),
    row("--run-ignored", N, V, false),
    row("--partition", N, V, false),
    row("--platform-filter", N, V, false),
    row("-E", N, V, false),
    row("--filterset", N, V, false),
    row("--test-threads", N, V, false),
    row("--retries", N, V, false),
    row("--flaky-result", N, V, false),
    row("--max-fail", N, V, false),
    row("--debugger", N, V, false),
    row("--tracer", N, V, false),
    row("--no-tests", N, V, false),
    row("--stress-count", N, V, false),
    row("--stress-duration", N, V, false),
    row("--failure-output", N, V, false),
    row("--success-output", N, V, false),
    row("--status-level", N, V, false),
    row("--final-status-level", N, V, false),
    row("--show-progress", N, V, false),
    row("--max-progress-running", N, V, false),
    row("--message-format-version", N, V, false),
    row("--archive-file", N, V, false),
    row("--archive-format", N, V, false),
    row("--extract-to", N, V, false),
    row("--cargo-metadata", N, V, false),
    row("--workspace-remap", N, V, false),
    row("--binaries-metadata", N, V, false),
    row("--target-dir-remap", N, V, false),
    row("--build-dir-remap", N, V, false),
    row("--config-file", N, V, false),
    row("--user-config-file", N, V, false),
    row("--tool-config-file", N, V, false),
];

/// The row of a flag spelling, as written without a value attached.
pub fn row_of(flag: &str) -> Option<&'static Row> {
    TABLE.iter().find(|r| r.flag == flag)
}

/// How `runner` reads `flag`, or `None` where it does not know it.
pub fn arity(runner: Runner, flag: &str) -> Option<Arity> {
    row_of(flag).and_then(|r| {
        match runner {
            Runner::Cargo => r.cargo,
            Runner::Nextest => r.nextest,
        }
    })
}

/// Whether `flag` takes a value for `runner`, a value that may be left out
/// included.
pub fn takes_a_value(runner: Runner, flag: &str) -> bool {
    matches!(arity(runner, flag), Some(Arity::Value | Arity::Optional))
}

/// The flag a word is, and whether its value is attached: `--features=x` is
/// `--features`, and `-j2`, `-pfoo` and `-j=2` are `-j` and `-p` with theirs.
/// A word that is no flag of the table is `None`.
pub fn flag_of(word: &str) -> Option<(&'static Row, bool)> {
    if let Some(long) = word.strip_prefix("--") {
        let name = long
            .split_once('=')
            .map_or(word, |(n, _)| &word[.. 2 + n.len()]);
        return row_of(name).map(|r| (r, name.len() != word.len()));
    }
    let short = word
        .get(.. 2)
        .filter(|s| s.starts_with('-') && s.len() == 2)?;
    let row = row_of(short)?;
    let valued = [row.cargo, row.nextest]
        .iter()
        .any(|a| matches!(a, Some(Arity::Value | Arity::Optional)));
    (word.len() == 2 || valued).then_some((row, word.len() > 2))
}

/// The arity a word is read at by whichever tool knows it, cargo first.
fn arity_of_word(row: &Row) -> Arity {
    row.cargo.or(row.nextest).unwrap_or(Arity::Bare)
}

/// How many words the flag at `words[i]` takes with it: its value where the
/// flag takes one and it is not attached, else only itself.
pub fn width(words: &[String], i: usize) -> usize {
    let Some((row, attached)) = flag_of(&words[i]) else {
        return 1;
    };
    if attached {
        return 1;
    }
    let next = words.get(i + 1);
    match arity_of_word(row) {
        Arity::Bare => 1,
        Arity::Value => 1 + usize::from(next.is_some()),
        Arity::Optional => 1 + usize::from(next.is_some_and(|n| !n.starts_with('-'))),
    }
}

/// The words of a line as flags with their values, one slice each. The words
/// from a bare `--` on are the test binaries' and are not read.
pub fn units(words: &[String]) -> Vec<&[String]> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        if words[i] == "--" {
            out.push(&words[i ..]);
            break;
        }
        let w = width(words, i);
        out.push(&words[i .. i + w]);
        i += w;
    }
    out
}

/// What a line of words becomes for a plain `cargo test`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ForCargo {
    /// The words cargo reads, in their order.
    pub kept:     Vec<String>,
    /// The flags only nextest reads, each with its value, as they were written.
    pub left_out: Vec<String>,
}

/// Splits a line into what a plain `cargo test` is given and the words only
/// nextest reads, which it is not. A word the table does not know goes to cargo,
/// which says what it thinks of it.
pub fn for_cargo(words: &[String]) -> ForCargo {
    let mut out = ForCargo::default();
    for unit in units(words) {
        let nextest_only =
            flag_of(&unit[0]).is_some_and(|(row, _)| row.cargo.is_none() && row.nextest.is_some());
        if nextest_only {
            out.left_out.push(unit.join(" "));
        } else {
            out.kept.extend(unit.iter().cloned());
        }
    }
    out
}

/// The flags only nextest reads in a line of words, each with its value.
pub fn nextest_only(words: &[String]) -> Vec<String> {
    for_cargo(words).left_out
}

/// The part of a line that `cargo nextest list` accepts: the flags that choose
/// what is built or listed.
pub fn for_listing(words: &[String]) -> Vec<String> {
    units(words)
        .into_iter()
        .filter(|u| flag_of(&u[0]).is_some_and(|(row, _)| row.lists))
        .flat_map(|u| u.iter().cloned())
        .collect()
}

/// Whether the caller's own words already say whether a run stops at its first
/// failure, so the verb's `--no-fail-fast` would be a second one. Cargo and
/// nextest each refuse it twice, and nextest refuses `--max-fail` beside it and
/// settles `--fail-fast` against it by whichever comes last, which is not the
/// verb's to decide.
pub fn says_when_to_stop(runner: Runner, words: &[String]) -> bool {
    let end = words.iter().position(|w| w == "--").unwrap_or(words.len());
    words[.. end].iter().any(|w| {
        match runner {
            Runner::Cargo => w == "--no-fail-fast",
            Runner::Nextest => {
                matches!(
                    w.as_str(),
                    "--no-fail-fast" | "--nff" | "--fail-fast" | "--ff"
                ) || w == "--max-fail"
                    || w.starts_with("--max-fail=")
            },
        }
    })
}

#[cfg(test)]
#[path = "flags_tests.rs"]
mod tests;
