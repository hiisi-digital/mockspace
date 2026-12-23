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
use super::wrapper::{env_table, wrapper_script};
use crate::suite::junit::{self, Outcome};
use crate::suite::settings::TestSettings;
use crate::suite::{flags, nextest};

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

/// Which tests a trial runs.
#[derive(Clone, Copy)]
pub enum Which<'a> {
    /// Those of the package up to the first that fails.
    First,
    /// Every one of the package.
    Every,
    One(&'a Witness),
}

/// What is run and under what.
#[derive(Clone, Copy)]
pub struct Trial<'a> {
    pub package:  &'a str,
    pub features: Option<&'a str>,
    pub mutant:   Option<&'a Mutant>,
    pub which:    Which<'a>,
}

impl<'a> Trial<'a> {
    pub fn of(
        package: &'a str,
        features: Option<&'a str>,
        mutant: Option<&'a Mutant>,
        which: Which<'a>,
    ) -> Trial<'a> {
        Trial {
            package,
            features,
            mutant,
            which,
        }
    }

    /// The name of the one test asked, where one is and it has a name.
    fn name(&self) -> Option<&'a str> {
        match self.which {
            Which::One(w) => w.test.as_deref(),
            _ => None,
        }
    }
}

/// A test that failed. `hung` where it ran past the time a test is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Red {
    pub test: Witness,
    pub hung: bool,
}

/// What a trial came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Came {
    /// These failed, one at least.
    Red(Vec<Red>),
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
            Came::Red(_) => "fails",
            Came::Green => "passes",
            Came::Absent => "does not run",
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

/// One trial under way: where its files are and what each command of it is given.
struct Attempt<'a> {
    bench:   &'a Bench<'a>,
    trial:   Trial<'a>,
    dir:     &'a Path,
    log:     &'a Path,
    out:     File,
    script:  PathBuf,
    config:  PathBuf,
    /// The caller's words, the place of the builds and the one target.
    words:   Vec<String>,
    /// Where cargo's records of the build are kept.
    records: PathBuf,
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
        let script = dir.join("rustc");
        let before = std::env::var("RUSTC_WORKSPACE_WRAPPER").ok();
        mockspace_manifest::write_executable(
            &script,
            wrapper_script(trial.package, trial.mutant, before.as_deref()),
        )?;
        // Of two configurations on a line cargo takes a variable from the last and nextest from the
        // first, so what a trial tells its tests stands on both sides of the caller's.
        let told = env_table(&script, self.builds, &between.0);
        let config = dir.join("cargo.toml");
        std::fs::write(
            &config,
            format!("{}\n{told}", self.config.unwrap_or_default()),
        )?;
        let last = dir.join("env.toml");
        std::fs::write(&last, told)?;
        let mut words = given(self.passed);
        // On the line and last, which is over whatever a configuration of the caller's says, and
        // over one the line names.
        let builds = self.builds.to_string_lossy();
        words.extend(["--target-dir".to_string(), builds.to_string()]);
        words.extend([
            "--config".to_string(),
            format!(
                "build.build-dir={}",
                mockspace_manifest::toml_text::basic_string(&builds)
            ),
            "--config".to_string(),
            last.to_string_lossy().into_owned(),
        ]);
        if let Some(f) = trial.features {
            words.extend(["--features".to_string(), f.to_string()]);
        }
        if let Which::One(w) = trial.which {
            words.extend(w.target.flags());
        }
        Attempt {
            bench: self,
            trial,
            dir,
            log,
            out: File::create(log)?,
            script,
            config,
            words,
            records: log.with_extension("json"),
        }
        .came()
    }
}

impl Attempt<'_> {
    fn came(&self) -> std::io::Result<Came> {
        let one = matches!(self.trial.which, Which::One(_));
        // A build is given what says how things are built, and no word that shapes a run.
        let mut build = self.cargo_test(&flags::for_listing(&self.words), !one);
        build.args(["--no-run", "--message-format=json-render-diagnostics"]);
        build.stdout(File::create(&self.records)?);
        if !self.start(build)?.success() {
            return Ok(Came::DoesNotBuild);
        }
        // nextest runs what a binary lists. One with no name of its own to list is asked whole.
        let whole = one && self.trial.name().is_none();
        if self.bench.nextest
            && !whole
            && let Some(came) = self.under_nextest()?
        {
            return Ok(came);
        }
        self.under_cargo()
    }

    /// Runs a command of the trial, into the log where it was given no other place.
    fn start(&self, mut cmd: Command) -> std::io::Result<ExitStatus> {
        cmd.env("RUSTC_WORKSPACE_WRAPPER", &self.script)
            // Empty, it is no wrapper, whatever a configuration names: a compiler cache may
            // answer for a call without having seen the cfg.
            .env("RUSTC_WRAPPER", "")
            .env("CARGO_TARGET_DIR", self.bench.builds)
            .env("CARGO_BUILD_BUILD_DIR", self.bench.builds)
            // The log is read: it has the lines cargo and libtest print, whole and plain.
            .env("CARGO_TERM_QUIET", "false")
            .env("CARGO_TERM_VERBOSE", "false")
            .env("CARGO_TERM_COLOR", "never")
            .env_remove("RUST_TEST_NOCAPTURE");
        for (name, value) in KEEPS_NOTHING {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        cmd.stderr(self.out.try_clone()?).status()
    }

    /// `cargo test` of the package, of the targets the words name or of each of its tests.
    fn cargo_test(&self, words: &[String], every: bool) -> Command {
        let words = crate::entry::test_route::plain(self.bench.mock_dir, true, words).words;
        let mut cmd = crate::entry::cargo_gate::cargo(self.bench.mock_dir, &["test"]);
        cmd.args(["-p", self.trial.package])
            .arg("--config")
            .arg(&self.config)
            .args(words);
        if every {
            cmd.arg("--tests");
        }
        cmd
    }

    /// The log, whatever bytes a test wrote into it, from `at` on.
    fn log_from(&self, at: u64) -> std::io::Result<String> {
        let all = std::fs::read(self.log)?;
        let from = usize::try_from(at).unwrap_or_default().min(all.len());
        Ok(String::from_utf8_lossy(&all[from ..]).into_owned())
    }

    fn under_cargo(&self) -> std::io::Result<Came> {
        let run = |mut test: Command, for_tests: &[&str]| -> std::io::Result<(bool, String)> {
            let at = self.out.metadata()?.len();
            test.args(for_tests).stdout(self.out.try_clone()?);
            let passed = self.start(test)?.success();
            Ok((passed, self.log_from(at)?))
        };
        let one = matches!(self.trial.which, Which::One(_));
        let mut test = self.cargo_test(&self.words, !one);
        if matches!(self.trial.which, Which::Every) {
            test.arg("--no-fail-fast");
        }
        let name = self.trial.name();
        let of_one = name.map_or(Vec::new(), |name| vec!["--", "--exact", name]);
        let (passed, log) = run(test, &of_one)?;
        if passed {
            // A binary that has tests and ran none has said nothing, and one with no count has
            // none to run but itself.
            let ran = plain::ran(&log);
            let absent = one && (ran == Some(false) || (name.is_some() && ran.is_none()));
            return Ok(if absent { Came::Absent } else { Came::Green });
        }
        let built = plain::built(&std::fs::read_to_string(&self.records)?);
        let mut tests = plain::failed(&log, &built);
        if tests.is_empty() {
            return Ok(Came::NotRun(
                "cargo test failed and named no test binary that did".to_string(),
            ));
        }
        // A binary that ended by itself has not said at which test. Run again with one after
        // another it has, where it does the same.
        for test in tests.iter_mut().filter(|t| t.test.is_none() && !one) {
            let mut words = self.words.clone();
            words.extend(test.target.flags());
            let again = self.cargo_test(&words, false);
            let (passed, log) = run(again, &["--", "--test-threads=1"])?;
            if !passed {
                test.test = plain::was_at(&log).map(str::to_string);
            }
        }
        Ok(Came::Red(
            tests
                .into_iter()
                .map(|test| {
                    Red {
                        test,
                        hung: false,
                    }
                })
                .collect(),
        ))
    }

    /// Nothing where the run ended badly and its report names no test that failed: a binary that
    /// cannot be asked what tests it has is one, and `cargo test` runs it.
    fn under_nextest(&self) -> std::io::Result<Option<Came>> {
        let report = self.dir.join("junit.xml");
        let tool = self.dir.join("nextest.toml");
        let (mut words, profile) = nextest::without_profile(&self.words);
        std::fs::write(
            &tool,
            nextest::own_profile(self.bench.settings, PROFILE, profile.as_deref(), &report),
        )?;
        words.extend(["-P".to_string(), PROFILE.to_string()]);
        // A report left by an earlier trial is not this one's.
        if report.exists() {
            std::fs::remove_file(&report)?;
        }
        if !matches!(self.trial.which, Which::Every) {
            words.push("--fail-fast".to_string());
        }
        let name = self.trial.name();
        let filter = name.map(nextest::test_named);
        let mut run = nextest::command(&nextest::RunSpec {
            mock_dir:     self.bench.mock_dir,
            tool_config:  &tool,
            cargo_config: Some(&self.config),
            packages:     &[self.trial.package.to_string()],
            passed:       &words,
            filterset:    filter.as_deref(),
            test_args:    &[],
        });
        run.stdout(self.out.try_clone()?);
        let ended = self.start(run)?;
        let cases = junit::parse(&std::fs::read_to_string(&report).unwrap_or_default());
        if ended.success() {
            let ran = |name: &str| {
                cases
                    .iter()
                    .any(|c| c.name == name && c.outcome == Outcome::Pass)
            };
            return Ok(Some(if name.is_none_or(ran) {
                Came::Green
            } else {
                Came::Absent
            }));
        }
        let reds: Vec<Red> = cases
            .iter()
            .filter(|c| c.outcome == Outcome::Fail)
            .filter_map(|c| {
                Some(Red {
                    test: Witness {
                        target: Target::of_binary(self.trial.package, &c.binary)?,
                        test:   Some(c.name.clone()),
                    },
                    hung: c.secs >= self.bench.settings.timeout_secs as f64,
                })
            })
            .collect();
        Ok((!reds.is_empty()).then_some(Came::Red(reds)))
    }
}

/// The nextest profile a trial runs under. Its report is its own: the repository's configuration
/// may name another for the profile it runs its tests under, which a mutant is not to write.
const PROFILE: &str = "mockspace-mutants";

/// What is set in a trial, or taken out, so that a test keeps nothing of what it saw with a
/// mutant set: an expected text, a snapshot or a failing case for the next run.
const KEEPS_NOTHING: &[(&str, Option<&str>)] = &[
    // With `overwrite` a case that fails rewrites its expected text and passes.
    ("TRYBUILD", None),
    ("INSTA_UPDATE", Some("no")),
    ("INSTA_FORCE_PASS", None),
    ("PROPTEST_DISABLE_FAILURE_PERSISTENCE", Some("true")),
];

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

#[cfg(test)]
#[path = "trial_tests.rs"]
mod tests;
