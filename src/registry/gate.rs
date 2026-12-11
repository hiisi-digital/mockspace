//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The gate on the keeper: what a run of `registry-cold` must show, at every point the bench
//! declares, before the constant of [`super::keeper`] names it. The judging is over a run read
//! into plain data, so each refusal is shown over a planted run; the reading of a committed run
//! and its tie to the code are separate.

use std::collections::BTreeMap;
use std::path::Path;

/// How many warm runs a first run's excess over the check from nothing may take to be earned
/// back: the gate's own bound, which a bench's config cannot move.
pub(crate) const FIRST_RUN_PAYBACK_MAX: f64 = 10.0;

/// The most cpu pressure, in percent, and the most build processes a deciding run may declare.
pub(crate) const CPU_PRESSURE_MAX: f64 = 10.0;
pub(crate) const PROCESSES_MAX: u64 = 2;

/// The arms of the directory's comparison, each held to the check from nothing.
pub(crate) const WARM_ARMS: [&str; 3] =
    ["registry_index_warm", "index_warm_churned", "index_warm_rollover"];

/// What the harness recorded of one arm at one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cell {
    pub median_ns: f64,
    pub ci_hi_ns:  f64,
}

/// What the harness said of a point's quiet: whether the machine was as quiet as the bench's
/// config declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quiet {
    Met,
    Unmet,
    /// The harness could not tell, or said something this reading does not know.
    Unknown,
    /// The bench declared no quiet, or the record holds no verdict.
    Undeclared,
}

impl Quiet {
    /// A verdict as the harness writes it. Anything it does not write is [`Quiet::Unknown`], and
    /// so is never met.
    pub(crate) fn of_verdict(verdict: Option<&str>) -> Self {
        match verdict {
            None | Some("undeclared") => Self::Undeclared,
            Some("met") => Self::Met,
            Some("unmet") => Self::Unmet,
            Some(_) => Self::Unknown,
        }
    }
}

/// One point of a run: its arms, and what the harness said of the machine.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Point {
    pub cells:         BTreeMap<String, Cell>,
    pub quiet:         Quiet,
    pub cpu_pressure:  Option<f64>,
    pub processes_max: Option<u64>,
}

/// A run of the bench, with whether it counts: not marked dirty, and built from the code the tree
/// holds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Run {
    pub name:    String,
    pub dirty:   bool,
    /// The inputs that differ between the run's commit and the tree.
    pub changed: Vec<String>,
    pub points:  BTreeMap<usize, Point>,
}

impl Run {
    pub(crate) fn counts(&self) -> bool {
        !self.dirty && self.changed.is_empty()
    }
}

/// Why a run does not pass.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Refusal {
    /// No run counts: none made from this code, or all dirty.
    NoCountingRun,
    PointMissing(usize),
    ArmMissing(usize, String),
    CellUnmet(usize),
    BoundLooser(usize),
    /// A warm arm's upper bound is above the check from nothing's median, at a point, by this much.
    WarmAbove(usize, String, f64),
    /// A first run's payback in warm runs, above the bound, or never.
    PaybackAbove(usize, f64),
    /// The ref arms are above the same comparison.
    RefAbove(usize, String, f64),
}

/// What the gate accepts: the directory, and whether the ref too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Accepted {
    pub ref_arms: bool,
}

fn cell<'a>(p: &'a Point, point: usize, arm: &str) -> Result<&'a Cell, Refusal> {
    p.cells
        .get(arm)
        .ok_or_else(|| Refusal::ArmMissing(point, arm.to_string()))
}

/// The refusals of one run against the points the bench declares; the ref arms are refused apart,
/// in the second answer.
fn judge(run: &Run, points: &[usize]) -> (Vec<Refusal>, Vec<Refusal>) {
    let (mut dir, mut refs) = (Vec::new(), Vec::new());
    for &n in points {
        let Some(p) = run.points.get(&n) else {
            dir.push(Refusal::PointMissing(n));
            continue;
        };
        if p.quiet != Quiet::Met {
            dir.push(Refusal::CellUnmet(n));
        }
        let loose = p.cpu_pressure.is_none_or(|c| c > CPU_PRESSURE_MAX)
            || p.processes_max.is_none_or(|m| m > PROCESSES_MAX);
        if loose {
            dir.push(Refusal::BoundLooser(n));
        }
        let Ok(cold) = cell(p, n, "registry_check") else {
            dir.push(Refusal::ArmMissing(n, "registry_check".to_string()));
            continue;
        };
        for arm in WARM_ARMS {
            match cell(p, n, arm) {
                Ok(c) if c.ci_hi_ns > cold.median_ns => {
                    dir.push(Refusal::WarmAbove(
                        n,
                        arm.to_string(),
                        c.ci_hi_ns - cold.median_ns,
                    ));
                },
                Ok(_) => {},
                Err(r) => dir.push(r),
            }
        }
        match (cell(p, n, "index_cold"), cell(p, n, "registry_index_warm")) {
            (Ok(first), Ok(warm)) => {
                let saved = cold.median_ns - warm.median_ns;
                let excess = first.median_ns - cold.median_ns;
                let payback = if saved > 0.0 { excess / saved } else { f64::INFINITY };
                if excess > 0.0 && payback > FIRST_RUN_PAYBACK_MAX {
                    dir.push(Refusal::PaybackAbove(n, payback));
                }
            },
            (Err(r), _) | (_, Err(r)) => dir.push(r),
        }
        match (cell(p, n, "ref_check"), cell(p, n, "ref_index_warm")) {
            (Ok(c), Ok(w)) if w.ci_hi_ns <= c.median_ns => {},
            (Ok(c), Ok(w)) => {
                refs.push(Refusal::RefAbove(
                    n,
                    "ref_index_warm".to_string(),
                    w.ci_hi_ns - c.median_ns,
                ));
            },
            (Err(r), _) | (_, Err(r)) => refs.push(r),
        }
    }
    (dir, refs)
}

/// The gate over the runs of the bench found, at the points the bench declares: every run that
/// counts must pass, so a pass cannot be had by running until one comes, and none counting is no
/// pass. The ref is accepted only where every counting run's ref arms pass too.
pub(crate) fn gate(runs: &[Run], points: &[usize]) -> Result<Accepted, Vec<Refusal>> {
    let counting: Vec<&Run> = runs.iter().filter(|r| r.counts()).collect();
    if counting.is_empty() {
        return Err(vec![Refusal::NoCountingRun]);
    }
    let mut refused = Vec::new();
    let mut ref_arms = true;
    for run in counting {
        let (dir, refs) = judge(run, points);
        refused.extend(dir);
        ref_arms &= refs.is_empty();
    }
    if refused.is_empty() {
        Ok(Accepted {
            ref_arms,
        })
    } else {
        Err(refused)
    }
}

/// The run directories of the bench under `results`, read into plain data. A point's meta that
/// cannot be read leaves the point out, which the gate refuses as missing.
pub(crate) fn read_runs(results: &Path, bench: &str) -> Vec<Run> {
    let mut by_run: BTreeMap<String, Run> = BTreeMap::new();
    let Ok(cells) = std::fs::read_dir(results.join(bench)) else {
        return Vec::new();
    };
    for cell_dir in cells.flatten() {
        let Some(n) = cell_dir
            .file_name()
            .to_str()
            .and_then(|s| s.rsplit_once("_n"))
            .and_then(|(_, n)| n.parse::<usize>().ok())
        else {
            continue;
        };
        for class in std::fs::read_dir(cell_dir.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            for run_dir in std::fs::read_dir(class.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let name = run_dir.file_name().to_string_lossy().into_owned();
                let run = by_run.entry(name.clone()).or_insert_with(|| {
                    Run {
                        dirty: name.ends_with("-dirty"),
                        name,
                        changed: Vec::new(),
                        points: BTreeMap::new(),
                    }
                });
                if let Some(p) = read_point(&run_dir.path().join("meta.json")) {
                    run.points.insert(n, p);
                }
            }
        }
    }
    by_run.into_values().collect()
}

fn read_point(meta: &Path) -> Option<Point> {
    let text = std::fs::read_to_string(meta).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mut cells = BTreeMap::new();
    for (arm, a) in v.get("analysis")?.as_object()? {
        let w = a.get("warm")?;
        cells.insert(arm.clone(), Cell {
            median_ns: w.get("median_ns")?.as_f64()?,
            ci_hi_ns:  w.get("ci_hi_ns")?.as_f64()?,
        });
    }
    let quiet = Quiet::of_verdict(
        v.pointer("/execution/quiet/verdict")
            .and_then(|q| q.as_str()),
    );
    Some(Point {
        cells,
        quiet,
        cpu_pressure: v
            .pointer("/config/quiet/cpu_pressure_max")
            .and_then(|c| c.as_f64()),
        processes_max: v
            .pointer("/config/quiet/processes_max")
            .and_then(|c| c.as_u64()),
    })
}
