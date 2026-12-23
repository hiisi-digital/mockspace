//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A small workspace whose members declare mutants, and the real `mock test` run over it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Mutex;

use super::common;

/// One run at a time: each builds a workspace.
static LOCK: Mutex<()> = Mutex::new(());

pub fn write(p: &Path, s: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

/// A project with one member of the given name.
pub struct Project {
    _tmp:     tempfile::TempDir,
    pub root: PathBuf,
}

/// A member: the entries of its `check-cfg`, the rest of its manifest, its library and its one
/// file of tests.
pub struct Member<'a> {
    pub name:  &'a str,
    pub cfgs:  &'a str,
    pub rest:  &'a str,
    pub lib:   &'a str,
    pub tests: &'a str,
}

impl Project {
    pub fn of(members: &[Member]) -> Project {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let names: Vec<String> = members
            .iter()
            .map(|m| format!("\"crates/{}\"", m.name))
            .collect();
        write(
            &root.join("mock/Cargo.toml"),
            &format!(
                "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
                names.join(", ")
            ),
        );
        write(
            &root.join("mockspace.toml"),
            "[project]\nname = \"fixture\"\n",
        );
        fs::create_dir_all(root.join(".git")).unwrap();
        for m in members {
            let dir = root.join("mock/crates").join(m.name);
            write(
                &dir.join("Cargo.toml"),
                &format!(
                    "[package]\nname = \"{}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
                     [lints.rust]\nunexpected_cfgs = {{ level = \"warn\", check-cfg = [{}] }}\n{}",
                    m.name, m.cfgs, m.rest
                ),
            );
            write(&dir.join("src/lib.rs"), m.lib);
            write(&dir.join("tests/it.rs"), m.tests);
        }
        Project {
            _tmp: tmp,
            root,
        }
    }

    pub fn test(&self, args: &[&str]) -> Output {
        self.test_with(args, &[])
    }

    /// The verb over the project, not started.
    pub fn asked(&self, args: &[&str]) -> Command {
        let mut run = common::mockspace();
        run.args(["--dir", "mock", "test"])
            .args(args)
            .current_dir(&self.root)
            .env("CARGO_BUILD_JOBS", "2");
        placed_nowhere(&mut run);
        run
    }

    pub fn test_with(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        self.asked(args).envs(env.iter().copied()).output().unwrap()
    }
}

/// Takes out what says where cargo builds. Whoever runs the suite may have it set, and a fixture
/// that asks whether it is would be told of theirs.
pub fn placed_nowhere(run: &mut Command) {
    for place in ["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"] {
        run.env_remove(place);
    }
}

pub fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// The line that gives a mutant's verdict.
pub fn verdict<'a>(said: &'a str, mutant: &str) -> &'a str {
    said.lines()
        .map(str::trim)
        .find(|l| l.contains(&format!("  {mutant}  ")))
        .unwrap_or_else(|| panic!("no verdict for {mutant}:\n{said}"))
}

pub fn nextest_here() -> bool {
    Command::new("cargo")
        .args(["nextest", "--version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The arguments of each runner there is here.
pub fn runners() -> Vec<&'static [&'static str]> {
    let mut out: Vec<&[&str]> = vec![&["--mutants", "--plain"]];
    if nextest_here() {
        out.push(&["--mutants"]);
    }
    out
}
