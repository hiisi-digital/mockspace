//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! One run of a member's tests, or of one of them, with a mutant set or with none.
//!
//! The cfg is set by a script that stands before the compiler and adds it to each call for
//! the one package, in two builds:
//!
//! - The member's own, where the script is the `RUSTC_WORKSPACE_WRAPPER`. Cargo keeps apart
//!   what it built under another wrapper's path, so each mutant has a script of its own and
//!   nothing outside the workspace is built again.
//! - That of any cargo a test starts, `trybuild`'s among them, where it is the
//!   `RUSTC_WRAPPER`, set in the `[env]` of the generated configuration. Rustflags would not
//!   do: `trybuild` takes them out of the environment, and those a target has reach every
//!   crate but a proc macro. Cargo keeps nothing apart by this variable, so what such a
//!   cargo builds goes to a directory of its own in each run, and what an earlier run left
//!   where tests build is removed.

use std::cell::Cell;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use super::declared::Mutant;
use super::plain;
use super::witness::{Target, Witness};
use crate::suite::flags::{self, Runner};
use crate::suite::junit::{self, Outcome};
use crate::suite::nextest;
use crate::suite::settings::TestSettings;

/// What every trial of a run has in common.
pub struct Bench<'a> {
    pub mock_dir: &'a Path,
    pub settings: &'a TestSettings,
    /// The caller's words that say how things are built, as `args::parse` keeps them.
    pub passed:   &'a [String],
    /// The generated cargo configuration of the members, where there is one.
    pub config:   Option<&'a str>,
    /// Whether the tests run under nextest, else under `cargo test`.
    pub nextest:  bool,
    /// Where these builds go.
    pub builds:   &'a Path,
    /// Where each trial's script, configuration and log are kept.
    pub kept:     &'a Path,
    /// How many trials there have been, which numbers their logs.
    pub trials:   Cell<usize>,
}

/// What is run and under what.
#[derive(Clone, Copy)]
pub struct Trial<'a> {
    pub package:  &'a str,
    pub features: Option<&'a str>,
    pub mutant:   Option<&'a Mutant>,
    /// The one test asked, or every test of the package up to the first that fails.
    pub one:      Option<&'a Witness>,
}

impl<'a> Trial<'a> {
    pub fn of(
        package: &'a str,
        features: Option<&'a str>,
        mutant: Option<&'a Mutant>,
        one: Option<&'a Witness>,
    ) -> Trial<'a> {
        Trial {
            package,
            features,
            mutant,
            one,
        }
    }
}

/// What a trial came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Came {
    /// A test failed. `hung` where it ran past the time a test is given.
    Red {
        test: Witness,
        hung: bool,
    },
    /// Every test that ran passed, and the one asked for did run.
    Green,
    /// The one test asked for is not among what ran: it is not there, or it is left out.
    Absent,
    /// The crate or a test of it does not build.
    DoesNotBuild,
    /// The tests did not run to an answer, and why.
    NotRun(String),
}

/// A trial's result, and the log that shows it.
pub struct Ended {
    pub came: Came,
    pub log:  PathBuf,
}

impl Came {
    /// What is said of the test asked for, after its name.
    pub fn said(&self) -> &str {
        match self {
            Came::Red {
                ..
            } => "fails",
            Came::Green => "passes",
            Came::Absent => "does not run by its name",
            Came::DoesNotBuild => "does not build",
            Came::NotRun(why) => why,
        }
    }
}

/// The caller's words a trial is not given: where the builds go, which is the trial's own to
/// say, how much is printed and in what form, which the trial reads, and when a run stops,
/// which is at the first test that fails.
const NOT_GIVEN: &[&str] = &[
    "--target-dir",
    "-q",
    "--quiet",
    "-v",
    "--verbose",
    "--color",
    "--message-format",
    "--no-fail-fast",
    "--nff",
    "--max-fail",
    "--no-tests",
];

/// The caller's words that a trial is given.
fn given(passed: &[String]) -> Vec<String> {
    flags::units(passed)
        .into_iter()
        .filter(|unit| {
            let short = |s: &str| unit[0].starts_with(s);
            let named = unit[0].split('=').next().unwrap_or_default();
            !(NOT_GIVEN.contains(&named) || short("-v") || short("-q"))
        })
        .flatten()
        .cloned()
        .collect()
}

impl Bench<'_> {
    /// Builds and runs what `trial` asks.
    pub fn run(&self, trial: Trial) -> Ended {
        self.trials.set(self.trials.get() + 1);
        let dir = self.kept.join(trial.package).join(
            trial
                .mutant
                .map_or("control".to_string(), Mutant::directory),
        );
        let log = dir.join(format!("{:03}.txt", self.trials.get()));
        let came = self
            .attempt(trial, &dir, &log)
            .unwrap_or_else(|e| Came::NotRun(e.to_string()));
        Ended {
            came,
            log,
        }
    }

    fn attempt(&self, trial: Trial, dir: &Path, log: &Path) -> std::io::Result<Came> {
        std::fs::create_dir_all(dir)?;
        for left in ["tests", "tmp"] {
            clear(&self.builds.join(left))?;
        }
        let between = Between(self.builds.join(format!("between-{}", self.trials.get())));
        let out = File::create(log)?;
        let script = dir.join("rustc");
        let before = std::env::var("RUSTC_WORKSPACE_WRAPPER").ok();
        mockspace_manifest::write_executable(
            &script,
            wrapper_script(trial.package, trial.mutant, before.as_deref()),
        )?;
        let config = dir.join("cargo.toml");
        std::fs::write(
            &config,
            format!(
                "{}\n{}",
                self.config.unwrap_or_default(),
                env_table(&script, &between.0)
            ),
        )?;
        let start = |mut cmd: Command, records: Option<File>| -> std::io::Result<ExitStatus> {
            cmd.env("RUSTC_WORKSPACE_WRAPPER", &script)
                // Empty, it is no wrapper, whatever a configuration names: a compiler cache may
                // answer for a call without having seen the cfg.
                .env("RUSTC_WRAPPER", "")
                .env("CARGO_TARGET_DIR", self.builds)
                .env("CARGO_BUILD_BUILD_DIR", self.builds)
                // With `overwrite` a case that fails rewrites its expected text and passes.
                .env_remove("TRYBUILD")
                // The log is read: it has the lines cargo and libtest print, whole and plain.
                .env("CARGO_TERM_QUIET", "false")
                .env("CARGO_TERM_VERBOSE", "false")
                .env("CARGO_TERM_COLOR", "never")
                .env_remove("RUST_TEST_NOCAPTURE")
                .stdout(match records {
                    Some(file) => file,
                    None => out.try_clone()?,
                })
                .stderr(out.try_clone()?)
                .status()
        };

        // By name, which is over whatever a configuration of the caller's says.
        let mut passed = given(self.passed);
        passed.extend(["--target-dir".to_string(), self.builds.display().to_string()]);
        if let Some(f) = trial.features {
            passed.extend(["--features".to_string(), f.to_string()]);
        }
        if let Some(w) = trial.one {
            passed.extend(w.target.flags());
        }
        let cargo_test = |words: &[String]| {
            let words = crate::entry::test_route::plain(self.mock_dir, true, words).words;
            let mut cmd = crate::entry::cargo_gate::cargo(self.mock_dir, &["test"]);
            cmd.args(["-p", trial.package])
                .arg("--config")
                .arg(&config)
                .args(words);
            if trial.one.is_none() {
                cmd.arg("--tests");
            }
            cmd
        };

        // A build is given what says how things are built, and no word that shapes a run.
        let mut build = cargo_test(&flags::for_listing(&passed));
        build.args(["--no-run", "--message-format=json-render-diagnostics"]);
        let records = log.with_extension("json");
        if !start(build, Some(File::create(&records)?))?.success() {
            return Ok(Came::DoesNotBuild);
        }
        if self.nextest {
            self.under_nextest(trial, dir, &config, passed, |cmd| start(cmd, None))
        } else {
            let mut test = cargo_test(&passed);
            let one = trial.one.and_then(|w| w.test.as_deref());
            if let Some(name) = one {
                test.args(["--", "--exact", name]);
            }
            let passed = start(test, None)?.success();
            let log = std::fs::read_to_string(log)?;
            Ok(match one {
                Some(_) if passed && !plain::ran(&log) => Came::Absent,
                _ if passed => Came::Green,
                _ => plain::red_of(&log, &plain::built(&std::fs::read_to_string(records)?)),
            })
        }
    }

    fn under_nextest(
        &self,
        trial: Trial,
        dir: &Path,
        config: &Path,
        mut passed: Vec<String>,
        start: impl Fn(Command) -> std::io::Result<ExitStatus>,
    ) -> std::io::Result<Came> {
        let report = dir.join("junit.xml");
        let tool = dir.join("nextest.toml");
        std::fs::write(&tool, nextest::tool_config(self.settings, &[], &report))?;
        // A report left by an earlier trial is not this one's.
        if report.exists() {
            std::fs::remove_file(&report)?;
        }
        if !flags::says_when_to_stop(Runner::Nextest, &passed) {
            passed.push("--fail-fast".to_string());
        }
        let one = trial.one.and_then(|w| w.test.as_deref());
        let filter = one.map(|name| format!("test(={name})"));
        let ended = start(nextest::command(&nextest::RunSpec {
            mock_dir:     self.mock_dir,
            tool_config:  &tool,
            cargo_config: Some(config),
            packages:     &[trial.package.to_string()],
            passed:       &passed,
            filterset:    filter.as_deref(),
            test_args:    &[],
        }))?;
        let cases = junit::parse(&std::fs::read_to_string(&report).unwrap_or_default());
        if ended.success() {
            let ran = |name: &str| {
                cases
                    .iter()
                    .any(|c| c.name == name && c.outcome == Outcome::Pass)
            };
            return Ok(if one.is_none_or(ran) { Came::Green } else { Came::Absent });
        }
        let Some(red) = cases.iter().find(|c| c.outcome == Outcome::Fail) else {
            return Ok(Came::NotRun(format!(
                "nextest ended with {ended} and reported no failed test"
            )));
        };
        Ok(match Target::of_binary(trial.package, &red.binary) {
            Some(target) => {
                Came::Red {
                    test: Witness {
                        target,
                        test: Some(red.name.clone()),
                    },
                    hung: red.secs >= self.settings.timeout_secs as f64,
                }
            },
            None => {
                Came::NotRun(format!(
                    "{} failed in {}, which is no target of the crate",
                    red.name, red.binary
                ))
            },
        })
    }
}

/// What a cargo a test starts builds between, gone with the trial.
struct Between(PathBuf);

impl Drop for Between {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Empties a directory that is there.
fn clear(dir: &Path) -> std::io::Result<()> {
    if dir.is_dir() {
        std::fs::remove_dir_all(dir)?;
        std::fs::create_dir(dir)?;
    }
    Ok(())
}

/// The compiler as cargo calls it, with the cfg added for the one package. `before` is a
/// workspace wrapper the caller had, which is called as cargo would have.
fn wrapper_script(package: &str, mutant: Option<&Mutant>, before: Option<&str>) -> String {
    let before = before
        .filter(|b| !b.is_empty())
        .map_or(String::new(), |b| format!("{} ", quoted(b)));
    let mut out = "#!/bin/sh\n".to_string();
    if let Some(m) = mutant {
        out.push_str(&format!(
            "[ \"$CARGO_PKG_NAME\" = {} ] && exec {before}\"$@\" --cfg {}\n",
            quoted(package),
            quoted(&m.to_string())
        ));
    }
    out.push_str(&format!("exec {before}\"$@\"\n"));
    out
}

/// One word of a shell command, whatever it holds.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The `[env]` that every process cargo or nextest starts has, and that is no part of their
/// own configuration.
fn env_table(script: &Path, between: &Path) -> String {
    let mut out = "[env]\n".to_string();
    for (key, value) in [("RUSTC_WRAPPER", script), ("CARGO_BUILD_BUILD_DIR", between)] {
        out.push_str(&format!(
            "{key} = {{ value = {}, force = true }}\n",
            mockspace_manifest::toml_text::basic_string(&value.to_string_lossy())
        ));
    }
    out
}

#[cfg(test)]
#[path = "trial_tests.rs"]
mod tests;
