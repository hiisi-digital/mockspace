//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The dependency gate stands down for `--deps-unchanged` only where the ranges
//! it names change no dependency input, whoever sent it.
//!
//! This runs the real binary, in the scratch repository the other end-to-end
//! tests use, with a `deny.toml` at its root and a `cargo` that has no `deny`
//! command, so a gate that runs says so by naming the missing tool, and a gate
//! that stands down says so by naming the flag. The last test pushes through the
//! generated hook, so what the hook sends is what the engine is seen to take.

use std::process::Output;

#[path = "common/ambient.rs"]
mod ambient;
mod common;
use common::{BIN, Repo, write};

const STOOD_DOWN: &str = "skipped, --deps-unchanged";
const RAN: &str = "cargo-deny not installed";
const NOT_SO: &str = "--deps-unchanged is not taken";

fn fixture() -> Repo {
    let repo = Repo::new();
    write(&repo.root.join("deny.toml"), "[graph]\n");
    commit(&repo, "add a deny config");
    repo
}

fn commit(repo: &Repo, what: &str) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &format!("chore: {what}")]);
}

fn head(repo: &Repo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_string()
}

/// The range of one commit that writes `files`.
fn range_of(repo: &Repo, files: &[&str]) -> String {
    let from = head(repo);
    for file in files {
        write(&repo.root.join(file), &format!("# {from}\n"));
    }
    commit(repo, "write files");
    format!("{from}..{}", head(repo))
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    )
}

fn run(repo: &Repo, args: &[&str]) -> String {
    let out = repo
        .cmd(BIN)
        .current_dir(repo.root.join("mock"))
        .args(args)
        .output()
        .expect("the binary runs");
    said(&out)
}

/// A push of the repo lints that carries `claim`.
fn push_claiming(repo: &Repo, claim: &str) -> String {
    run(repo, &[
        "--lint-only",
        "--strict",
        "--scope",
        "infra",
        claim,
    ])
}

fn stood_down(said: &str) {
    assert!(
        said.contains(STOOD_DOWN),
        "the gate did not stand down:\n{said}"
    );
    assert!(!said.contains(RAN), "the gate ran as well:\n{said}");
}

fn ran(said: &str) {
    assert!(said.contains(RAN), "the gate did not run:\n{said}");
    assert!(!said.contains(STOOD_DOWN), "the gate stood down:\n{said}");
}

fn ran_in_spite_of(said: &str, why: &str) {
    ran(said);
    assert!(
        said.contains(NOT_SO) && said.contains(why),
        "the disagreement is not named as {why:?}:\n{said}"
    );
}

#[test]
fn a_range_that_changes_no_dependency_input_stands_the_gate_down() {
    let repo = fixture();
    let one = range_of(&repo, &["docs/x.md"]);
    let two = range_of(&repo, &["docs/y.md", "notes/cargo.md"]);
    stood_down(&push_claiming(&repo, &format!("--deps-unchanged={one}")));
    stood_down(&push_claiming(
        &repo,
        &format!("--deps-unchanged={one},{two}"),
    ));
}

#[test]
fn a_range_that_changes_one_runs_the_gate_and_is_named() {
    let repo = fixture();
    let clean = range_of(&repo, &["docs/x.md"]);
    for input in [
        "Cargo.toml",
        "Cargo.lock",
        "deny.toml",
        ".cargo/config.toml",
        "tools/probe/Cargo.toml",
        "tools/probe/.cargo/config",
        "deny.exceptions.toml",
        "tools/probe/.deny.exceptions.toml",
        "LICENSE",
        "tools/probe/LICENSE-MIT",
        "COPYING",
    ] {
        let range = range_of(&repo, &["docs/x.md", input]);
        let why = format!("{range} changes {input}");
        ran_in_spite_of(
            &push_claiming(&repo, &format!("--deps-unchanged={range}")),
            &why,
        );
    }
    // Beside a range that changes none, on either side of it.
    let range = range_of(&repo, &["Cargo.toml"]);
    for ranges in [format!("{clean},{range}"), format!("{range},{clean}")] {
        ran_in_spite_of(
            &push_claiming(&repo, &format!("--deps-unchanged={ranges}")),
            &format!("{range} changes Cargo.toml"),
        );
    }
}

#[test]
fn a_claim_the_engine_cannot_check_runs_the_gate() {
    let repo = fixture();
    // What a hook written before the flag took its ranges sends.
    ran_in_spite_of(
        &push_claiming(&repo, "--deps-unchanged"),
        "it names no range",
    );
    let gone = format!("{}..{}", "1".repeat(40), head(&repo));
    ran_in_spite_of(
        &push_claiming(&repo, &format!("--deps-unchanged={gone}")),
        &format!("git cannot compare {gone}"),
    );
}

#[test]
fn an_end_that_is_not_the_whole_id_of_a_commit_is_not_taken() {
    // Each of these is something git can compare, and none of them changes an input.
    let repo = fixture();
    let range = range_of(&repo, &["docs/x.md"]);
    let (from, to) = range.split_once("..").unwrap();
    repo.git(&["branch", "beef", from]);
    repo.git(&["branch", "feed", to]);
    let tree = repo.git(&["rev-parse", "HEAD^{tree}"]).trim().to_string();
    for claimed in [
        "beef..feed".to_string(),
        format!("{}..{}", &from[.. 12], &to[.. 12]),
        format!("{from}..HEAD"),
        format!("{tree}..{tree}"),
    ] {
        ran_in_spite_of(
            &push_claiming(&repo, &format!("--deps-unchanged={claimed}")),
            &format!("git cannot compare {claimed}"),
        );
    }
    stood_down(&push_claiming(&repo, &format!("--deps-unchanged={range}")));
}

/// What git takes from its environment on how a pathspec is read. Each blinds one form of the list.
const PATHSPEC_VARIABLES: [&str; 3] =
    ["GIT_LITERAL_PATHSPECS", "GIT_NOGLOB_PATHSPECS", "GIT_GLOB_PATHSPECS"];

#[test]
fn no_variable_of_git_hides_a_changed_input() {
    let repo = fixture();
    let range = range_of(&repo, &["tools/probe/Cargo.toml"]);
    for variable in PATHSPEC_VARIABLES {
        let out = repo
            .cmd(BIN)
            .current_dir(repo.root.join("mock"))
            .env(variable, "1")
            .args(["--lint-only", "--strict", "--scope", "infra"])
            .arg(format!("--deps-unchanged={range}"))
            .output()
            .expect("the binary runs");
        ran_in_spite_of(
            &said(&out),
            &format!("{range} changes tools/probe/Cargo.toml"),
        );
    }
}

#[test]
fn no_variable_of_git_hides_a_changed_input_from_the_generated_hook() {
    let repo = fixture();
    repo.remote();
    repo.git(&["push", "-q", "--no-verify", "origin", "HEAD:refs/heads/dev"]);
    range_of(&repo, &[
        "mock/registry/note/a.toml",
        "tools/probe/Cargo.toml",
    ]);
    for variable in PATHSPEC_VARIABLES {
        let out = repo.git_env(&[("MOCKSPACE_VERBOSE", "1"), (variable, "1")], &[
            "push",
            "--dry-run",
            "origin",
            "HEAD:refs/heads/dev",
        ]);
        let said = said(&out);
        assert!(
            said.contains("scope: full project") && !said.contains("repo lints only"),
            "{variable}: the hook did not see the manifest:\n{said}"
        );
        ran(&said);
    }
}

#[test]
fn a_push_that_claims_nothing_runs_the_gate() {
    let repo = fixture();
    ran(&run(&repo, &[
        "--lint-only",
        "--strict",
        "--scope",
        "infra",
    ]));
    ran(&run(&repo, &["--lint-only", "--strict"]));
}

#[test]
fn a_commit_with_the_claim_never_reaches_the_gate() {
    let repo = fixture();
    let range = range_of(&repo, &["Cargo.toml"]);
    let said = run(&repo, &[
        "--lint-only",
        "--commit",
        "--scope",
        "infra",
        &format!("--deps-unchanged={range}"),
    ]);
    for line in [STOOD_DOWN, RAN, NOT_SO] {
        assert!(!said.contains(line), "a commit ran the push gate:\n{said}");
    }
}

#[test]
fn a_push_through_the_generated_hook_is_taken_at_what_it_changes() {
    let repo = fixture();
    repo.remote();
    let verbose = [("MOCKSPACE_VERBOSE", "1")];
    let push =
        |repo: &Repo| said(&repo.git_env(&verbose, &["push", "origin", "HEAD:refs/heads/dev"]));
    repo.git(&["push", "-q", "--no-verify", "origin", "HEAD:refs/heads/dev"]);
    range_of(&repo, &["mock/registry/note/a.toml"]);
    stood_down(&push(&repo));
    // The control: the same push with a manifest in it.
    repo.git(&["push", "-q", "--no-verify", "origin", "HEAD:refs/heads/dev"]);
    range_of(&repo, &["mock/registry/note/a.toml", "Cargo.toml"]);
    ran(&push(&repo));
}
