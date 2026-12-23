//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[test]
fn a_trial_is_given_no_word_that_says_where_it_builds_or_what_it_prints() {
    let words = |line: &[&str]| line.iter().map(|w| w.to_string()).collect::<Vec<_>>();
    let line = words(&[
        "--features",
        "a",
        "--target-dir",
        "x",
        "--target-dir=y",
        "-q",
        "-vv",
        "--color=always",
        "--message-format",
        "json",
        "--no-fail-fast",
        "--max-fail=3",
        "--retries",
        "2",
        "--release",
    ]);
    assert_eq!(
        given(&line),
        words(&["--features", "a", "--retries", "2", "--release"])
    );
}
