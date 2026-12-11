//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A committed scratch repository to drive each verb of a round on, and what the verb said.
//!
//! The verbs print their messages with `eprintln!`, which a test's own output capture swallows. So
//! [`Scratch::drive`] runs the verb in a child process of the test binary itself and returns its
//! exit status and everything it wrote to standard error. The child is the one ignored test at the
//! end of this file, started by `drive` and by nothing else.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use mockspace_lint_rules::changelist_helpers::{self, Phase};

use crate::config::Config;
use crate::design_round::*;

/// A git call that must succeed, in `dir`, saying nothing.
pub(super) fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?} failed in {}", dir.display());
}

/// What a git call writes to standard output, in `dir`.
pub(super) fn git_text(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed in {}",
        dir.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The verbs that rename a changelist.
#[derive(Clone, Copy, Debug)]
pub(super) enum Verb {
    Lock,
    Deprecate,
    Unlock,
}

impl Verb {
    fn word(self) -> &'static str {
        match self {
            Verb::Lock => "lock",
            Verb::Deprecate => "deprecate",
            Verb::Unlock => "unlock",
        }
    }
}

/// What one run of a verb did: whether it succeeded, and every line it wrote to standard error.
pub(super) struct Driven {
    pub(super) ok:   bool,
    pub(super) said: String,
}

/// A repository with one crate (a design template and one source file) and the changelists of a
/// round in `mock/design_rounds/`, everything committed.
pub(super) struct Scratch {
    repo: tempfile::TempDir,
    mock: PathBuf,
}

/// The source file the scratch crate holds, relative to the mock directory.
pub(super) const SOURCE: &str = "crates/x/src/lib.rs";

impl Scratch {
    /// A repository whose round holds `round`, each `(name, text)` a flat file of `design_rounds/`.
    pub(super) fn new(round: &[(&str, &str)]) -> Self {
        let repo = mockspace_manifest::scratch::tempdir().unwrap();
        let mock = repo.path().join("mock");
        let this = Scratch {
            repo,
            mock,
        };
        std::fs::create_dir_all(this.rounds()).unwrap();
        this.put("crates/x/DESIGN.md.tmpl", "# x\n");
        this.put(SOURCE, "pub struct X;\n");
        for (name, text) in round {
            this.put(&format!("design_rounds/{name}"), text);
        }
        git(this.root(), &["init", "-q", "-b", "dev"]);
        git(this.root(), &["config", "user.name", "t"]);
        git(this.root(), &["config", "user.email", "t@example.com"]);
        git(this.root(), &["config", "commit.gpgsign", "false"]);
        this.commit("chore: a round");
        this
    }

    pub(super) fn root(&self) -> &Path {
        self.repo.path()
    }

    pub(super) fn rounds(&self) -> PathBuf {
        self.mock.join("design_rounds")
    }

    pub(super) fn cfg(&self) -> Config {
        Config::from_dir(&self.mock)
    }

    /// Writes `text` at `rel`, a path from the mock directory, making its directories.
    pub(super) fn put(&self, rel: &str, text: &str) {
        let path = self.mock.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Commits everything the tree holds.
    pub(super) fn commit(&self, message: &str) {
        git(self.root(), &["add", "-A"]);
        git(self.root(), &["commit", "-q", "--no-verify", "-m", message]);
    }

    /// The flat files of `design_rounds/`, each by name with its text.
    pub(super) fn files(&self) -> BTreeMap<String, String> {
        std::fs::read_dir(self.rounds())
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(e.path()).unwrap(),
                )
            })
            .collect()
    }

    /// The texts of the flat files, with no name, in order: what a transition must not lose.
    pub(super) fn texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = self.files().into_values().collect();
        texts.sort();
        texts
    }

    pub(super) fn phase(&self) -> Phase {
        let dr = self.rounds();
        changelist_helpers::current_phase(&reading_of(&dr).view(), &dr)
    }

    /// What `git status` shows, short.
    pub(super) fn status(&self) -> String {
        git_text(self.root(), &["status", "--short"])
    }

    /// Runs `verb` over the repository, in a child process of the test binary, with no commit made.
    pub(super) fn drive(&self, verb: Verb) -> Driven {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", CHILD, "--ignored", "--nocapture", "--test-threads=1"])
            .env(VERB, verb.word())
            .env(MOCK, &self.mock)
            .current_dir(self.root())
            .output()
            .unwrap();
        Driven {
            ok:   out.status.success(),
            said: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}

const VERB: &str = "MOCKSPACE_HARNESS_VERB";
const MOCK: &str = "MOCKSPACE_HARNESS_MOCK";
const CHILD: &str =
    "design_round::tests::harness::the_child_of_the_harness_runs_the_verb_it_is_given";

/// The child `Scratch::drive` starts: it runs the verb the environment names over the mock
/// directory it names, and ends the process with the verb's status, so nothing but the verb's own
/// words reaches standard error. Run alone, with neither named, it has nothing to run and holds.
#[test]
#[ignore = "not a test: the entry of the child process the harness starts, which names the verb and the directory in its environment and ends the process with the verb's status; run alone it has nothing to run"]
fn the_child_of_the_harness_runs_the_verb_it_is_given() {
    let (Ok(verb), Ok(mock)) = (std::env::var(VERB), std::env::var(MOCK)) else {
        return;
    };
    let cfg = Config::from_dir(Path::new(&mock));
    let opts = SubcmdOpts {
        auto_commit: false,
    };
    let code = match verb.as_str() {
        "lock" => cmd_lock(&cfg, &opts),
        "deprecate" => cmd_deprecate(&cfg, &opts),
        "unlock" => cmd_unlock(&cfg, &opts),
        other => panic!("no verb {other} to run"),
    };
    std::process::exit(if code == ExitCode::SUCCESS { 0 } else { 1 });
}
