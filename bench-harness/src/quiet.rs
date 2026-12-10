//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a bench says it needs of the machine, and whether a cell met it.
//!
//! A bench declares `[quiet]` at any level it can declare `timing`: the root,
//! a bench, a sections-form member's own table, a sweep. The levels merge key by
//! key, a key a level leaves out being the one above it, and the list of process
//! names is one key, replaced whole. No bound ships: a bound that no level
//! declares is not compared.
//!
//! A cell's readings are compared with the bounds, and the comparisons, each with
//! the reading it was made against, are the cell's checks. The verdict is worked
//! out from the checks alone, so a reader of the record can work it out again.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::observe::Observed;

/// The process names counted where no level names a list.
pub const DEFAULT_PROCESSES: [&str; 2] = ["cargo", "rustc"];

/// The bound `cpu_pressure_max` in a check: a percent, over the window.
pub const CPU_PRESSURE_MAX: &str = "cpu_pressure_max";

/// The bound `processes_max` in a check: a count, at the start and at the end.
pub const PROCESSES_MAX: &str = "processes_max";

/// One level's `[quiet]`, every key optional.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QuietOverride {
    /// The most the machine's CPU pressure may grow over the window, in percent
    /// of the window. Not negative and not infinite.
    #[serde(default, deserialize_with = "de_bound", skip_serializing_if = "Option::is_none")]
    pub cpu_pressure_max: Option<f64>,
    /// The most processes on the list that may be running outside the driver's
    /// tree, at the start and at the end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processes_max:    Option<u64>,
    /// The process names to count. One key, replaced whole by a level that names
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processes:        Option<Vec<String>>,
}

/// Deserialize a percent bound, refusing a negative one and a non-finite one.
fn de_bound<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    use serde::de::Error;
    let v = Option::<f64>::deserialize(d)?;
    match v {
        Some(x) if !x.is_finite() || x < 0.0 => {
            Err(D::Error::custom(format!(
                "`cpu_pressure_max` is {x}: a bound is a number of percent, not negative and \
             not infinite"
            )))
        },
        other => Ok(other),
    }
}

impl QuietOverride {
    /// This level over the one `below` it: each key this level names, and the
    /// key below where it does not.
    #[must_use]
    pub fn over(&self, below: &Self) -> Self {
        Self {
            cpu_pressure_max: self.cpu_pressure_max.or(below.cpu_pressure_max),
            processes_max:    self.processes_max.or(below.processes_max),
            processes:        self.processes.clone().or_else(|| below.processes.clone()),
        }
    }
}

/// The bounds and the list of one cell, every level merged. These are the
/// record's `config.quiet`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Quiet {
    /// The pressure bound, or none.
    pub cpu_pressure_max: Option<f64>,
    /// The bound on the count, or none.
    pub processes_max:    Option<u64>,
    /// The names counted.
    pub processes:        Vec<String>,
}

impl Default for Quiet {
    fn default() -> Self {
        Self::resolve(&QuietOverride::default())
    }
}

impl Quiet {
    /// The cell's bounds from the levels merged: the default list is put in only
    /// here, after the merge, so it never overrides a level above.
    #[must_use]
    pub fn resolve(merged: &QuietOverride) -> Self {
        Self {
            cpu_pressure_max: merged.cpu_pressure_max,
            processes_max:    merged.processes_max,
            processes:        merged
                .processes
                .clone()
                .unwrap_or_else(|| DEFAULT_PROCESSES.iter().map(|s| (*s).to_string()).collect()),
        }
    }
}

/// The comparison of one bound with one reading.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Check {
    /// The bound: [`CPU_PRESSURE_MAX`] or [`PROCESSES_MAX`].
    pub bound:   String,
    /// The reading it was compared with: `window`, `start` or `end`.
    pub reading: String,
    /// The bound's value.
    pub limit:   f64,
    /// What the machine gave, `None` where it gave nothing.
    pub value:   Option<f64>,
}

/// What the checks come to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// The bench declares no bound.
    Undeclared,
    /// Some value is over its limit.
    Unmet,
    /// No value is over its limit and at least one check has a value.
    Met,
    /// Bounds are declared and no check has a value.
    Unknown,
}

impl Verdict {
    /// The verdict of a list of checks and of nothing else. A value equal to its
    /// limit is within it, and a check with no value takes no part.
    #[must_use]
    pub fn of(checks: &[Check]) -> Self {
        if checks.is_empty() {
            Self::Undeclared
        } else if checks.iter().any(|c| c.value.is_some_and(|v| v > c.limit)) {
            Self::Unmet
        } else if checks.iter().any(|c| c.value.is_some()) {
            Self::Met
        } else {
            Self::Unknown
        }
    }

    /// Whether a cell with this verdict writes its row, given that its
    /// `after_cell` hook did not fail it. `Unknown` writes it until what it
    /// projects is decided.
    #[must_use]
    pub fn writes_row(self, hook_failed: bool) -> bool {
        !hook_failed && self != Self::Unmet
    }
}

/// The record's `execution.quiet`: the verdict and the checks it comes from.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Execution {
    /// The verdict, [`Verdict::of`] the checks.
    pub verdict: Verdict,
    /// One check for each comparison.
    pub checks:  Vec<Check>,
}

impl Execution {
    /// The comparisons the declared bounds make with a cell's readings, and their
    /// verdict.
    #[must_use]
    pub fn of(quiet: &Quiet, observed: &Observed) -> Self {
        let mut checks = Vec::new();
        if let Some(limit) = quiet.cpu_pressure_max {
            checks.push(Check {
                bound: CPU_PRESSURE_MAX.into(),
                reading: "window".into(),
                limit,
                value: observed.window_cpu_pressure,
            });
        }
        if let Some(limit) = quiet.processes_max {
            for (reading, r) in [("start", &observed.start), ("end", &observed.end)] {
                checks.push(Check {
                    bound:   PROCESSES_MAX.into(),
                    reading: reading.into(),
                    limit:   limit as f64,
                    value:   r.processes.map(|p| p as f64),
                });
            }
        }
        Self {
            verdict: Verdict::of(&checks),
            checks,
        }
    }

    /// The declared bounds none of whose checks has a value, that `named` does
    /// not hold yet; each is added to `named`. A run keeps one `named` for all
    /// its cells, so each bound is named once a run.
    pub fn unread_bounds(&self, named: &mut BTreeSet<String>) -> Vec<String> {
        let mut out = Vec::new();
        for c in &self.checks {
            let read = self
                .checks
                .iter()
                .any(|o| o.bound == c.bound && o.value.is_some());
            if !read && named.insert(c.bound.clone()) {
                out.push(c.bound.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observe::Reading;

    fn reading(processes: Option<u64>) -> Reading {
        Reading {
            cpu_pressure_total_us: Some(0),
            load_1m: Some(0.5),
            processes,
        }
    }

    fn observed(start: Option<u64>, end: Option<u64>, window: Option<f64>) -> Observed {
        Observed {
            start:               reading(start),
            end:                 reading(end),
            window_s:            2.0,
            window_cpu_pressure: window,
        }
    }

    fn quiet(cpu: Option<f64>, procs: Option<u64>) -> Quiet {
        Quiet {
            cpu_pressure_max: cpu,
            processes_max: procs,
            ..Quiet::default()
        }
    }

    /// No bound ships: a bench that declares none has none, and the list is the
    /// default one; with no bound there is nothing to compare, so the verdict is
    /// `undeclared` whatever the machine did.
    ///
    /// Mutation that fails it: a default bound, or a default list other than
    /// `cargo` and `rustc`.
    #[test]
    fn no_bound_is_declared_by_default() {
        let q = Quiet::default();
        assert_eq!((q.cpu_pressure_max, q.processes_max), (None, None));
        assert_eq!(q.processes, ["cargo", "rustc"]);
        assert_eq!(Quiet::resolve(&QuietOverride::default()), q);
        let busy = observed(Some(500), Some(500), Some(100.0));
        let e = Execution::of(&q, &busy);
        assert_eq!((e.verdict, e.checks.len()), (Verdict::Undeclared, 0));
    }

    /// Each bound is compared with the reading it is about, and with no other:
    /// the pressure bound with the window's mean, the count bound with the
    /// processes of the start and of the end, in that order. The readings differ
    /// in every slot, so a pair planted wrong gives another value.
    ///
    /// Mutation that fails it: the count bound compared with the other reading, or
    /// the pressure bound with a total or the load.
    #[test]
    fn each_bound_is_compared_with_its_readings() {
        let mut o = observed(Some(3), Some(5), Some(7.5));
        o.start.cpu_pressure_total_us = Some(111);
        o.end.cpu_pressure_total_us = Some(222);
        o.start.load_1m = Some(9.0);
        let e = Execution::of(&quiet(Some(10.0), Some(4)), &o);
        let want = [
            ("cpu_pressure_max", "window", 10.0, Some(7.5)),
            ("processes_max", "start", 4.0, Some(3.0)),
            ("processes_max", "end", 4.0, Some(5.0)),
        ];
        assert_eq!(e.checks.len(), 3, "{:?}", e.checks);
        for (c, (bound, reading, limit, value)) in e.checks.iter().zip(want) {
            assert_eq!(
                (c.bound.as_str(), c.reading.as_str(), c.limit, c.value),
                (bound, reading, limit, value)
            );
        }
        // A bound not declared makes no check.
        let only = Execution::of(&quiet(None, Some(4)), &o);
        assert_eq!(
            only.checks
                .iter()
                .map(|c| c.reading.as_str())
                .collect::<Vec<_>>(),
            ["start", "end"]
        );
        let only = Execution::of(&quiet(Some(10.0), None), &o);
        assert_eq!(only.checks.len(), 1);
    }

    /// The four verdicts, a table, with a value equal to its limit within it and
    /// a check with no value taking no part.
    ///
    /// Mutation that fails it: `>=` for `>`, a value-less check counted as over or
    /// as within, or `met` given where every check is value-less.
    #[test]
    fn the_verdict_is_undeclared_unmet_met_or_unknown() {
        use Verdict::*;
        type Bounds = (Option<f64>, Option<u64>);
        type Readings = (Option<u64>, Option<u64>, Option<f64>);
        let table: [(Bounds, Readings, Verdict, &str); 11] = [
            // (cpu bound, count bound), (start, end, window) -> verdict
            (
                (None, None),
                (Some(0), Some(0), Some(100.0)),
                Undeclared,
                "no bound declared",
            ),
            (
                (Some(10.0), None),
                (Some(0), Some(0), Some(10.0)),
                Met,
                "equal to the limit is within",
            ),
            (
                (Some(10.0), None),
                (Some(0), Some(0), Some(10.1)),
                Unmet,
                "over",
            ),
            (
                (None, Some(0)),
                (Some(0), Some(0), None),
                Met,
                "zero within zero",
            ),
            (
                (None, Some(0)),
                (Some(1), Some(0), None),
                Unmet,
                "over at the start",
            ),
            (
                (None, Some(0)),
                (Some(0), Some(1), None),
                Unmet,
                "over at the end",
            ),
            (
                (None, Some(2)),
                (Some(2), Some(2), None),
                Met,
                "equal at both",
            ),
            (
                (Some(10.0), Some(2)),
                (None, None, None),
                Unknown,
                "bounds declared, nothing read",
            ),
            (
                (Some(10.0), Some(2)),
                (None, Some(1), None),
                Met,
                "a check with no value takes no part",
            ),
            (
                (Some(10.0), Some(2)),
                (Some(3), None, None),
                Unmet,
                "one value over, the rest unread",
            ),
            (
                (Some(10.0), None),
                (Some(9), Some(9), None),
                Unknown,
                "the declared bound was read nothing for",
            ),
        ];
        for ((cpu, procs), (start, end, window), want, why) in table {
            let e = Execution::of(&quiet(cpu, procs), &observed(start, end, window));
            assert_eq!(e.verdict, want, "{why}: {:?}", e.checks);
        }
    }

    /// The verdict is worked out again from the checks in the record and nothing
    /// else: the record's `execution.quiet`, read back as JSON, gives the verdict
    /// it states.
    ///
    /// Mutation that fails it: a verdict that depends on the readings or the
    /// bounds and not on the checks alone.
    #[test]
    fn the_verdict_is_worked_out_again_from_the_checks_in_the_record() {
        for (q, o) in [
            (
                quiet(Some(5.0), Some(1)),
                observed(Some(0), Some(2), Some(1.0)),
            ),
            (quiet(Some(5.0), Some(1)), observed(None, None, None)),
            (
                quiet(Some(5.0), Some(1)),
                observed(Some(1), Some(1), Some(5.0)),
            ),
            (quiet(None, None), observed(Some(9), Some(9), Some(99.0))),
        ] {
            let e = Execution::of(&q, &o);
            let json = serde_json::to_string(&e).expect("serialises");
            let v: serde_json::Value = serde_json::from_str(&json).expect(&json);
            let checks: Vec<Check> = serde_json::from_value(v["checks"].clone()).expect(&json);
            let stated: Verdict = serde_json::from_value(v["verdict"].clone()).expect(&json);
            assert_eq!(Verdict::of(&checks), stated, "{json}");
            assert!(
                ["undeclared", "unmet", "met", "unknown"].contains(&v["verdict"].as_str().unwrap()),
                "{json}"
            );
            // A value that was not read is `null`, and the key is there.
            for c in v["checks"].as_array().unwrap() {
                assert!(c.get("value").is_some(), "{json}");
            }
        }
    }

    /// The driver names each declared bound it reads nothing for once a run: a
    /// bound none of whose checks has a value, named the first cell it comes up
    /// in and not again; a bound with one value is read.
    ///
    /// Mutation that fails it: a bound named in every cell, a bound named that was
    /// read at one of its two readings, or a bound named that was not declared.
    #[test]
    fn the_driver_names_each_declared_bound_it_reads_nothing_for_once_a_run() {
        let mut named = BTreeSet::new();
        let q = quiet(Some(10.0), Some(1));
        let blind = Execution::of(&q, &observed(None, None, None));
        assert_eq!(blind.unread_bounds(&mut named), [
            "cpu_pressure_max",
            "processes_max"
        ]);
        // The next cell reads nothing for them either: they are not named again.
        assert!(blind.unread_bounds(&mut named).is_empty());
        // A new run, one cell that read the count at its end only and nothing of
        // the pressure.
        let mut named = BTreeSet::new();
        let half = Execution::of(&q, &observed(None, Some(0), None));
        assert_eq!(half.unread_bounds(&mut named), ["cpu_pressure_max"]);
        // A bound the bench did not declare is not named.
        let mut named = BTreeSet::new();
        let one = Execution::of(&quiet(None, Some(1)), &observed(None, None, Some(1.0)));
        assert_eq!(one.unread_bounds(&mut named), ["processes_max"]);
        assert!(
            Execution::of(&Quiet::default(), &observed(None, None, None))
                .unread_bounds(&mut named)
                .is_empty()
        );
    }

    /// What a verdict projects: the row for `met`, `undeclared` and, until it is
    /// decided, `unknown`; none for `unmet`, and none for a cell whose hook failed
    /// whatever its verdict.
    ///
    /// Mutation that fails it: `unmet` writing its row, `unknown` withheld, or a
    /// failed hook not withholding.
    #[test]
    fn a_verdict_projects_its_row_as_the_design_says() {
        for (v, hook_failed, writes) in [
            (Verdict::Met, false, true),
            (Verdict::Undeclared, false, true),
            (Verdict::Unknown, false, true),
            (Verdict::Unmet, false, false),
            (Verdict::Met, true, false),
            (Verdict::Undeclared, true, false),
            (Verdict::Unknown, true, false),
            (Verdict::Unmet, true, false),
        ] {
            assert_eq!(
                v.writes_row(hook_failed),
                writes,
                "{v:?} with the hook failed = {hook_failed}"
            );
        }
    }
}
