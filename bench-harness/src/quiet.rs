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

/// The bounds a bench can declare, named as the record names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    /// `cpu_pressure_max`: a percent, over the window.
    CpuPressureMax,
    /// `processes_max`: a count, at the start and at the end.
    ProcessesMax,
}

impl Bound {
    /// The name of the bound, as the configuration and the record spell it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CpuPressureMax => "cpu_pressure_max",
            Self::ProcessesMax => "processes_max",
        }
    }
}

impl std::fmt::Display for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The one reading the pressure bound is compared with: the window's mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Window {
    /// The mean pressure over the window.
    Window,
}

/// The readings the count bound is compared with: the processes at the start
/// and at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Moment {
    /// The reading taken before the timed worker processes.
    Start,
    /// The reading taken after them.
    End,
}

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

/// The comparison of one bound with one reading, written as
/// `{"bound": .., "reading": .., "limit": .., "value": ..}`. The bound says what
/// the other keys can hold: a percent bound is compared with the window and holds
/// percents, a count bound with the start or the end and holds counts, so a
/// count is written as a count and a bound cannot meet a reading it is not about.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "bound", rename_all = "snake_case")]
pub enum Check {
    /// `cpu_pressure_max` against the window's mean pressure.
    CpuPressureMax {
        /// The reading it was compared with.
        reading: Window,
        /// The bound's value, in percent.
        limit:   f64,
        /// What the machine gave, `None` where it gave nothing.
        value:   Option<f64>,
    },
    /// `processes_max` against the processes at the start or at the end.
    ProcessesMax {
        /// The reading it was compared with.
        reading: Moment,
        /// The bound's value, a count.
        limit:   u64,
        /// What the machine gave, `None` where it gave nothing.
        value:   Option<u64>,
    },
}

impl Check {
    /// The bound this checks.
    #[must_use]
    pub const fn bound(&self) -> Bound {
        match self {
            Self::CpuPressureMax {
                ..
            } => Bound::CpuPressureMax,
            Self::ProcessesMax {
                ..
            } => Bound::ProcessesMax,
        }
    }

    /// Whether the machine gave a value for it.
    #[must_use]
    pub const fn has_value(&self) -> bool {
        match self {
            Self::CpuPressureMax {
                value,
                ..
            } => value.is_some(),
            Self::ProcessesMax {
                value,
                ..
            } => value.is_some(),
        }
    }

    /// Whether its value is over its limit. A value equal to the limit is within
    /// it, and a check with no value is not over.
    #[must_use]
    pub fn is_over(&self) -> bool {
        match *self {
            Self::CpuPressureMax {
                limit,
                value: Some(v),
                ..
            } => v > limit,
            Self::ProcessesMax {
                limit,
                value: Some(v),
                ..
            } => v > limit,
            _ => false,
        }
    }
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
        } else if checks.iter().any(Check::is_over) {
            Self::Unmet
        } else if checks.iter().any(Check::has_value) {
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

/// The record's `execution.quiet`: the checks and the verdict they come to. It
/// holds the checks alone, and the verdict is worked out from them whenever it
/// is asked or written, so no value of it states a verdict its checks do not
/// give.
#[derive(Clone, Debug, PartialEq)]
pub struct Execution {
    checks: Vec<Check>,
}

impl Serialize for Execution {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut out = s.serialize_struct("Execution", 2)?;
        out.serialize_field("verdict", &self.verdict())?;
        out.serialize_field("checks", &self.checks)?;
        out.end()
    }
}

impl Execution {
    /// The comparisons the declared bounds make with a cell's readings.
    #[must_use]
    pub fn of(quiet: &Quiet, observed: &Observed) -> Self {
        let mut checks = Vec::new();
        if let Some(limit) = quiet.cpu_pressure_max {
            checks.push(Check::CpuPressureMax {
                reading: Window::Window,
                limit,
                value: observed.window_cpu_pressure,
            });
        }
        if let Some(limit) = quiet.processes_max {
            for (reading, r) in [(Moment::Start, &observed.start), (Moment::End, &observed.end)] {
                checks.push(Check::ProcessesMax {
                    reading,
                    limit,
                    value: r.processes,
                });
            }
        }
        Self {
            checks,
        }
    }

    /// One check for each comparison.
    #[must_use]
    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    /// The verdict, [`Verdict::of`] the checks.
    #[must_use]
    pub fn verdict(&self) -> Verdict {
        Verdict::of(&self.checks)
    }

    /// The declared bounds none of whose checks has a value, that `named` does
    /// not hold yet; each is added to `named`. A run keeps one `named` for all
    /// its cells, so each bound is named once a run.
    pub fn unread_bounds(&self, named: &mut BTreeSet<Bound>) -> Vec<Bound> {
        let mut out = Vec::new();
        for c in &self.checks {
            let read = self
                .checks
                .iter()
                .any(|o| o.bound() == c.bound() && o.has_value());
            if !read && named.insert(c.bound()) {
                out.push(c.bound());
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
        assert_eq!((e.verdict(), e.checks().len()), (Verdict::Undeclared, 0));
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
            Check::CpuPressureMax {
                reading: Window::Window,
                limit:   10.0,
                value:   Some(7.5),
            },
            Check::ProcessesMax {
                reading: Moment::Start,
                limit:   4,
                value:   Some(3),
            },
            Check::ProcessesMax {
                reading: Moment::End,
                limit:   4,
                value:   Some(5),
            },
        ];
        assert_eq!(e.checks(), want, "{:?}", e.checks());
        // A bound not declared makes no check.
        let only = Execution::of(&quiet(None, Some(4)), &o);
        assert_eq!(only.checks(), &want[1 ..]);
        let only = Execution::of(&quiet(Some(10.0), None), &o);
        assert_eq!(only.checks(), &want[.. 1]);
    }

    /// A check is written with the four keys the record has, the bound and the
    /// reading in lowercase, a count as a count and a percent as a number, and a
    /// reading the bound is not about is refused when the record is read.
    ///
    /// Mutation that fails it: a count bound written as a fraction, a bound or a
    /// reading spelled otherwise, or a count bound read with the window.
    #[test]
    fn a_check_is_written_as_the_record_has_it_and_a_count_as_a_count() {
        let e = Execution::of(
            &quiet(Some(10.0), Some(0)),
            &observed(Some(3), None, Some(7.5)),
        );
        let json = serde_json::to_string(&e).expect("serialises");
        assert_eq!(
            json,
            r#"{"verdict":"unmet","checks":[{"bound":"cpu_pressure_max","reading":"window","limit":10.0,"value":7.5},{"bound":"processes_max","reading":"start","limit":0,"value":3},{"bound":"processes_max","reading":"end","limit":0,"value":null}]}"#
        );
        // The checks read back as they were written.
        let v: serde_json::Value = serde_json::from_str(&json).expect(&json);
        let back: Vec<Check> = serde_json::from_value(v["checks"].clone()).expect(&json);
        assert_eq!(back, e.checks());
        // A reading the bound is not about, a fraction for a count, an unknown
        // bound and an unknown reading are refused.
        for bad in [
            r#"{"bound":"processes_max","reading":"window","limit":0,"value":1}"#,
            r#"{"bound":"cpu_pressure_max","reading":"start","limit":1.0,"value":1.0}"#,
            r#"{"bound":"processes_max","reading":"end","limit":0.5,"value":1}"#,
            r#"{"bound":"load_max","reading":"window","limit":1.0,"value":1.0}"#,
            r#"{"bound":"processes_max","reading":"middle","limit":1,"value":1}"#,
        ] {
            assert!(serde_json::from_str::<Check>(bad).is_err(), "{bad}");
        }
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
            assert_eq!(e.verdict(), want, "{why}: {:?}", e.checks());
        }
    }

    /// The verdict is worked out again from the checks of a record and nothing
    /// else: each record below is fixed text as a run writes it, its verdict is
    /// written out by hand, and the checks read from the text give that verdict.
    ///
    /// Mutation that fails it: `>=` for `>` in the comparison of a value with its
    /// limit.
    #[test]
    fn the_verdict_is_worked_out_again_from_the_checks_in_the_record() {
        use Verdict::*;
        let records: [(&str, Verdict); 6] = [
            (r#"{"verdict":"undeclared","checks":[]}"#, Undeclared),
            (
                r#"{"verdict":"met","checks":[
                    {"bound":"cpu_pressure_max","reading":"window","limit":5.0,"value":5.0}]}"#,
                Met,
            ),
            (
                r#"{"verdict":"unmet","checks":[
                    {"bound":"processes_max","reading":"start","limit":1,"value":1},
                    {"bound":"processes_max","reading":"end","limit":1,"value":2}]}"#,
                Unmet,
            ),
            (
                r#"{"verdict":"unknown","checks":[
                    {"bound":"cpu_pressure_max","reading":"window","limit":5.0,"value":null},
                    {"bound":"processes_max","reading":"start","limit":1,"value":null},
                    {"bound":"processes_max","reading":"end","limit":1,"value":null}]}"#,
                Unknown,
            ),
            (
                r#"{"verdict":"met","checks":[
                    {"bound":"cpu_pressure_max","reading":"window","limit":5.0,"value":null},
                    {"bound":"processes_max","reading":"start","limit":1,"value":1},
                    {"bound":"processes_max","reading":"end","limit":1,"value":null}]}"#,
                Met,
            ),
            (
                r#"{"verdict":"unmet","checks":[
                    {"bound":"cpu_pressure_max","reading":"window","limit":5.0,"value":5.5},
                    {"bound":"processes_max","reading":"start","limit":1,"value":null},
                    {"bound":"processes_max","reading":"end","limit":1,"value":0}]}"#,
                Unmet,
            ),
        ];
        for (text, want) in records {
            let v: serde_json::Value = serde_json::from_str(text).expect(text);
            let checks: Vec<Check> = serde_json::from_value(v["checks"].clone()).expect(text);
            assert_eq!(Verdict::of(&checks), want, "{text}");
            let stated: Verdict = serde_json::from_value(v["verdict"].clone()).expect(text);
            assert_eq!(
                stated, want,
                "the record states what the checks give: {text}"
            );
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
            Bound::CpuPressureMax,
            Bound::ProcessesMax
        ]);
        // The next cell reads nothing for them either: they are not named again.
        assert!(blind.unread_bounds(&mut named).is_empty());
        // A new run, one cell that read the count at its end only and nothing of
        // the pressure.
        let mut named = BTreeSet::new();
        let half = Execution::of(&q, &observed(None, Some(0), None));
        assert_eq!(half.unread_bounds(&mut named), [Bound::CpuPressureMax]);
        // A bound the bench did not declare is not named.
        let mut named = BTreeSet::new();
        let one = Execution::of(&quiet(None, Some(1)), &observed(None, None, Some(1.0)));
        assert_eq!(one.unread_bounds(&mut named), [Bound::ProcessesMax]);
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
