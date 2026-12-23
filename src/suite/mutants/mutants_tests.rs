//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;
use crate::suite::args::parse;

#[test]
fn a_line_that_asks_for_a_part_of_the_tests_is_told() {
    for line in [&[][..], &["-p", "a"], &["--features", "x"], &["--release", "--full"]] {
        assert_eq!(narrowed(&parse(line)), None, "{line:?}");
    }
    for line in [&["name"][..], &["-E", "test(a)"], &["--", "--ignored"], &[
        "--partition",
        "count:1/2",
    ]] {
        let why = narrowed(&parse(line)).unwrap();
        assert!(why.contains("some of the tests"), "{line:?}: {why}");
    }
    for line in [&["--lib"][..], &["--test", "it"]] {
        let why = narrowed(&parse(line)).unwrap();
        assert!(why.contains("which targets"), "{line:?}: {why}");
    }
}

#[test]
fn a_line_that_runs_nothing_is_told() {
    let why = narrowed(&parse(&["--full", "--no-run"])).unwrap();
    assert!(why.contains("runs none"), "{why}");
}

#[test]
fn a_verdict_names_the_test_and_is_shown_by_one_thing_alone() {
    let test = || {
        Witness {
            target: witness::Target::Lib,
            test:   Some("a::holds".to_string()),
        }
    };
    let log = || PathBuf::from("log.txt");
    let shown = |features: Option<&str>| {
        Verdict::Shown(Shown {
            features: features.map(str::to_string),
            witness:  test(),
        })
    };
    assert_eq!(shown(None).to_string(), "by a::holds in the library");
    assert_eq!(
        shown(Some("a,b")).to_string(),
        "by a::holds in the library, with a,b"
    );
    for (verdict, counted) in [
        (shown(None), "shown"),
        (Verdict::NotShown(log()), "not shown"),
        (Verdict::DoesNotBuild(log()), "not judged"),
        (Verdict::Unsteady(test(), log()), "not judged"),
        (
            Verdict::NoControl(test(), "fails".to_string(), log()),
            "not judged",
        ),
        (Verdict::NotRun("why".to_string(), log()), "not judged"),
    ] {
        assert_eq!(verdict.counted(), counted, "{verdict:?}");
        // every line but a shown one is told by its capitals and points at a log
        assert_eq!(verdict.word() == "shown", counted == "shown");
        assert_eq!(
            verdict.to_string().contains("log.txt"),
            counted != "shown",
            "{verdict}"
        );
    }
}
