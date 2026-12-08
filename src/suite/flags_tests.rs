//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::process::Command;

use super::*;

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

/// What a tool's `--help` says of each flag: spelling to how it is read. An
/// option line is a short and a long spelling (`  -p, --package [<SPEC>]`), a
/// short alone (`  -Z <FLAG>`) or a long alone, six spaces in. What follows the
/// name says the arity: ` <X>` a value, ` [<X>]` an optional value, and `...`,
/// `[=<X>]` or nothing a flag with none to take as the next word. An
/// `[alias: --x]` after an option is one more spelling of it.
fn parse_help(help: &str) -> BTreeMap<String, Arity> {
    fn read(tail: &str) -> Arity {
        if tail.starts_with(" [<") {
            Arity::Optional
        } else if tail.starts_with(" <") {
            Arity::Value
        } else {
            Arity::Bare
        }
    }
    fn long(rest: &str) -> Option<(String, Arity)> {
        let rest = rest.strip_prefix("--")?;
        let n = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(rest.len());
        Some((format!("--{}", &rest[.. n]), read(&rest[n ..])))
    }
    let mut out = BTreeMap::new();
    let mut last = Arity::Bare;
    for line in help.lines() {
        if let Some(at) = line.find("[alias") {
            let list = line[at ..].split_once(": ").map_or("", |(_, l)| l);
            for a in list.trim_end_matches(']').split(',').map(str::trim) {
                if a.starts_with("--") {
                    out.insert(a.to_string(), last);
                }
            }
            continue;
        }
        let b = line.as_bytes();
        let found =
            if line.starts_with("      --") && b.get(6) == Some(&b'-') && b.get(8) != Some(&b' ') {
                long(&line[6 ..]).map(|(n, a)| (None, n, a))
            } else if line.starts_with("  -") && b.get(3).is_some_and(u8::is_ascii_alphabetic) {
                let short = &line[2 .. 4];
                if line[4 ..].starts_with(", ") {
                    long(&line[6 ..]).map(|(n, a)| (Some(short.to_string()), n, a))
                } else {
                    // A short alone, as `-Z <FLAG>`.
                    Some((Some(short.to_string()), String::new(), read(&line[4 ..])))
                }
            } else {
                None
            };
        if let Some((short, name, arity)) = found {
            if let Some(s) = short {
                out.insert(s, arity);
            }
            if !name.is_empty() {
                out.insert(name, arity);
            }
            last = arity;
        }
    }
    out
}

fn help_of(args: &[&str]) -> Option<String> {
    let o = Command::new("cargo").args(args).output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The flags in a help the table reads otherwise or lacks, and the table's that
/// the help lacks, each naming the flag and the side it is missing from.
fn differences(runner: Runner, tool: &str, help: &BTreeMap<String, Arity>) -> Vec<String> {
    let mut out = Vec::new();
    for (flag, a) in help {
        match arity(runner, flag) {
            Some(t) if t == *a => {},
            Some(t) => {
                out.push(format!(
                    "{tool}: `{flag}` is {a:?} in its help and {t:?} in the table"
                ))
            },
            None => {
                out.push(format!(
                    "{tool}: `{flag}` ({a:?}) is in its help and missing from the table"
                ))
            },
        }
    }
    for r in TABLE {
        let ours = match runner {
            Runner::Cargo => r.cargo,
            Runner::Nextest => r.nextest,
        };
        if ours.is_some() && !help.contains_key(r.flag) {
            out.push(format!(
                "{tool}: `{}` is in the table and missing from its help",
                r.flag
            ));
        }
    }
    out
}

/// The table is held to the help of the tools installed, both ways: a flag the
/// help lists that the table lacks or reads otherwise fails, and so does a flag
/// of the table the help lacks. Cargo is the toolchain's own and always there.
/// Where nextest is not installed its half is not made, and the test says which
/// rows are then checked against nothing.
#[test]
fn every_valued_flag_of_the_installed_tools_is_in_the_table_and_every_flag_in_it_is_one() {
    let cargo = parse_help(&help_of(&["test", "--help"]).expect("cargo test --help"));
    // The parser reads the shapes of the help: the six flags cargo writes with
    // an optional value, a flag that repeats, a short alone.
    for flag in ["-p", "--package", "--bin", "--example", "--test", "--bench", "--target"] {
        assert_eq!(
            cargo.get(flag),
            Some(&Arity::Optional),
            "{flag} is an optional value in cargo's help"
        );
    }
    assert_eq!(cargo.get("-Z"), Some(&Arity::Value));
    assert_eq!(cargo.get("--verbose"), Some(&Arity::Bare));
    let mut all = differences(Runner::Cargo, "cargo test", &cargo);

    match help_of(&["nextest", "run", "--help"]) {
        Some(help) => {
            let nextest = parse_help(&help);
            assert_eq!(nextest.get("--test-threads"), Some(&Arity::Value));
            assert_eq!(
                nextest.get("--jobs"),
                Some(&Arity::Value),
                "an alias is a spelling of its own"
            );
            assert_eq!(nextest.get("-P"), Some(&Arity::Value));
            assert!(
                nextest.values().all(|a| *a != Arity::Optional),
                "nextest's help writes no optional value"
            );
            let mut found = differences(Runner::Nextest, "cargo nextest run", &nextest);
            if !found.is_empty() {
                let v = help_of(&["nextest", "--version"]).unwrap_or_default();
                found.push(format!(
                    "installed: {}; the table was last compared against {NEXTEST_COMPARED_AGAINST}: bring the table to the version, or record the version",
                    v.lines().next().unwrap_or("unknown")
                ));
            }
            all.extend(found);
        },
        None => {
            let alone: Vec<&str> = TABLE
                .iter()
                .filter(|r| r.cargo.is_none() && r.nextest.is_some())
                .map(|r| r.flag)
                .collect();
            // Written to the process's own standard error and not through `eprintln!`, which the
            // test harness captures and drops for a test that passes.
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr().lock(),
                "cargo nextest is not installed here, so its half of the comparison is not made; \
                 the {} flags only nextest has are checked against nothing: {}",
                alone.len(),
                alone.join(" ")
            );
        },
    }
    assert!(
        all.is_empty(),
        "the table and the tools' help differ:\n{}",
        all.join("\n")
    );
}

/// The comparison itself fails on a table that is wrong, whatever the machine
/// has installed: the parser over a help text with each kind of difference.
#[test]
fn the_comparison_names_each_kind_of_difference() {
    let help = "Options:\n  -p, --package [<SPEC>]  Package\n      --brand-new <N>  A flag the table lacks\n      --locked  bare\n";
    let parsed = parse_help(help);
    assert_eq!(parsed.get("--brand-new"), Some(&Arity::Value));
    let d = differences(Runner::Cargo, "cargo test", &parsed).join("\n");
    assert!(
        d.contains("`--brand-new` (Value) is in its help and missing from the table"),
        "{d}"
    );
    assert!(
        d.contains("`--no-fail-fast` is in the table and missing from its help"),
        "{d}"
    );
    assert!(
        !d.contains("`--package`"),
        "an optional value is read as the table has it:\n{d}"
    );
    let wrong = parse_help("  -p, --package <SPEC>  Package\n");
    let d = differences(Runner::Cargo, "cargo test", &wrong).join("\n");
    assert!(
        d.contains("`--package` is Value in its help and Optional in the table"),
        "{d}"
    );
}

/// The part of the table `nextest list` accepts is the flags that choose what is
/// built or listed, with their values, and none of the flags that only shape a
/// run, which make that listing exit 2.
#[test]
fn the_flags_nextest_list_takes_are_the_part_of_the_table_that_builds_or_selects() {
    let line = words(
        "--features editor --release --no-capture --retries 2 -j 4 --test-threads 2 \
         --no-fail-fast --failure-output final --status-level fail --target-dir=out \
         --cargo-profile dev --locked --jobs 3 --message-format json --test x --target -Ffoo",
    );
    assert_eq!(
        for_listing(&line),
        words(
            "--features editor --release --target-dir=out --cargo-profile dev --locked --test x --target -Ffoo"
        )
    );
    for none in [
        "--jobs 2",
        "-j 2",
        "--package x",
        "--message-format json",
        "--retries 2",
        "--no-capture",
    ] {
        assert!(for_listing(&words(none)).is_empty(), "{none}");
    }
    let listed: Vec<&str> = TABLE.iter().filter(|r| r.lists).map(|r| r.flag).collect();
    for f in [
        "--features",
        "-F",
        "-Z",
        "--cargo-profile",
        "--target",
        "--target-dir",
        "--manifest-path",
        "--config",
        "--bin",
        "--test",
        "--example",
        "--bench",
        "--release",
        "-r",
        "--locked",
    ] {
        assert!(listed.contains(&f), "{f}");
    }
    for f in ["--jobs", "-j", "--message-format", "--retries", "--package", "--exclude"] {
        assert!(!listed.contains(&f), "{f}");
    }
}

/// A value is taken with its flag in every way either tool accepts one.
#[test]
fn a_flags_value_stays_with_it_in_every_spelling() {
    for r in TABLE {
        for runner in [Runner::Cargo, Runner::Nextest] {
            let Some(a) = arity(runner, r.flag) else { continue };
            if !takes_a_value(runner, r.flag) {
                continue;
            }
            let line = words(&format!("{} v after", r.flag));
            let w = width(&line, 0);
            assert_eq!(w, 2, "{} {a:?}: the next word is its value", r.flag);
            // `=` and the attached short form are one word.
            let eq = vec![format!("{}=v", r.flag)];
            assert_eq!(width(&eq, 0), 1, "{}=v", r.flag);
            if !r.flag.starts_with("--") {
                for attached in [format!("{}v", r.flag), format!("{}=2", r.flag)] {
                    let line = vec![attached.clone(), "after".to_string()];
                    assert_eq!(width(&line, 0), 1, "{attached}");
                    assert_eq!(
                        flag_of(&attached).map(|(row, att)| (row.flag, att)),
                        Some((r.flag, true)),
                        "{attached}"
                    );
                }
            }
        }
    }
    // A value of its own begins with `-` and is still the value.
    assert_eq!(width(&words("--features -x"), 0), 2);
}

/// An optional value is the next word where one follows and does not begin with
/// `-`; where none does, the flag stands alone and cargo's own refusal of it
/// reaches the caller.
#[test]
fn a_flag_with_an_optional_value_takes_the_next_word_only_where_it_is_one() {
    assert_eq!(width(&words("--test name"), 0), 2);
    assert_eq!(width(&words("--test --no-fail-fast"), 0), 1);
    assert_eq!(width(&words("--test"), 0), 1);
    assert_eq!(width(&words("-p name"), 0), 2);
    assert_eq!(width(&words("--target"), 0), 1);
    assert_eq!(width(&words("--target --release"), 0), 1);
    // A bare flag never takes the next word, and an unknown word is itself.
    assert_eq!(width(&words("--release name"), 0), 1);
    assert_eq!(width(&words("--not-a-flag name"), 0), 1);
}

/// What goes to a plain `cargo test` is what cargo reads: a word only nextest
/// reads is left out, with its value, and named.
#[test]
fn a_word_only_nextest_reads_is_left_out_of_a_plain_cargo_test_and_named() {
    let got = for_cargo(&words(
        "--features x --retries 2 --release --no-capture -P ci --test-threads 3 -j 4 --no-fail-fast",
    ));
    assert_eq!(
        got.kept,
        words("--features x --release -j 4 --no-fail-fast")
    );
    assert_eq!(got.left_out, vec![
        "--retries 2",
        "--no-capture",
        "-P ci",
        "--test-threads 3"
    ]);
    // Words after `--` are the test binaries' and are never read.
    let got = for_cargo(&words("--release -- --retries 2 --no-capture"));
    assert_eq!(got.kept, words("--release -- --retries 2 --no-capture"));
    assert!(got.left_out.is_empty());
    // A word the table does not know goes to cargo, which says what it thinks.
    assert_eq!(
        for_cargo(&words("--some-new-flag 1")).kept,
        words("--some-new-flag 1")
    );
    assert_eq!(nextest_only(&words("--fail-fast --release")), vec![
        "--fail-fast"
    ]);
}

/// The verb's own `--no-fail-fast` is left out wherever the caller said when to
/// stop, in a word of the runner it goes to, and only there.
#[test]
fn the_callers_stop_words_are_read_for_the_runner_they_go_to() {
    for w in ["--no-fail-fast", "--nff", "--fail-fast", "--ff", "--max-fail", "--max-fail=2"] {
        assert!(says_when_to_stop(Runner::Nextest, &words(w)), "{w}");
    }
    assert!(says_when_to_stop(Runner::Nextest, &words("--max-fail 1")));
    assert!(says_when_to_stop(
        Runner::Cargo,
        &words("--release --no-fail-fast")
    ));
    // Cargo has no other word for it, and the nextest ones go to it nowhere.
    for w in ["--fail-fast", "--max-fail 1", "--nff", "--release"] {
        assert!(!says_when_to_stop(Runner::Cargo, &words(w)), "{w}");
    }
    assert!(!says_when_to_stop(
        Runner::Nextest,
        &words("--release --retries 2")
    ));
    // After `--` the words are the test binaries'.
    assert!(!says_when_to_stop(
        Runner::Nextest,
        &words("--release -- --no-fail-fast")
    ));
    assert!(!says_when_to_stop(
        Runner::Cargo,
        &words("-- --no-fail-fast")
    ));
}
