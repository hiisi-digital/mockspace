//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

fn args(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_string).collect()
}

fn told(line: &str) -> Call {
    of(&args(line))
}

#[test]
fn a_call_is_told_by_its_verb_and_what_makes_it_only_ask() {
    for line in [
        "status",
        "check",
        "search a word",
        "search",
        "--dir x status",
        "--engine /e search lock",
        "--scope core lints",
        "search --lint-only",
        "bench list",
        "bench --machine list",
        "panel status a",
        "data-refs verify",
        "data-refs status ns",
        "migrate round-filenames --dry-run",
        "test --read-only",
        "test -p a --read-only",
    ] {
        assert_eq!(told(line), Call::Query, "{line}");
    }
    for line in [
        "",
        "--strict",
        "lock",
        "--dir status",
        "--dir search lock",
        "--engine status",
        "bench",
        "bench run list",
        "panel seat status",
        "data-refs",
        "data-refs commit status",
        "data-refs update",
        "migrate round-filenames",
        "test",
        "test -- --read-only",
        "tickets search",
        "greet",
        "--generate-only",
        "register-drivers --global",
        "activate",
        "close --lint-only",
        "--lint-only --nuke --y",
        "--lint-only --nuke=docs",
    ] {
        assert_eq!(told(line), Call::Work, "{line}");
    }
    for line in ["--lint-only --commit", "rows-gate", "merge-registry a b c", "check-message"] {
        assert_eq!(told(line), Call::OfAHook, "{line}");
    }
    assert_eq!(told("--dir x deactivate"), Call::Deactivate);
}

#[test]
fn a_call_for_help_is_a_query_whatever_stands_beside_it() {
    for verb in [
        "",
        "lock",
        "activate",
        "deactivate",
        "close --auto-commit",
        "greet",
        "rows-gate",
        "--lint-only",
        "test -p a --",
    ] {
        for asks in ["--help", "-h", "-?", "help"] {
            assert_eq!(
                told(&format!("{verb} {asks}")),
                Call::Query,
                "{verb} {asks}"
            );
        }
    }
    // the words a hook hands over are nobody's question
    for line in [
        "check-message --file help",
        "check-message --command -h --tool x",
        "merge-registry a help",
    ] {
        assert_eq!(told(line), Call::OfAHook, "{line}");
    }
    // and neither is the value of a flag
    assert_eq!(told("--dir help lock"), Call::Work);
    // unless it starts with a dash, which leaves the flag without one
    for line in [
        "--engine -h lock",
        "lock --scope --help",
        "--scope --help",
        "lock --dir -h",
        "close --dir --help",
        "lock --cfg -?",
    ] {
        assert_eq!(told(line), Call::Query, "{line}");
    }
}

#[test]
fn every_help_spelling_is_recognised() {
    for arg in ["help", "--help", "-h", "-?"] {
        assert!(is_help(arg), "{arg} should ask for help");
    }
    for arg in ["lock", "--strict", "helper", "-x"] {
        assert!(!is_help(arg), "{arg} should not ask for help");
    }
}

#[test]
fn a_flag_that_takes_a_word_takes_one() {
    assert_eq!(
        words(&args("--dir a --scope status")).collect::<Vec<_>>(),
        ["--dir", "--scope"]
    );
    // a word that starts with a dash is no value, and is a flag that may take one itself
    assert_eq!(words(&args("--dir --dir a status")).collect::<Vec<_>>(), [
        "--dir", "--dir", "status"
    ]);
    assert_eq!(verb(&args("--dir a --scope b lock c")), Some("lock"));
    assert_eq!(verb(&args("--dir")), None);
}

#[test]
fn no_verb_is_two_things() {
    let mut all: Vec<&str> = QUERIES.iter().map(|(v, _)| *v).collect();
    all.extend(OF_A_HOOK);
    all.push(DEACTIVATE);
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), count);
}

#[test]
fn a_repository_cargo_checked_out_is_told_through_links_and_no_clone_is_one() {
    let tmp = crate::scratch::tempdir().unwrap();
    let base = tmp.path();
    let home = base.join("cargo");
    let checkout = home.join("git/checkouts/a/b");
    let source = home.join("registry/src/index/a-1.0.0");
    let clone = home.join("clone");
    for dir in [&checkout, &source, &clone, &home.join("git/checkouts-two/a")] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::os::unix::fs::symlink(&home, base.join("link")).unwrap();
    std::os::unix::fs::symlink(&checkout, base.join("into")).unwrap();
    // a home whose checkouts are kept on another disk
    std::fs::create_dir_all(base.join("other")).unwrap();
    std::os::unix::fs::symlink(home.join("git"), base.join("other/git")).unwrap();

    for home in [home.clone(), base.join("link"), base.join("other")] {
        assert!(is_checked_out_under(&checkout, &home), "{home:?}");
        assert!(
            is_checked_out_under(&base.join("into"), &home),
            "by a link: {home:?}"
        );
        assert!(
            !is_checked_out_under(&clone, &home),
            "a clone under the home: {home:?}"
        );
        assert!(
            !is_checked_out_under(&home, &home),
            "the home itself: {home:?}"
        );
        assert!(
            !is_checked_out_under(base, &home),
            "above the home: {home:?}"
        );
    }
    assert!(is_checked_out_under(&source, &home));
    assert!(
        !is_checked_out_under(&home.join("git/checkouts-two/a"), &home),
        "a name that begins alike"
    );
    // a home that is not there has no checkouts
    assert!(!is_checked_out_under(&clone, &base.join("none")));
}

#[test]
fn cargos_home_is_the_one_cargo_reads() {
    let os = |s: &str| Some(OsString::from(s));
    let home = |named, home| cargo_home(named, home, Path::new("/here"));
    assert_eq!(home(os("/c"), os("/h")), Some(PathBuf::from("/c")));
    assert_eq!(home(None, os("/h")), Some(PathBuf::from("/h/.cargo")));
    assert_eq!(
        home(os(""), os("/h")),
        Some(PathBuf::from("/h/.cargo")),
        "empty is unset"
    );
    assert_eq!(
        home(os("there"), os("/h")),
        Some(PathBuf::from("/here/there"))
    );
    assert_eq!(home(None, os("")), None);
    assert_eq!(home(None, None), None);
}

#[test]
fn every_query_is_one_as_it_is_given_out() {
    for words in queries() {
        assert_eq!(told(&words.join(" ")), Call::Query, "{words:?}");
    }
}
