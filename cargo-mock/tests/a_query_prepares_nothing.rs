//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The launcher sets the gate up for work, and for nothing that only asks.
//!
//! It prepares a repository before there is an engine, so what it did is read off a run whose engine
//! is a directory with none in it: the run fails, after the preparation or before it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Clone {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Clone {
    /// A repository with a config at `at` below a directory of its own, and a home beside it.
    fn at(at: &str) -> Self {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let (root, home) = (base.join(at), base.join("home"));
        std::fs::create_dir_all(root.join("mock/design_rounds")).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(base.join("no-engine")).unwrap();
        std::fs::write(
            root.join("mockspace.toml"),
            "project_name = \"witness\"\nmockspace_branch = \"dev\"\nmock_dir = \"mock\"\n",
        )
        .unwrap();
        let clone = Clone {
            _tmp: tmp,
            root,
            home,
        };
        assert!(clone.git(&["init", "-q"]).status.success());
        clone
    }

    fn base(&self) -> &Path {
        self.home.parent().unwrap()
    }

    fn command(&self, program: &str) -> Command {
        let mut c = Command::new(program);
        mockspace_manifest::ambient::without_ambient_repo(&mut c);
        c.current_dir(&self.root)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env_remove("MOCK_ROOT")
            .env_remove("CARGO_HOME")
            .env_remove("MOCKSPACE_NO_AUTO_ACTIVATE");
        c
    }

    fn git(&self, args: &[&str]) -> Output {
        self.command("git").args(args).output().unwrap()
    }

    /// The launcher as `mock <line>`, or as `cargo mock <line>` starts it, with an engine that is none.
    fn launch(&self, as_cargo_does: bool, line: &str, cargo_home: Option<&Path>) -> String {
        let engine = self.base().join("no-engine").display().to_string();
        let mut c = if as_cargo_does {
            let mut c = self.command(env!("CARGO_BIN_EXE_cargo-mock"));
            c.arg("mock");
            c
        } else {
            self.command(env!("CARGO_BIN_EXE_mock"))
        };
        if let Some(home) = cargo_home {
            c.env("CARGO_HOME", home);
        }
        let out = c
            .args(["--engine", &engine])
            .args(line.split_whitespace())
            .output()
            .unwrap();
        assert!(
            !out.status.success(),
            "{line}: there is no engine to answer"
        );
        String::from_utf8_lossy(&out.stderr).to_string()
    }

    /// What the launcher sets up: the clone's configuration, and the hooks in the home.
    fn prepared(&self) -> (String, bool) {
        (
            std::fs::read_to_string(self.root.join(".git/config")).unwrap(),
            self.home.join("config/mockspace").exists(),
        )
    }
}

#[test]
fn work_is_prepared_for_and_a_query_is_not() {
    for as_cargo_does in [false, true] {
        for line in [
            "",
            "lock",
            "activate",
            "greet",
            "bench run",
            "search-and-write",
            "--generate-only",
        ] {
            let c = Clone::at("clone");
            let (before, _) = c.prepared();
            let said = c.launch(as_cargo_does, line, None);
            let (after, hooks) = c.prepared();
            assert!(hooks && after != before, "{line}: not prepared for: {said}");
        }
        let mut asks: Vec<String> = mockspace_manifest::call::queries()
            .iter()
            .map(|q| q.join(" "))
            .collect();
        asks.extend(
            [
                "search a word",
                "lock --help",
                "-h",
                "help lock",
                "--scope core lints",
                "deactivate",
                "--lint-only --commit",
                "merge-registry a b c",
                "check-message --file help",
            ]
            .map(String::from),
        );
        for line in asks {
            let c = Clone::at("clone");
            let before = c.prepared();
            let said = c.launch(as_cargo_does, &line, None);
            assert_eq!(c.prepared(), before, "{line}: {said}");
            assert!(!before.1, "the control: a home with no hooks in it");
        }
    }
}

#[test]
fn a_repository_cargo_checked_out_is_refused_before_anything_is_prepared() {
    let c = Clone::at("cargo/git/checkouts/name/0abc123");
    let home = c.base().join("cargo");
    let before = c.prepared();
    for line in ["", "lock", "activate", "search a", "status", "lock --help"] {
        for as_cargo_does in [false, true] {
            let said = c.launch(as_cargo_does, line, Some(&home));
            assert!(
                said.contains("cargo checked out for itself"),
                "{line}: {said}"
            );
            assert_eq!(c.prepared(), before, "{line}");
        }
    }
    // what takes the gate off one that has it is let through, and prepares nothing
    let said = c.launch(true, "deactivate", Some(&home));
    assert!(!said.contains("cargo checked out for itself"), "{said}");
    assert_eq!(c.prepared(), before);
    // the control: the same place, where cargo's home is another
    let said = c.launch(false, "lock", None);
    assert_ne!(c.prepared(), before, "{said}");
}

#[test]
fn a_clone_under_cargos_home_but_not_checked_out_by_it_is_prepared() {
    let c = Clone::at("work/clone");
    let before = c.prepared();
    let said = c.launch(false, "lock", Some(&c.base().join("work")));
    assert_ne!(c.prepared(), before, "{said}");
}
