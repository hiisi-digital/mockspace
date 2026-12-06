//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeSet;

use super::*;
use crate::suite::args::{DebugAsk, parse};

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// What `decide` says for a command line, over members `a b c`, of which
/// `running` run and `failed` failed last time.
fn crates(args: &[&str], running: Option<&[&str]>, failed: &[&str]) -> BTreeMap<String, Reason> {
    let inv = parse(args);
    let members = names(&["a", "b", "c"]);
    let running = running.map(names);
    decide(&TestSettings::default(), &Basis {
        ask:      &inv.debug,
        packages: &inv.packages,
        members:  Some(&members),
        running:  running.as_deref(),
        failed:   &set(failed),
    })
    .crates
}

fn of(v: &[(&str, Reason)]) -> BTreeMap<String, Reason> {
    v.iter().map(|(c, r)| (c.to_string(), *r)).collect()
}

/// The default needs nothing: lean is the default, and only a failure or a
/// name changes that.
#[test]
fn a_clean_run_asks_for_no_symbols() {
    assert!(crates(&[], Some(&["a", "b"]), &[]).is_empty());
}

#[test]
fn a_crate_that_failed_last_time_and_runs_has_symbols() {
    assert_eq!(
        crates(&[], Some(&["a", "b"]), &["b"]),
        of(&[("b", Reason::Failed)])
    );
}

/// A failed crate this run does not build tests for would be a rebuild of it
/// and its dependents for nothing.
#[test]
fn a_crate_that_failed_but_does_not_run_has_none() {
    assert!(crates(&[], Some(&["a"]), &["b"]).is_empty());
}

/// Under plain `cargo test` what runs is not known, so what failed counts.
#[test]
fn under_plain_cargo_test_what_failed_counts_wherever_it_is() {
    assert_eq!(crates(&[], None, &["b"]), of(&[("b", Reason::Failed)]));
}

/// A name that is no member is no crate: a profile spec matching nothing is
/// a warning on every build.
#[test]
fn a_failure_recorded_for_a_crate_that_is_gone_is_dropped() {
    assert!(crates(&[], None, &["gone"]).is_empty());
    assert!(crates(&["--debug=gone"], None, &[]).is_empty());
}

#[test]
fn a_named_crate_has_symbols_and_is_named_not_failed() {
    assert_eq!(
        crates(&["--debug=a"], Some(&["a"]), &["a"]),
        of(&[("a", Reason::Named)])
    );
    assert_eq!(
        crates(&["-p", "b", "--debug"], Some(&["b"]), &[]),
        of(&[("b", Reason::Named)])
    );
}

/// A bare `--debug` with `-p` is those crates; the failed one beside them
/// is still a failed one.
#[test]
fn bare_debug_with_p_is_the_packages_named_and_a_failure_is_added() {
    assert_eq!(
        crates(&["-p", "a", "--debug"], Some(&["a", "b"]), &["b"]),
        of(&[("a", Reason::Named), ("b", Reason::Failed)])
    );
}

/// With nothing named, a bare `--debug` is every crate that runs, and not the
/// members that do not.
#[test]
fn bare_debug_alone_is_everything_that_runs() {
    assert_eq!(
        crates(&["--debug"], Some(&["a", "c"]), &[]),
        of(&[("a", Reason::Named), ("c", Reason::Named)])
    );
    // Where what runs is not known, every member.
    assert_eq!(crates(&["--debug"], None, &[]).len(), 3);
}

#[test]
fn no_debug_is_no_symbols_even_for_a_failure_or_a_name() {
    assert!(crates(&["--debug=a", "--no-debug"], Some(&["a", "b"]), &["b"]).is_empty());
    assert!(crates(&["--no-debug"], Some(&["a", "b"]), &["b"]).is_empty());
}

#[test]
fn a_bare_debug_with_no_workspace_is_symbols_everywhere() {
    let inv = parse(&["--debug"]);
    let s = decide(&TestSettings::default(), &Basis {
        ask:      &inv.debug,
        packages: &[],
        members:  None,
        running:  None,
        failed:   &set(&[]),
    });
    assert!(s.everywhere);
    assert!(s.line().unwrap().contains("every crate"));
}

#[test]
fn the_plan_says_which_crates_and_why() {
    let s = decide(&TestSettings::default(), &Basis {
        ask:      &parse(&["-p", "a", "--debug"]).debug,
        packages: &names(&["a"]),
        members:  Some(&names(&["a", "b"])),
        running:  Some(&names(&["a", "b"])),
        failed:   &set(&["b"]),
    });
    let line = s.line().unwrap();
    assert!(
        line.contains("symbols for a (asked for), b (failed last run)"),
        "{line}"
    );
    assert!(
        line.contains("every other crate is built without debug info"),
        "{line}"
    );
    let none = decide(&TestSettings::default(), &Basis {
        ask:      &DebugAsk::default(),
        packages: &[],
        members:  Some(&names(&["a"])),
        running:  Some(&names(&["a"])),
        failed:   &set(&[]),
    });
    let line = none.line().unwrap();
    assert!(!line.contains("symbols for"), "{line}");
    assert!(line.contains("no crate needs symbols"), "{line}");
}

/// A clone that is not lean has nothing to say about it unless a crate is named.
#[test]
fn a_clone_that_is_not_lean_says_nothing_of_the_default() {
    let s = TestSettings {
        lean: false,
        ..TestSettings::default()
    };
    let none = decide(&s, &Basis {
        ask:      &DebugAsk::default(),
        packages: &[],
        members:  Some(&names(&["a"])),
        running:  Some(&names(&["a"])),
        failed:   &set(&[]),
    });
    assert_eq!(none.line(), None);
}

fn write(p: &std::path::Path, t: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, t).unwrap();
}

fn no_env(_: &str) -> bool {
    false
}

/// A cargo config that sets debug info for the profile, wherever up the tree or
/// in `CARGO_HOME` it is, is found, and one that sets none, or is no config at
/// all, is not: the control for every empty answer here.
#[test]
fn a_cargo_config_that_sets_debug_info_is_found_wherever_cargo_reads_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let mock = root.join("repo/mock");
    std::fs::create_dir_all(&mock).unwrap();
    let home = root.join("home");

    // Nothing anywhere: nothing found, and the dirs were really looked in.
    let dirs = config_dirs(&mock, Some(home.clone()));
    assert!(dirs.contains(&root.join("repo/mock/.cargo")));
    assert!(dirs.contains(&root.join("repo/.cargo")));
    assert_eq!(dirs.last(), Some(&home));
    assert!(settings_in_the_way(&dirs, &["dev", "test"], &no_env).is_empty());

    write(
        &home.join("config.toml"),
        "[profile.dev]\ndebug = \"line-tables-only\"\n",
    );
    write(
        &root.join("repo/.cargo/config.toml"),
        "[profile.test]\ndebug = 2\n",
    );
    write(
        &root.join("repo/mock/.cargo/config.toml"),
        "[profile.release]\ndebug = true\n[build]\njobs = 2\n",
    );
    let found = settings_in_the_way(&dirs, &["dev", "test"], &no_env);
    let keys: Vec<(&str, Option<&str>)> = found
        .iter()
        .map(|f| (f.key.as_str(), f.value.as_deref()))
        .collect();
    // Nearest first, as cargo merges them; a profile not built is not reported.
    assert_eq!(keys, vec![
        ("profile.test.debug", Some("2")),
        ("profile.dev.debug", Some("\"line-tables-only\"")),
    ]);
    assert_eq!(
        found[1].file.as_deref(),
        Some(home.join("config.toml").as_path())
    );
    // The older file name is read when there is no `config.toml`.
    write(
        &root.join("repo/mock/.cargo/config"),
        "[profile.dev]\ndebug = 1\n",
    );
    std::fs::remove_file(root.join("repo/mock/.cargo/config.toml")).unwrap();
    let found = settings_in_the_way(&dirs, &["dev"], &no_env);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].value.as_deref(), Some("1"));
}

#[test]
fn a_setting_for_one_package_is_found_and_a_file_that_does_not_parse_is_not() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let d = tmp.path().join("one");
    write(
        &d.join("config.toml"),
        "[profile.dev.package.x]\ndebug = 2\n[profile.dev.package.\"*\"]\nopt-level = 3\n",
    );
    let found = settings_in_the_way(std::slice::from_ref(&d), &["dev"], &no_env);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].key, "profile.dev.package.x.debug");
    write(&d.join("config.toml"), "[profile.dev\ndebug = 2\n");
    assert!(settings_in_the_way(&[d], &["dev"], &no_env).is_empty());
}

/// The environment is named, never read: its value is nobody's business here.
#[test]
fn the_environment_is_named_and_its_value_is_never_read() {
    let env = |v: &str| v == "CARGO_PROFILE_DEV_DEBUG" || v == "CARGO_PROFILE_MY_CI_DEBUG";
    let found = settings_in_the_way(&[], &["dev", "test", "my-ci"], &env);
    let keys: Vec<&str> = found.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, vec![
        "CARGO_PROFILE_DEV_DEBUG",
        "CARGO_PROFILE_MY_CI_DEBUG"
    ]);
    assert!(found.iter().all(|f| f.file.is_none() && f.value.is_none()));
    let said = notes(&found);
    assert_eq!(said.len(), 1, "one note for the environment: {said:?}");
    assert!(
        said[0].contains(
            "the environment sets CARGO_PROFILE_DEV_DEBUG and CARGO_PROFILE_MY_CI_DEBUG;"
        ),
        "{said:?}"
    );
}

#[test]
fn a_note_names_the_file_the_settings_and_what_the_run_does() {
    let f = Found {
        file:  Some(std::path::PathBuf::from("/root/.cargo/config.toml")),
        key:   "profile.dev.debug".to_string(),
        value: Some("\"line-tables-only\"".to_string()),
    };
    let g = Found {
        key: "profile.test.debug".to_string(),
        value: Some("2".to_string()),
        ..f.clone()
    };
    let other = Found {
        file: Some(std::path::PathBuf::from("/w/.cargo/config.toml")),
        ..f.clone()
    };
    let said = notes(&[f, g, other]);
    // One note for a file whatever the number of profiles it sets, so a run
    // does not repeat itself.
    assert_eq!(said.len(), 2, "{said:?}");
    let text = &said[0];
    assert!(
        text.contains(
            "/root/.cargo/config.toml sets profile.dev.debug = \"line-tables-only\" and profile.test.debug = 2;"
        ),
        "{text}"
    );
    assert!(
        said[1].contains("/w/.cargo/config.toml sets profile.dev.debug"),
        "{said:?}"
    );
    assert!(text.contains("edits nothing"), "{text}");
    assert!(notes(&[]).is_empty());
    assert!(text.contains("lean = false"), "{text}");
}

#[test]
fn a_config_of_the_callers_that_sets_debug_is_noticed_in_either_spelling() {
    let words = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(passes_own_debug(&words(&[
        "--config",
        "profile.dev.debug=2"
    ])));
    assert!(passes_own_debug(&words(&[
        "--features",
        "x",
        "--config=profile.test.debug=1"
    ])));
    // The controls: other configs, and a config word that is not a value.
    assert!(!passes_own_debug(&words(&["--config", "build.jobs=2"])));
    assert!(!passes_own_debug(&words(&["--features", "profile.debug"])));
    assert!(!passes_own_debug(&words(&["--config"])));
}

/// A name beats a star and a profile-wide setting, so a package outside the
/// workspace that a manifest or a cargo config names for itself is found, in
/// either, under either profile. A member is not one, a star is not one, and a
/// package table with no `debug` in it is not one: the controls.
#[test]
fn packages_outside_the_workspace_that_something_names_are_found() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = tmp.path().join("cfg");
    write(
        &dir.join("config.toml"),
        "[profile.test.package.fromconfig]\ndebug = 2\n\
         [profile.dev.package.\"*\"]\ndebug = 2\n\
         [profile.dev.package.member]\ndebug = 2\n\
         [profile.dev.package.noisy]\nopt-level = 3\n\
         [profile.release.package.notbuilt]\ndebug = 2\n",
    );
    let manifest = tmp.path().join("Cargo.toml");
    write(
        &manifest,
        "[workspace]\n[profile.dev.package.\"other@1.0.0\"]\ndebug = 1\n\
         [profile.dev.package.frommanifest]\ndebug = 2\n",
    );
    let members = names(&["member"]);
    let got = pinned_packages(
        std::slice::from_ref(&dir),
        &manifest,
        &["dev", "test"],
        Some(&members),
    );
    assert_eq!(got, set(&["fromconfig", "frommanifest", "other@1.0.0"]));
    // Where the workspace could not be read, a member's name stays.
    let got = pinned_packages(std::slice::from_ref(&dir), &manifest, &["dev"], None);
    assert!(got.contains("member"), "{got:?}");
    // No file anywhere is no name.
    assert!(pinned_packages(&[], &tmp.path().join("none.toml"), &["dev"], None).is_empty());
}

/// A package a root manifest pins is found where the workspace's manifest is the root's, which is
/// the one cargo takes profiles from, and not where the mock directory's own is asked for.
#[test]
fn inspect_reads_the_profile_pins_of_the_manifest_it_is_given() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = tmp.path().join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let root = tmp.path().join("Cargo.toml");
    write(
        &root,
        "[workspace]\nmembers = [\"mock/crates/*\"]\n[profile.dev.package.pinned-by-root]\ndebug = 2\n",
    );
    let pins = |manifest: &Path| {
        let members = names(&["member"]);
        let mut symbols = decide(&TestSettings::default(), &Basis {
            ask:      &parse(&[]).debug,
            packages: &[],
            members:  Some(&members),
            running:  None,
            failed:   &set(&[]),
        });
        inspect(
            &TestSettings::default(),
            &mock,
            manifest,
            "dev",
            &[],
            Some(&names(&["member"])),
            &mut symbols,
        );
        symbols.pinned
    };
    assert!(pins(&root).contains("pinned-by-root"));
    assert!(
        !pins(&mock.join("Cargo.toml")).contains("pinned-by-root"),
        "a manifest nobody named was read"
    );
}

fn env_of<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name: &str| {
        vars.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

/// `-g`, and `-C debuginfo=` at anything but none, in each spelling and each
/// variable cargo reads; `-C debuginfo=0` and flags that are none of it are the
/// controls.
#[test]
fn rustflags_that_give_debug_info_are_found_in_the_environment() {
    for (var, value) in [
        ("RUSTFLAGS", "-g"),
        ("RUSTFLAGS", "-C opt-level=1 -C debuginfo=2"),
        ("RUSTFLAGS", "-Cdebuginfo=1"),
        ("RUSTFLAGS", "-C debuginfo=line-tables-only"),
        ("CARGO_ENCODED_RUSTFLAGS", "-C\u{1f}debuginfo=2"),
        ("CARGO_BUILD_RUSTFLAGS", "-g"),
    ] {
        let found = rustflags_with_debug(&[], &env_of(&[(var, value)]));
        assert_eq!(found.len(), 1, "{var}={value}");
        assert_eq!(found[0].key, var);
        // The value is the environment's, and is never kept.
        assert_eq!(found[0].value, None);
        assert_eq!(found[0].file, None);
    }
    for (var, value) in [
        ("RUSTFLAGS", ""),
        ("RUSTFLAGS", "-C debuginfo=0"),
        ("RUSTFLAGS", "-Cdebuginfo=none"),
        ("RUSTFLAGS", "-C opt-level=1 --cfg x"),
        ("RUSTFLAGS", "-Zdebug-info-for-profiling"),
        ("CARGO_ENCODED_RUSTFLAGS", "-C\u{1f}debuginfo=0"),
    ] {
        assert!(
            rustflags_with_debug(&[], &env_of(&[(var, value)])).is_empty(),
            "{var}={value}"
        );
    }
}

/// Cargo takes one source, so a variable that is set says what the flags are
/// and a config under it is not read: `RUSTFLAGS` with none of it hides a
/// config that has `-g`, and the variable that wins is the one named.
#[test]
fn one_source_of_rustflags_wins_as_cargo_has_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = tmp.path().join("cfg");
    write(&dir.join("config.toml"), "[build]\nrustflags = [\"-g\"]\n");
    let dirs = std::slice::from_ref(&dir);
    assert_eq!(rustflags_with_debug(dirs, &env_of(&[])).len(), 1);
    assert!(rustflags_with_debug(dirs, &env_of(&[("RUSTFLAGS", "--cfg x")])).is_empty());
    let found = rustflags_with_debug(
        dirs,
        &env_of(&[("RUSTFLAGS", "--cfg x"), ("CARGO_ENCODED_RUSTFLAGS", "-g")]),
    );
    assert_eq!(found[0].key, "CARGO_ENCODED_RUSTFLAGS");
    assert_eq!(found.len(), 1);
}

#[test]
fn rustflags_in_a_cargo_config_are_found_by_key_and_file() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = tmp.path().join("cfg");
    write(
        &dir.join("config.toml"),
        "[build]\nrustflags = [\"-C\", \"debuginfo=2\"]\n\
         [target.x86_64-unknown-linux-gnu]\nrustflags = \"-g -C opt-level=1\"\n\
         [target.'cfg(unix)']\nrustflags = [\"-C\", \"debuginfo=0\"]\n\
         [target.other]\nlinker = \"cc\"\n",
    );
    let found = rustflags_with_debug(std::slice::from_ref(&dir), &env_of(&[]));
    let keys: Vec<&str> = found.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(keys, vec![
        "build.rustflags",
        "target.x86_64-unknown-linux-gnu.rustflags"
    ]);
    assert_eq!(
        found[0].file.as_deref(),
        Some(dir.join("config.toml").as_path())
    );
    let said = rustflag_notes(&found);
    assert_eq!(said.len(), 1, "one note for the file: {said:?}");
    assert!(said[0].contains("does not override rustflags"), "{said:?}");
    assert!(said[0].contains("build.rustflags = ["), "{said:?}");
}

/// Under rustflags that give debug info the plan stops saying the rest is lean,
/// whatever it says otherwise.
#[test]
fn the_plan_does_not_claim_lean_under_rustflags_that_give_debug_info() {
    let mut s = decide(&TestSettings::default(), &Basis {
        ask:      &parse(&["-p", "a", "--debug"]).debug,
        packages: &names(&["a"]),
        members:  Some(&names(&["a", "b"])),
        running:  Some(&names(&["a"])),
        failed:   &set(&[]),
    });
    let said = s.line().unwrap();
    assert!(
        said.contains("every other crate is built without debug info"),
        "{said}"
    );
    s.rustflags = true;
    let said = s.line().unwrap();
    assert_eq!(said, "    debug    symbols for a (asked for)");
    s.crates.clear();
    assert_eq!(s.line().unwrap(), "    debug    no crate needs symbols");
    s.off = true;
    assert!(!s.line().unwrap().contains("a failed one included"));
    // The same line in no rustflags says it all.
    s.rustflags = false;
    assert!(s.line().unwrap().contains("a failed one included"));
}
