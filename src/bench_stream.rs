//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `mock bench test` makes of the text one `cargo test` printed, read as one
//! stream in the order it was written and split into sections.
//!
//! A section opens at a `Running <target>` or `Doc-tests <crate>` line and ends
//! at the next; what comes before the first belongs to no binary. The sections
//! are told apart by the text and by nothing else, since a manifest would name a
//! target and still not say whether it finished:
//!
//! - A section with a `test result:` line is counted from it.
//! - A section that announced `running <n> tests` and has no result line is one
//!   failed binary, whatever cargo's own exit says: it aborted, or it ended the
//!   process itself. The tests it reported are counted by their results, and the
//!   announced less the reported are counted as aborted.
//! - A section with neither a `running` line nor a result line is a target that
//!   reports no tests, a `harness = false` target among them. It carries none and
//!   is a failed binary only where cargo says its process did not exit
//!   successfully.
//!
//! Standard output and standard error are one pipe for this reason: the k-th
//! group of one stream is not the k-th `Running` line of the other where a
//! target prints no group, which is exactly where a failure is otherwise hidden.

/// How a binary that announced its tests ended with nothing said of it.
pub(crate) const NO_RESULT: &str = "ended with no result line";

/// What a whole `cargo test` printed, counted.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Reading {
    pub passed:   u64,
    pub failed:   u64,
    pub ignored:  u64,
    /// The tests a failed binary announced and did not report.
    pub aborted:  u64,
    /// Every binary that did not finish, in the order cargo ran them.
    pub binaries: Vec<FailedBinary>,
}

/// One binary that did not finish.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FailedBinary {
    /// The target as cargo names it on its `Running` line.
    pub target:  String,
    /// How it ended, in cargo's words, or [`NO_RESULT`].
    pub ended:   String,
    /// The tests it announced and did not report.
    pub aborted: u64,
}

impl Reading {
    /// Whether any binary announced a test, finished or not.
    pub(crate) fn carries_tests(&self) -> bool {
        self.passed + self.failed + self.ignored + self.aborted > 0
    }
}

/// The target a `Running` or `Doc-tests` line opens, as cargo names it.
fn opens_a_section(line: &str) -> Option<String> {
    // Cargo indents these lines to the width of its status column; a line of a
    // test's own output that starts with the word is not one.
    if !line.starts_with(' ') {
        return None;
    }
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix("Running ") {
        return Some(rest.split(" (").next().unwrap_or(rest).trim().to_string());
    }
    t.starts_with("Doc-tests ").then(|| t.to_string())
}

/// The count a `running <n> test(s)` line announces.
fn announced(line: &str) -> Option<u64> {
    let rest = line.strip_prefix("running ")?;
    let (n, tail) = rest.split_once(' ')?;
    matches!(tail, "test" | "tests").then(|| n.parse().ok())?
}

/// What a `test <name> ... <result>` line reports: passed, failed or ignored.
fn reported(line: &str) -> Option<&'static str> {
    let rest = line.strip_prefix("test ")?;
    let (_, result) = rest.rsplit_once(" ... ")?;
    match result {
        "ok" => Some("passed"),
        "FAILED" => Some("failed"),
        r if r.starts_with("ignored") => Some("ignored"),
        _ => None,
    }
}

/// How cargo says a process ended: the parenthesised tail of its
/// `process didn't exit successfully` line, as `signal: 6, SIGABRT: process
/// abort signal` or `exit status: 3`.
fn how_it_ended(line: &str) -> Option<String> {
    let t = line.trim();
    t.starts_with("process didn't exit successfully")
        .then_some(())?;
    let at = t.rfind(" (")?;
    Some(t[at + 2 ..].trim_end_matches(')').to_string())
}

/// One section while it is read.
struct Section {
    target:     String,
    lines:      Vec<String>,
    announced:  Option<u64>,
    reported:   [u64; 3],
    has_result: bool,
    ended:      Option<String>,
}

impl Section {
    fn new(target: String) -> Self {
        Self {
            target,
            lines: Vec::new(),
            announced: None,
            reported: [0; 3],
            has_result: false,
            ended: None,
        }
    }

    fn take(&mut self, line: &str) {
        if self.announced.is_none() {
            self.announced = announced(line);
        }
        match reported(line) {
            Some("passed") => self.reported[0] += 1,
            Some("failed") => self.reported[1] += 1,
            Some("ignored") => self.reported[2] += 1,
            _ => {},
        }
        if line.trim_start().starts_with("test result:") {
            self.has_result = true;
        }
        if self.ended.is_none() {
            self.ended = how_it_ended(line);
        }
        self.lines.push(line.to_string());
    }

    /// Adds this section to what has been read.
    fn close(self, into: &mut Reading) {
        if self.has_result {
            let (p, f, i) = crate::bench::parse_test_result_lines(&self.lines.join("\n"));
            into.passed += p;
            into.failed += f;
            into.ignored += i;
            return;
        }
        let Some(announced) = self.announced else {
            // Reports no tests. Only cargo saying its process did not exit
            // successfully makes it a failed binary.
            if let Some(ended) = self.ended {
                into.binaries.push(FailedBinary {
                    target: self.target,
                    ended,
                    aborted: 0,
                });
            }
            return;
        };
        let reported: u64 = self.reported.iter().sum();
        let aborted = announced.saturating_sub(reported);
        into.passed += self.reported[0];
        into.failed += self.reported[1];
        into.ignored += self.reported[2];
        into.aborted += aborted;
        into.binaries.push(FailedBinary {
            target: self.target,
            ended: self.ended.unwrap_or_else(|| NO_RESULT.to_string()),
            aborted,
        });
    }
}

/// Reads the whole output of one `cargo test`.
pub(crate) fn read(text: &str) -> Reading {
    let mut out = Reading::default();
    let mut open: Option<Section> = None;
    for line in text.lines() {
        if let Some(target) = opens_a_section(line) {
            if let Some(done) = open.take() {
                done.close(&mut out);
            }
            open = Some(Section::new(target));
        } else if let Some(s) = open.as_mut() {
            s.take(line);
        }
    }
    if let Some(done) = open {
        done.close(&mut out);
    }
    out
}

#[cfg(test)]
#[path = "bench_stream_tests.rs"]
mod tests;
