//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a `mock test` command line asks for, split into what this module
//! decides, what chooses packages, and what passes through to the runner.

use super::select::Mode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub mode:       Mode,
    pub cache:      bool,
    /// `cargo test` as before, without nextest, selection or cache.
    pub plain:      bool,
    /// Packages named with `-p`; empty means the default members.
    pub packages:   Vec<String>,
    /// `--workspace` or `--all`: every member rather than the default ones.
    pub workspace:  bool,
    pub exclude:    Vec<String>,
    /// A filterset the caller passed with `-E`.
    pub filter:     Option<String>,
    /// Every other cargo or nextest argument, passed through as written, except
    /// that the profile is always `--cargo-profile <name>`: the four spellings of
    /// it (`--profile <p>`, `--profile=<p>`, `--cargo-profile <p>` and
    /// `--cargo-profile=<p>`) are one word, so a run's flavour, its build and
    /// the command given to nextest read one thing.
    pub passed:     Vec<String>,
    /// The flag the profile was written as, where one was: `--profile` or
    /// `--cargo-profile`. The plan says it, so a caller who meant nextest's own
    /// profile is told where to write it.
    pub profile_as: Option<String>,
    /// Whatever followed `--`, for the test binaries.
    pub test_args:  Vec<String>,
    /// Which crates the caller asked to be built with symbols.
    pub debug:      DebugAsk,
    /// `--benches`: run the benches tree whether or not its inputs moved, and
    /// beside a `-p`.
    pub benches:    bool,
    /// `--read-only`: select and run as the verb does and write no record that another run
    /// selects by, push none, start no maker tool; what is written goes under the target
    /// directory, where the readiness report reads it.
    pub read_only:  bool,
    /// `--mutants`: run the members' tests under each mutant they declare, as a whole run does.
    pub mutants:    bool,
    /// `--full` as the line has it, and not as a `--debug` implies it.
    pub whole:      bool,
}

/// `--debug`, `--debug=<crate,...>` and `--no-debug`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DebugAsk {
    /// A bare `--debug`: the crates named with `-p`, or where none is, every
    /// crate that runs.
    pub bare:  bool,
    /// Crates named with `--debug=`. Each is also chosen as with `-p`.
    pub names: Vec<String>,
    /// `--no-debug`: no crate gets symbols, a failed one included.
    pub off:   bool,
}

impl DebugAsk {
    /// Whether symbols were asked for by name or by `--debug`, as against left
    /// to the record of what failed.
    pub fn asked(&self) -> bool {
        !self.off && (self.bare || !self.names.is_empty())
    }
}

/// The flags this module reads and no cargo understands, which are kept from
/// every cargo command line `mock test` builds. Only ahead of a `--`, which
/// is the test binaries'.
pub fn is_own_flag(a: &str) -> bool {
    matches!(
        a,
        "--full"
            | "--cheap"
            | "--no-cache"
            | "--plain"
            | "--debug"
            | "--no-debug"
            | "--benches"
            | "--read-only"
            | "--mutants"
    ) || a.starts_with("--debug=")
}

impl Invocation {
    /// Whether the caller asked for the benches tree: with `--benches`, which
    /// also holds beside a `-p`; or with what asks every member to run whatever
    /// its record says, `--full` or `--no-cache`, when no crate was named.
    ///
    /// The benches tree is selected like the members, and a run of all of them
    /// that ignores what stands has no record of the benches to honour either.
    /// A named crate is about that crate, and a `--debug` that makes the run
    /// full is about the crates it names, so neither reaches the benches. The
    /// mode is read as it ends up, the last of `--full` and `--cheap`. `--plain`
    /// chooses the runner, not what runs, and asks for nothing here.
    pub fn benches_asked(&self) -> bool {
        self.benches || (self.packages.is_empty() && (self.mode == Mode::Full || !self.cache))
    }

    /// Whether the line asks for the mutants: with `--mutants`, or with the `--full` that asks
    /// for everything. The mode is read as it ends up, the last of `--full` and `--cheap`.
    pub fn mutants_asked(&self) -> bool {
        self.mutants || self.whole
    }

    /// The flavour a run's history is kept under: the arguments that change
    /// what is compiled or how it runs, without the ones choosing packages.
    /// As written: sorting the words would make `--features a --target b`
    /// and `--features b --target a` one flavour.
    pub fn flavour(&self) -> String {
        // Which part of the tests a partition runs changes nothing about what is
        // compiled, so every partition of a run is one flavour. Keyed by it, each
        // `count:n/m` wrote a directory of its own that nothing else read. The same
        // holds for the names of tests, which narrow a run and compile nothing else:
        // keyed by them, a run wrote a directory named for its filters.
        let mut words: Vec<&str> = Vec::new();
        for unit in super::flags::units(&self.passed) {
            let first = unit[0].as_str();
            if first == "--partition" || first.starts_with("--partition=") || is_a_name(unit) {
                continue;
            }
            words.extend(unit.iter().map(String::as_str));
        }
        words.join(" ")
    }

    /// Whether the caller gave test names: words of `passed` that are no flag and no flag's
    /// value, which both runners read as filters.
    fn has_names(&self) -> bool {
        super::flags::units(&self.passed).into_iter().any(is_a_name)
    }

    /// Whether the caller named tests with a filter, names or test arguments, which a run
    /// can match none of. A partition or an ignored-test mode narrows too, and an empty
    /// one of those is an ordinary run, not a filter that missed.
    pub fn filtered(&self) -> bool {
        self.filter.is_some() || !self.test_args.is_empty() || self.has_names()
    }

    /// Whether the caller narrowed which tests run within a package, so a
    /// package that passed has not passed whole.
    pub fn narrowed(&self) -> bool {
        self.filter.is_some()
            || !self.test_args.is_empty()
            || self.has_names()
            || self.passed.iter().any(|a| {
                a.starts_with("--run-ignored")
                    || a.starts_with("--partition")
                    || a == "--ignored"
                    || a == "--include-ignored"
            })
    }
}

/// Whether a unit the table splits is a test name: a lone word that is no flag. A value stays
/// with its flag in a unit, so what is left over is what both runners read as a filter.
fn is_a_name(unit: &[String]) -> bool {
    !unit[0].starts_with('-')
}

/// The flag of a unit the table splits, where it is one that takes a value, with its value as the
/// table reads it: attached (`--package=x`, `-px`, `-p=x`) or the next word, and `None` where an
/// optional value was left out.
fn valued(unit: &[String]) -> Option<(&'static str, Option<String>)> {
    use super::flags::{Arity, flag_of};
    let (row, attached) = flag_of(&unit[0])?;
    let takes = [row.cargo, row.nextest]
        .iter()
        .any(|a| matches!(a, Some(Arity::Value | Arity::Optional)));
    if !takes {
        return None;
    }
    let value = if attached {
        let rest = &unit[0][row.flag.len() ..];
        Some(rest.strip_prefix('=').unwrap_or(rest).to_string())
    } else {
        unit.get(1).cloned()
    };
    Some((row.flag, value))
}

pub fn parse(args: &[&str]) -> Invocation {
    let mut inv = Invocation {
        mode:       Mode::Changed,
        cache:      true,
        plain:      false,
        packages:   Vec::new(),
        workspace:  false,
        exclude:    Vec::new(),
        filter:     None,
        passed:     Vec::new(),
        profile_as: None,
        test_args:  Vec::new(),
        debug:      DebugAsk::default(),
        benches:    false,
        read_only:  false,
        mutants:    false,
        whole:      false,
    };
    // The words as the table splits them: each flag with the value it takes, and the words from a
    // bare `--` on, which are the test binaries'.
    let words: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    for unit in super::flags::units(&words) {
        if unit[0] == "--" {
            inv.test_args = unit[1 ..].to_vec();
            break;
        }
        let a = unit[0].as_str();
        if let Some((row, value)) = valued(unit) {
            match (row, value) {
                ("--package" | "-p", Some(p)) => inv.packages.push(p),
                ("--exclude", Some(x)) => inv.exclude.push(x),
                ("--filterset" | "-E", Some(e)) => {
                    inv.filter = Some(match inv.filter.take() {
                        Some(prev) => format!("({prev}) | ({e})"),
                        None => e,
                    });
                },
                ("--profile" | "--cargo-profile", Some(p)) => {
                    inv.profile_as.get_or_insert_with(|| row.to_string());
                    inv.passed.extend(["--cargo-profile".to_string(), p]);
                },
                _ => inv.passed.extend(unit.iter().cloned()),
            }
            continue;
        }
        match a {
            "--full" => inv.mode = Mode::Full,
            "--cheap" => inv.mode = Mode::Cheap,
            "--no-cache" => inv.cache = false,
            "--plain" => inv.plain = true,
            "--benches" => inv.benches = true,
            "--read-only" => inv.read_only = true,
            "--mutants" => inv.mutants = true,
            "--debug" => {
                inv.debug.bare = true;
                inv.debug.off = false;
            },
            "--no-debug" => inv.debug.off = true,
            "--workspace" | "--all" => inv.workspace = true,
            _ => {
                if let Some(list) = a.strip_prefix("--debug=") {
                    // A crate named here is chosen as well, so that asking for
                    // its symbols runs it.
                    for n in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                        inv.debug.names.push(n.to_string());
                        inv.packages.push(n.to_string());
                    }
                    inv.debug.off = false;
                } else {
                    inv.passed.extend(unit.iter().cloned());
                }
            },
        }
    }
    inv.whole = inv.mode == Mode::Full;
    // Symbols asked for on crates that were named are asked for to trace
    // something in them, which a pass that still stands would leave unrun.
    if inv.mode == Mode::Changed && inv.debug.asked() && !inv.packages.is_empty() {
        inv.mode = Mode::Full;
    }
    inv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_run_is_changed_with_the_cache() {
        let i = parse(&[]);
        assert_eq!((i.mode, i.cache, i.plain), (Mode::Changed, true, false));
        assert_eq!(i.flavour(), "");
        assert!(!i.narrowed());
    }

    #[test]
    fn its_own_flags_are_taken_and_the_rest_passed_through() {
        let i = parse(&[
            "--full",
            "--no-cache",
            "-p",
            "game-web",
            "--features",
            "editor",
            "--release",
            "--",
            "--skip",
            "drawn",
        ]);
        assert_eq!((i.mode, i.cache), (Mode::Full, false));
        assert_eq!(i.packages, vec!["game-web"]);
        assert_eq!(i.passed, vec!["--features", "editor", "--release"]);
        assert_eq!(i.test_args, vec!["--skip", "drawn"]);
        assert!(i.narrowed(), "a test filter after `--` narrows the run");
    }

    #[test]
    fn the_mutants_are_asked_for_by_name_or_with_everything() {
        for (line, asked) in [
            (&[][..], false),
            (&["--mutants"], true),
            (&["--full"], true),
            (&["--full", "-p", "x"], true),
            (&["--full", "--cheap"], false),
            (&["--cheap", "--full"], true),
            (&["--cheap", "--mutants"], true),
            (&["--no-cache"], false),
            // a full run for the sake of one crate's symbols is not the whole one
            (&["--debug", "-p", "x"], false),
        ] {
            assert_eq!(parse(line).mutants_asked(), asked, "{line:?}");
        }
        assert!(is_own_flag("--mutants"), "no cargo is given it");
        assert!(parse(&["--mutants"]).passed.is_empty());
    }

    #[test]
    fn every_spelling_of_a_package_is_a_package() {
        let i = parse(&[
            "-p",
            "a",
            "-pb",
            "--package",
            "c",
            "--package=d",
            "--exclude",
            "e",
            "--workspace",
        ]);
        assert_eq!(i.packages, vec!["a", "b", "c", "d"]);
        assert_eq!(i.exclude, vec!["e"]);
        assert!(i.workspace);
        assert!(i.passed.is_empty());
    }

    /// The partitions of one run share a flavour, and a partition of a features run
    /// does not share the plain one's.
    /// Only a filter or test arguments can miss; a partition that holds nothing is not
    /// one that missed.
    #[test]
    fn only_a_filter_or_test_arguments_count_as_asking_for_tests() {
        assert!(!parse(&[]).filtered());
        assert!(!parse(&["--partition", "count:2/2"]).filtered());
        assert!(!parse(&["--run-ignored", "all"]).filtered());
        assert!(parse(&["-E", "test(x)"]).filtered());
        assert!(parse(&["--", "name"]).filtered());
        assert!(parse(&["--partition", "count:2/2"]).narrowed());
    }

    #[test]
    fn every_partition_of_a_run_is_one_flavour() {
        let whole = parse(&["--features", "editor"]).flavour();
        for p in [
            &["--features", "editor", "--partition", "count:1/3"][..],
            &["--partition", "count:2/3", "--features", "editor"],
            &["--features", "editor", "--partition=hash:3/4"],
        ] {
            assert_eq!(parse(p).flavour(), whole, "{p:?}");
        }
        assert_ne!(parse(&["--partition", "count:1/3"]).flavour(), whole);
        assert_eq!(parse(&["--partition", "count:1/3"]).flavour(), "");
    }

    /// A name filter is a word of the line that is no flag and no flag's value. Naming
    /// tests changes nothing about what is compiled, so a run with names keeps its record
    /// where the run without them does, and no directory is named for the names.
    #[test]
    fn a_test_name_is_no_part_of_the_flavour() {
        let plain = parse(&[]).flavour();
        assert_eq!(parse(&["one"]).flavour(), plain);
        assert_eq!(parse(&["one", "two::three"]).flavour(), plain);
        let features = parse(&["--features", "editor"]).flavour();
        assert_eq!(parse(&["--features", "editor", "one"]).flavour(), features);
        assert_eq!(
            parse(&["one", "--features", "editor", "two"]).flavour(),
            features
        );
        assert_ne!(
            features, plain,
            "control: a features run keeps a flavour of its own"
        );
    }

    /// A bare name narrows the run and filters it. The words that carry a value are read by
    /// the table that splits the line, so the value of a flag, the profile and a partition
    /// included, whichever way it is written, is never mistaken for a name.
    #[test]
    fn a_test_name_narrows_and_filters() {
        for line in [&["one"][..], &["-p", "x", "one", "two"], &["--features", "editor", "one"]] {
            let i = parse(line);
            assert!(i.filtered(), "{line:?} asks for tests by name");
            assert!(i.narrowed(), "{line:?} runs part of a package");
        }
        // The controls: a value of a flag is no name.
        for line in [
            &["--features", "editor"][..],
            &["--cargo-profile", "release"],
            &["--cargo-profile=release"],
            &["--profile", "release"],
            &["--profile=release"],
            &["-j", "4"],
            &["--partition", "count:1/2", "--release"],
            &["--partition=hash:3/4"],
        ] {
            let i = parse(line);
            assert!(!i.filtered(), "{line:?} names no test");
        }
        assert!(!parse(&["--features", "editor"]).narrowed());
    }

    /// The flavour keeps a features run apart from a plain one, and does not
    /// care which packages were chosen.
    #[test]
    fn the_flavour_is_what_changes_the_build() {
        let a = parse(&["-p", "x", "--features", "editor"]).flavour();
        let b = parse(&["--features", "editor", "--workspace"]).flavour();
        assert_eq!(a, b);
        assert_ne!(a, parse(&[]).flavour());
    }

    #[test]
    fn filtersets_combine_and_narrow() {
        let i = parse(&["-E", "test(a)", "--filterset=test(b)"]);
        assert_eq!(i.filter.as_deref(), Some("(test(a)) | (test(b))"));
        assert!(i.narrowed());
        assert!(parse(&["--run-ignored", "all"]).narrowed());
    }

    /// Every spelling of the profile is kept as the one word, and the flag it was
    /// written as is remembered; a `--profile` with nothing after it is left to the
    /// runner to refuse, and the words after `--` are the test binaries'.
    #[test]
    fn the_profile_is_kept_as_one_word_whatever_it_was_written_as() {
        for (spelling, as_written) in [
            (&["--profile", "x"][..], "--profile"),
            (&["--profile=x"], "--profile"),
            (&["--cargo-profile", "x"], "--cargo-profile"),
            (&["--cargo-profile=x"], "--cargo-profile"),
        ] {
            let i = parse(spelling);
            assert_eq!(i.passed, vec!["--cargo-profile", "x"], "{spelling:?}");
            assert_eq!(i.profile_as.as_deref(), Some(as_written), "{spelling:?}");
        }
        let i = parse(&["--features", "a", "--profile", "x", "--release"]);
        assert_eq!(i.passed, vec![
            "--features",
            "a",
            "--cargo-profile",
            "x",
            "--release"
        ]);
        assert_eq!(parse(&["--profile"]).passed, vec!["--profile"]);
        let i = parse(&["--", "--profile", "x"]);
        assert_eq!(
            (i.passed.is_empty(), i.test_args, i.profile_as),
            (true, vec!["--profile".to_string(), "x".to_string()], None)
        );
        assert_eq!(
            parse(&["-P", "ci"]).passed,
            vec!["-P", "ci"],
            "nextest's own profile is not the cargo one"
        );
    }

    #[test]
    fn cheap_and_plain_are_modes_of_their_own() {
        assert_eq!(parse(&["--cheap"]).mode, Mode::Cheap);
        assert!(parse(&["--plain"]).plain);
    }

    #[test]
    fn a_bare_run_asks_for_no_symbols() {
        let i = parse(&[]);
        assert_eq!(i.debug, DebugAsk::default());
        assert!(!i.debug.asked());
    }

    /// `-p x --debug` is a crate asked about with symbols: it runs, passed or
    /// not, and the flag is none of cargo's.
    #[test]
    fn debug_on_a_named_crate_runs_it_in_full() {
        let i = parse(&["-p", "x", "--debug"]);
        assert!(i.debug.bare && i.debug.asked());
        assert_eq!(i.packages, vec!["x"]);
        assert_eq!(i.mode, Mode::Full);
        assert!(i.passed.is_empty(), "{:?}", i.passed);
        // Nothing is named, so what runs is still decided by what changed.
        assert_eq!(parse(&["--debug"]).mode, Mode::Changed);
    }

    #[test]
    fn debug_with_names_chooses_them_as_well() {
        let i = parse(&["--debug=a,b", "--debug=c"]);
        assert_eq!(i.debug.names, vec!["a", "b", "c"]);
        assert_eq!(i.packages, vec!["a", "b", "c"]);
        assert_eq!(i.mode, Mode::Full);
        assert!(!i.debug.bare);
        assert!(i.passed.is_empty());
        // A trailing comma and a space name nothing.
        assert_eq!(parse(&["--debug=a, ,"]).debug.names, vec!["a"]);
    }

    /// An explicit `--cheap` stays what it was written as.
    #[test]
    fn debug_does_not_widen_a_cheap_run() {
        assert_eq!(parse(&["--cheap", "-p", "x", "--debug"]).mode, Mode::Cheap);
    }

    #[test]
    fn no_debug_wins_over_an_earlier_ask_and_loses_to_a_later_one() {
        assert!(parse(&["--debug", "--no-debug"]).debug.off);
        assert!(!parse(&["--debug", "--no-debug"]).debug.asked());
        assert!(!parse(&["--no-debug", "--debug"]).debug.off);
        assert!(parse(&["--no-debug", "--debug"]).debug.asked());
        // It does not widen the run either.
        assert_eq!(parse(&["-p", "x", "--no-debug"]).mode, Mode::Changed);
    }

    /// A `--debug` after `--` is the test binary's, not ours, so it is neither
    /// taken here nor dropped from the command line by [`is_own_flag`]'s caller.
    #[test]
    fn a_debug_flag_after_the_separator_is_the_test_binarys() {
        let i = parse(&["--", "--debug"]);
        assert_eq!(i.test_args, vec!["--debug"]);
        assert!(!i.debug.asked());
    }

    #[test]
    fn benches_is_ours_and_is_off_unless_asked() {
        assert!(!parse(&[]).benches);
        assert!(parse(&["--benches"]).benches);
        assert!(parse(&["-p", "x", "--benches"]).benches);
        // After the separator it is the test binaries'.
        assert!(!parse(&["--", "--benches"]).benches);
    }

    /// The benches tree is selected like the members: what turns the members'
    /// selection or their cache off asks for it, and a named crate leaves it
    /// to `--benches`.
    #[test]
    fn what_runs_every_member_asks_for_the_benches_too() {
        assert!(!parse(&[]).benches_asked());
        assert!(!parse(&["--cheap"]).benches_asked());
        assert!(!parse(&["--plain"]).benches_asked());
        assert!(!parse(&["--debug"]).benches_asked());
        for a in [&["--benches"][..], &["--full"], &["--no-cache"], &["--full", "--no-cache"]] {
            assert!(parse(a).benches_asked(), "{a:?}");
        }
        // The last of `--full` and `--cheap` wins, as it does for the members.
        assert!(!parse(&["--full", "--cheap"]).benches_asked());
        assert!(parse(&["--cheap", "--full"]).benches_asked());
        // A named crate is about that crate, which `--debug` and `--full` do
        // not change, and only `--benches` overrides.
        for a in [
            &["-p", "x", "--full"][..],
            &["-p", "x", "--no-cache"],
            &["-p", "x", "--debug"],
            &["--debug=x"],
        ] {
            assert!(!parse(a).benches_asked(), "{a:?}");
        }
        assert!(parse(&["-p", "x", "--full", "--benches"]).benches_asked());
        // After the separator they are the test binaries'.
        assert!(!parse(&["--", "--full"]).benches_asked());
    }

    #[test]
    fn read_only_is_read_here_and_never_reaches_a_runner() {
        assert!(parse(&["--read-only"]).read_only);
        assert!(!parse(&["--plain"]).read_only);
        assert!(parse(&["--read-only"]).passed.is_empty());
        // After the separator it is a test binary's.
        assert!(!parse(&["--", "--read-only"]).read_only);
    }

    /// The verb's words are split as the table splits them: an attached value with `=` is the
    /// flag's value as the table reads it, and a word a valued flag takes is that flag's value and
    /// never a word of the verb's own.
    #[test]
    fn the_words_of_the_verb_are_split_by_the_table() {
        for line in [&["-p=foo"][..], &["-pfoo"], &["--package=foo"], &["-p", "foo"], &[
            "--package",
            "foo",
        ]] {
            assert_eq!(parse(line).packages, ["foo"], "{line:?}");
        }
        assert_eq!(parse(&["--exclude=x"]).exclude, ["x"]);
        assert_eq!(parse(&["-E=test(a)"]).filter.as_deref(), Some("test(a)"));
        let i = parse(&["--profile=ci"]);
        assert_eq!(i.passed, ["--cargo-profile", "ci"]);
        // A word a valued flag takes is its value, whatever it looks like.
        let i = parse(&["--features", "--full"]);
        assert_eq!(i.mode, Mode::Changed);
        assert_eq!(i.passed, ["--features", "--full"]);
        let i = parse(&["--target-dir", "--read-only"]);
        assert!(!i.read_only);
        assert_eq!(i.passed, ["--target-dir", "--read-only"]);
        // The control: the same words where no flag takes them are the verb's.
        assert_eq!(parse(&["--full"]).mode, Mode::Full);
        assert!(parse(&["--release", "--read-only"]).read_only);
        // An optional value followed by a flag is left to its flag, so cargo's own refusal reaches
        // the caller, and the flag after it is read.
        let i = parse(&["-p", "--read-only"]);
        assert!(i.packages.is_empty() && i.read_only);
        assert_eq!(i.passed, ["-p"]);
    }

    #[test]
    fn the_flags_read_here_are_the_flags_that_are_not_cargos() {
        for f in [
            "--full",
            "--cheap",
            "--no-cache",
            "--plain",
            "--debug",
            "--no-debug",
            "--benches",
            "--read-only",
            "--debug=a",
        ] {
            assert!(is_own_flag(f), "{f}");
        }
        for f in ["--features", "--release", "-p", "--debugger", "--debug-assertions", "x"] {
            assert!(!is_own_flag(f), "{f}");
        }
    }
}
