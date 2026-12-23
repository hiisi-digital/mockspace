//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

fn mutant(value: &str) -> Mutant {
    Mutant {
        name:  "a_mutant".to_string(),
        value: Some(value.to_string()),
    }
}

/// Runs a wrapper script over a program that prints what it is called with.
fn called(script: &str, package: &str, args: &[&str]) -> String {
    let dir = mockspace_manifest::scratch::held();
    let file = dir.join("rustc");
    mockspace_manifest::write_executable(&file, script).unwrap();
    let out = Command::new(&file)
        .args(["printf", "[%s]"])
        .args(args)
        .env("CARGO_PKG_NAME", package)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_wrapper_adds_the_cfg_for_the_one_package() {
    let script = wrapper_script("probe", Some(&mutant("x")), None);
    let args = ["--crate-name", "a b", "$HOME"];
    assert_eq!(
        called(&script, "probe", &args),
        "[--crate-name][a b][$HOME][--cfg][a_mutant=\"x\"]"
    );
    assert_eq!(
        called(&script, "probes", &args),
        "[--crate-name][a b][$HOME]"
    );
    let control = wrapper_script("probe", None, None);
    assert_eq!(
        called(&control, "probe", &args),
        "[--crate-name][a b][$HOME]"
    );
}

#[test]
fn a_value_and_a_wrapper_of_the_callers_reach_the_shell_as_written() {
    let odd = "it's `x` $(y)";
    let script = wrapper_script("probe", Some(&mutant(odd)), None);
    assert_eq!(
        called(&script, "probe", &[]),
        format!("[--cfg][a_mutant=\"{odd}\"]")
    );
    let dir = mockspace_manifest::scratch::held().join("it's mine");
    std::fs::create_dir_all(&dir).unwrap();
    let mine = dir.join("wrap");
    mockspace_manifest::write_executable(&mine, "#!/bin/sh\nprintf 'mine '\nexec \"$@\"\n")
        .unwrap();
    for (m, says) in [(None, "mine [x]"), (Some(mutant("v")), "mine [x][--cfg][a_mutant=\"v\"]")] {
        let script = wrapper_script("probe", m.as_ref(), Some(mine.to_str().unwrap()));
        assert_eq!(called(&script, "probe", &["x"]), says);
    }
}

#[test]
fn the_environment_names_the_script_and_a_directory_of_the_trials_own() {
    let text = env_table(Path::new("/a \"b\"/rustc"), Path::new("/c/between-3"));
    let doc: toml_edit::DocumentMut = text.parse().unwrap();
    for (key, want) in
        [("RUSTC_WRAPPER", "/a \"b\"/rustc"), ("CARGO_BUILD_BUILD_DIR", "/c/between-3")]
    {
        assert_eq!(doc["env"][key]["value"].as_str(), Some(want), "{key}");
        assert_eq!(doc["env"][key]["force"].as_bool(), Some(true), "{key}");
    }
}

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
