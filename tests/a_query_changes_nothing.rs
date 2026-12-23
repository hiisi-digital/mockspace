//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A query changes nothing, and a verb asked for its help only answers.
//!
//! Every call runs the real engine in a clone it has not run in, with a round open, and what the
//! clone, its git directory and the home hold is read before and after. The subcommands come from the
//! engine's own listing and the queries from the list the launcher and the engine share, so one added
//! later is in these tests with no edit of them.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Output;

use common::{BIN, Repo, write};

/// A clone nothing has run in, with a round open in DOC and a row of the registry.
fn clone() -> Repo {
    let r = Repo::untouched();
    r.git(&["config", "user.name", "t"]);
    r.git(&["config", "user.email", "t@example.com"]);
    r.git(&["config", "commit.gpgsign", "false"]);
    // `check` starts `cargo mock` for its lints, which is this build and not the machine's launcher
    common::write_executable(
        &r.shims.join("cargo"),
        "#!/bin/sh\n[ \"$1\" = mock ] || exec \"$REAL_CARGO\" \"$@\"\nshift\nexec \"$MOCKSPACE_BIN\" --dir \"$(git rev-parse --show-toplevel)/mock\" \"$@\"\n",
    );
    write(
        &r.root.join("mock/mockspace.toml"),
        "project_name = \"fixture\"\ncrate_prefix = \"fixture\"\n\n\
         [[registry.namespace]]\nkey = \"spike\"\ntitle = \"Spikes\"\ndescription = \"A spike.\"\n\n\
         [[registry.namespace.field]]\nname = \"question\"\ntype = \"string\"\nrequired = true\n\
         description = \"What it answers.\"\n",
    );
    write(
        &r.root.join("mock/registry/a.toml"),
        "[[spike]]\nid = \"first_one\"\nquestion = \"a\"\n",
    );
    write(&r.root.join("mock/ALPHA.md.tmpl"), "one\n");
    write(&r.root.join(".gitignore"), "target/\n");
    let rounds = r.root.join("mock/design_rounds");
    write(&rounds.join("202612230000-aaaa_topic.a.md"), "# a\n");
    write(
        &rounds.join("202612230000-aaaa_changelist.doc.md"),
        "# Doc changelist: a\n",
    );
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "chore: start"]);
    r
}

/// Every file under `at` with its bytes and every directory, but what a build leaves. The hooks the
/// engine writes beside the builds are read.
fn held(at: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut all = BTreeMap::new();
    let mut left = vec![at.to_path_buf()];
    while let Some(dir) = left.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                if path.file_name().is_some_and(|n| n == "target") {
                    left.extend(Some(path.join("hooks")).filter(|h| h.is_dir()));
                    continue;
                }
                all.insert(path.clone(), None);
                left.push(path);
            } else {
                all.insert(path.clone(), Some(std::fs::read(&path).unwrap_or_default()));
            }
        }
    }
    all
}

/// The clone with its git directory, and the home. git writes the index again when it is asked for a
/// status, with the times it has read, so the index is told by what it lists.
fn state(r: &Repo) -> (BTreeMap<PathBuf, Option<Vec<u8>>>, String) {
    let index = r.git(&["ls-files", "-s"]);
    let mut all = held(&r.root);
    all.extend(held(&r.home));
    all.remove(&r.root.join(".git/index"));
    // what a lint found is kept for the next run in a cache, which is nobody's configuration
    let cache = r.home.join(".cache");
    all.retain(|path, _| !path.starts_with(&cache));
    (all, index)
}

/// The names that differ, for a failure to say.
fn changed(
    before: &BTreeMap<PathBuf, Option<Vec<u8>>>,
    after: &BTreeMap<PathBuf, Option<Vec<u8>>>,
) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = before
        .keys()
        .chain(after.keys())
        .filter(|k| before.get(*k) != after.get(*k))
        .cloned()
        .collect();
    all.sort();
    all.dedup();
    all
}

/// The engine as a person has it, from inside the mock directory, where it finds the project.
fn engine(r: &Repo, args: &[&str]) -> Output {
    let out = r
        .cmd(BIN)
        .current_dir(r.root.join("mock"))
        .args(args)
        .output()
        .unwrap();
    // a call that finds no project changes nothing for that reason alone
    assert!(
        !said(&out).contains("no mockspace.toml found"),
        "{args:?}: {}",
        said(&out)
    );
    out
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The subcommands, from the listing a person reads.
fn subcommands(r: &Repo) -> Vec<String> {
    let out = engine(r, &["--help"]);
    let text = String::from_utf8(out.stdout).unwrap();
    let list = text.split("SUBCOMMANDS\n").nth(1).unwrap();
    let list = list.split("\n\n").next().unwrap();
    let names: Vec<String> = list
        .lines()
        .map(|l| l.split_whitespace().next().unwrap().to_string())
        .collect();
    assert!(
        ["lock", "close", "activate", "help"]
            .iter()
            .all(|n| names.iter().any(|m| m == n)),
        "the listing is read: {names:?}"
    );
    names
}

#[test]
fn a_plain_run_changes_the_clone_the_queries_leave_alone() {
    // The control for every test below: the same clone, read the same way.
    let r = clone();
    let (before, _) = state(&r);
    let out = engine(&r, &["--generate-only"]);
    assert!(out.status.success(), "{}", said(&out));
    let (after, _) = state(&r);
    let names = changed(&before, &after);
    for part in [".git/config", "docs/ALPHA.md", ".taplo.toml", "mock/target/hooks/pre-commit"] {
        assert!(names.contains(&r.root.join(part)), "{part}: {names:?}");
    }
    assert!(
        names.iter().any(|n| n.starts_with(&r.home)),
        "the durable hooks: {names:?}"
    );
}

#[test]
fn every_subcommand_asked_for_its_help_prints_its_entry_and_changes_nothing() {
    let r = clone();
    let (before, index) = state(&r);
    for name in subcommands(&r) {
        for flag in ["--help", "-h", "-?"] {
            let out = engine(&r, &[&name, flag]);
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            assert_eq!(out.status.code(), Some(0), "{name} {flag}: {}", said(&out));
            if name == "help" {
                assert!(stdout.contains("SUBCOMMANDS"), "{name} {flag}: {stdout}");
            } else {
                let entry = String::from_utf8(engine(&r, &["help", &name]).stdout).unwrap();
                assert!(entry.contains(&format!("mock {name}")), "{entry}");
                assert_eq!(stdout, entry, "{name} {flag}");
            }
            let (after, listed) = state(&r);
            assert_eq!(
                changed(&before, &after),
                Vec::<PathBuf>::new(),
                "{name} {flag}"
            );
            assert_eq!(listed, index, "{name} {flag}: the index");
        }
    }
}

#[test]
fn a_verb_that_acts_is_asked_and_not_run_with_words_of_its_own_beside_the_flag() {
    let r = clone();
    let (before, index) = state(&r);
    for line in [
        "lock --auto-commit --help",
        "close --take x.md -h",
        "archive --help",
        "clean -h",
        "migrate round-filenames --help",
        "rename-round 202612230000-aaaa --help",
        "activate --help",
        "register-drivers --global --help",
        "--dir . lock -h",
        "lock help",
    ] {
        let words: Vec<&str> = line.split(' ').collect();
        let out = engine(&r, &words);
        assert_eq!(out.status.code(), Some(0), "{line}: {}", said(&out));
        let (after, listed) = state(&r);
        assert_eq!(changed(&before, &after), Vec::<PathBuf>::new(), "{line}");
        assert_eq!(listed, index, "{line}: the index");
    }
}

/// What a query is given beside the words that make it one, where it needs more.
fn rest_of(query: &[&str]) -> &'static [&'static str] {
    match query {
        ["query"] => &["spike"],
        ["links"] => &["spike::first_one"],
        ["migrate", _] => &["round-filenames"],
        ["data-refs", "paired"] => &["HEAD"],
        _ => &[],
    }
}

#[test]
fn every_query_leaves_the_clone_and_the_home_as_they_were() {
    let queries = mockspace_manifest::call::queries();
    assert!(queries.len() > 15, "{queries:?}");
    for query in queries {
        // `migrate` reads its name first, and the flag that makes it a query stands anywhere
        let mut words = query.clone();
        words.extend(rest_of(&query));
        let r = clone();
        let (before, index) = state(&r);
        let out = engine(&r, &words);
        // a query may have nothing to answer in so small a clone, and says so; it is none that is not known
        assert!(
            !said(&out).contains("is not a subcommand") || query == ["search"],
            "{words:?}: {}",
            said(&out)
        );
        let (after, listed) = state(&r);
        let names: Vec<PathBuf> = changed(&before, &after)
            .into_iter()
            // cargo's own lockfile, which `check` and the tests have it write where there is none
            .filter(|n| *n != r.root.join("mock/Cargo.lock"))
            .collect();
        assert_eq!(names, Vec::<PathBuf>::new(), "{words:?}: {}", said(&out));
        assert_eq!(listed, index, "{words:?}: the index");
    }
}

#[test]
fn status_says_what_is_and_activate_works_where_nothing_has_run() {
    let r = clone();
    let out = engine(&r, &["status"]);
    assert!(said(&out).contains("inactive"), "{}", said(&out));
    let out = engine(&r, &["activate"]);
    assert!(out.status.success(), "{}", said(&out));
    assert!(r.root.join("mock/target/hooks/pre-commit").is_file());
    let out = engine(&r, &["status"]);
    assert!(said(&out).contains("hooks: active"), "{}", said(&out));
    // and what it set is taken away again, with nothing set up in front of it
    let out = engine(&r, &["deactivate"]);
    assert!(out.status.success(), "{}", said(&out));
    let out = engine(&r, &["status"]);
    assert!(said(&out).contains("inactive"), "{}", said(&out));
}

#[test]
fn nothing_runs_in_a_repository_cargo_checked_out_but_what_takes_the_gate_off() {
    let r = clone();
    let base = r.root.parent().unwrap().to_path_buf();
    let checkouts = base.join("cargo/git/checkouts/name");
    std::fs::create_dir_all(&checkouts).unwrap();
    let there = Repo {
        _dir:  mockspace_manifest::scratch::tempdir().unwrap(),
        root:  checkouts.join("0abc123"),
        home:  r.home.clone(),
        shims: r.shims.clone(),
    };
    std::fs::rename(&r.root, &there.root).unwrap();
    let run = |args: &[&str]| {
        there
            .cmd(BIN)
            .current_dir(there.root.join("mock"))
            .env("CARGO_HOME", base.join("cargo"))
            .args(args)
            .output()
            .unwrap()
    };
    let (before, index) = state(&there);
    for line in [
        "",
        "status",
        "search a",
        "check",
        "lock",
        "activate",
        "--lint-only --commit",
        "--generate-only",
        "data-refs instantiate",
        "register-drivers --global",
        "greet",
    ] {
        let words: Vec<&str> = line.split(' ').filter(|w| !w.is_empty()).collect();
        let out = run(&words);
        assert!(!out.status.success(), "{line}: {}", said(&out));
        assert!(
            said(&out).contains("cargo checked out for itself"),
            "{line}: {}",
            said(&out)
        );
        let (after, listed) = state(&there);
        assert_eq!(changed(&before, &after), Vec::<PathBuf>::new(), "{line}");
        assert_eq!(listed, index, "{line}: the index");
    }
    // the control: the same clone where the home of cargo is another
    let out = there
        .cmd(BIN)
        .current_dir(there.root.join("mock"))
        .env("CARGO_HOME", base.join("other"))
        .arg("activate")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", said(&out));
    // which leaves a gate, and that is taken off again
    let out = run(&["deactivate"]);
    assert!(out.status.success(), "{}", said(&out));
    let out = there
        .cmd(BIN)
        .current_dir(there.root.join("mock"))
        .env("CARGO_HOME", base.join("other"))
        .arg("status")
        .output()
        .unwrap();
    assert!(said(&out).contains("inactive"), "{}", said(&out));
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
