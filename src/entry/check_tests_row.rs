//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tests row of `mock check`: the verdict of `mock test --read-only`.
//!
//! The row starts this engine's own executable, never the launcher, so it speaks for the engine
//! that runs the report. It reads the verb's exit code and nothing a message says: 0 passes, 1 is
//! a failed tree, 3 is no tree to test and a warning, 4 is a verb that could not run. A verb that
//! cannot be started, or ends by a signal or with another code, is a failed row that says so. Every
//! variable that begins `GIT_` is removed from what it starts, and the whole output is kept in
//! `<mock>/target/mockspace-check/tests.log`, rewritten by each report.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use super::check::CheckResult;
use crate::config::Config;
use crate::suite::exit;

/// The log of the verb's whole output, which a failing row names.
pub(crate) fn log_path(mock_dir: &Path) -> PathBuf {
    crate::build_dir::ensure_under_target(mock_dir, &["mockspace-check"]).join("tests.log")
}

/// What the row says of the verb's end: the result and the first line of the message.
pub(crate) fn outcome(status: &ExitStatus) -> (CheckResult, String) {
    use std::os::unix::process::ExitStatusExt;
    match status.code() {
        Some(c) if c == i32::from(exit::PASSED) => {
            (CheckResult::Pass, "mock test --read-only green".into())
        },
        Some(c) if c == i32::from(exit::FAILED) => {
            (CheckResult::Fail, "mock test --read-only failed".into())
        },
        Some(c) if c == i32::from(exit::NOTHING_TO_TEST) => {
            (CheckResult::Warn, "nothing was found to test".into())
        },
        Some(c) if c == i32::from(exit::COULD_NOT_RUN) => {
            (
                CheckResult::Fail,
                "mock test --read-only could not run".into(),
            )
        },
        Some(c) => {
            (
                CheckResult::Fail,
                format!("mock test --read-only ended with the code {c}"),
            )
        },
        None => {
            match status.signal() {
                Some(s) => {
                    (
                        CheckResult::Fail,
                        format!("mock test --read-only ended by signal {s}"),
                    )
                },
                None => {
                    (
                        CheckResult::Fail,
                        "mock test --read-only ended with no code".into(),
                    )
                },
            }
        },
    }
}

/// The verb's command: `program`, the mock directory and the lint-rules dependency this engine
/// was started with, then `test --read-only`; every variable that begins `GIT_` removed.
pub(crate) fn command(program: &Path, cfg: &Config, lint_rules_dep: Option<&str>) -> Command {
    let mut cmd = Command::new(program);
    cmd.arg("--dir").arg(&cfg.mock_dir);
    if let Some(dep) = lint_rules_dep {
        cmd.arg("--mockspace-lint-rules-dep").arg(dep);
    }
    cmd.args(["test", "--read-only"])
        .current_dir(&cfg.repo_root);
    without_git_variables(&mut cmd, std::env::vars_os().map(|(name, _)| name));
    cmd
}

/// Removes from what `cmd` starts every variable of `names` that begins `GIT_`, so a report
/// started inside a hook tests as one started by hand.
pub(crate) fn without_git_variables(
    cmd: &mut Command,
    names: impl IntoIterator<Item = std::ffi::OsString>,
) {
    for name in names {
        if name.to_str().is_some_and(|n| n.starts_with("GIT_")) {
            cmd.env_remove(name);
        }
    }
}

/// The dependency argument this engine was started with.
fn started_with_dep() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--mockspace-lint-rules-dep")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Runs the verb as `program` and answers the row: its result and the lines it prints.
pub(crate) fn run_with(
    program: &Path,
    cfg: &Config,
    dep: Option<&str>,
) -> (CheckResult, Vec<String>) {
    let log = log_path(&cfg.mock_dir);
    let opened = std::fs::File::create(&log).and_then(|f| f.try_clone().map(|g| (f, g)));
    let (out, err) = match opened {
        Ok(pair) => pair,
        Err(e) => {
            return (CheckResult::Fail, vec![format!(
                "could not write {}: {e}",
                log.display()
            )]);
        },
    };
    // The file of failures is emptied before the verb starts, so a verb that ends before its own
    // run starts, or never starts, names nothing of an earlier report's.
    let listing = crate::suite::read_only::path(&cfg.mock_dir);
    if let Err(e) = crate::suite::read_only::clear(&cfg.mock_dir) {
        return (CheckResult::Fail, vec![format!(
            "could not write {}: {e}",
            listing.display()
        )]);
    }
    let mut cmd = command(program, cfg, dep);
    cmd.stdout(out).stderr(err);
    let status = match cmd.status() {
        Ok(s) => s,
        Err(e) => {
            return (CheckResult::Fail, vec![format!(
                "could not run {}: {e}",
                program.display()
            )]);
        },
    };
    let (result, first) = outcome(&status);
    let mut lines = vec![first];
    if result == CheckResult::Fail || result == CheckResult::Warn {
        lines.push(format!("output: {}", log.display()));
    }
    if result == CheckResult::Fail {
        let listed = std::fs::read_to_string(&listing)
            .map(|t| crate::suite::read_only::parse(&t))
            .unwrap_or_default();
        for tree in &listed.trees {
            lines.push(format!("failed tree: {tree}"));
        }
        for (binary, name) in &listed.tests {
            lines.push(format!("failed test: {name} in {binary}"));
        }
    }
    (result, lines)
}

/// The row for this report.
pub(crate) fn row(cfg: &Config) -> (CheckResult, Vec<String>) {
    match std::env::current_exe() {
        Ok(me) => run_with(&me, cfg, started_with_dep().as_deref()),
        Err(e) => {
            (CheckResult::Fail, vec![format!(
                "could not find this engine's executable: {e}"
            )])
        },
    }
}

#[cfg(test)]
#[path = "check_tests_row_tests.rs"]
mod tests;
