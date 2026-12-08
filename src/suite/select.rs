//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which members run, which heavy tests in them do not, and which members a
//! finished run leaves green. Pure: everything it decides from is handed in,
//! so every rule here is a test away.

use std::collections::{BTreeMap, BTreeSet};

use super::fingerprint::Fingerprints;
use super::graph::Graph;
use super::history::{Flavour, Green, History, Red};
use super::junit::{Case, Outcome, package_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The members something they depend on has moved under since their suite
    /// last passed, heavy tests included unless their last pass still stands.
    Changed,
    /// Every member asked for, whatever moved. Heavy tests whose last pass
    /// still stands are still skipped, unless the cache is off too.
    Full,
    /// As `Changed`, with every heavy test skipped that has run before in this
    /// flavour and did not fail. New heavy tests, and ones that failed last
    /// time, still run. The members it reaches are not left green, since their
    /// heavy tests are owed.
    Cheap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The run asked for every member.
    Asked,
    /// No record of its suite ever passing in this flavour.
    NeverGreen,
    /// These members' own inputs moved since its suite last passed: itself,
    /// what it depends on, or both.
    Moved(Vec<String>),
    /// Nothing of its own or its closure's moved, so what moved is the
    /// workspace's: the lockfile, the toolchain, cargo's configuration.
    Workspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipWhy {
    /// It passed at its member's current fingerprint.
    Cached,
    /// A cheap run leaves it for the next full one.
    Deferred,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    pub binary: String,
    pub name:   String,
    pub why:    SkipWhy,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub run:          Vec<(String, Why)>,
    /// Members asked for and not run, since nothing they depend on moved.
    pub settled:      Vec<String>,
    /// Every heavy test known in the members that run, as (binary, name).
    pub heavy:        Vec<(String, String)>,
    pub skip:         Vec<Skip>,
    /// Test binaries of the members that run which are left out, since their
    /// inputs have not moved since they last ran whole and passed.
    pub reuse:        Vec<String>,
    /// Test binaries of the members that run whose last whole run failed at the
    /// fingerprint they have now, by the tests that failed. Every other test in
    /// them passed then and stands, so only these run.
    pub rerun:        BTreeMap<String, Vec<String>>,
    /// The listing each narrowing was made against, as a digest, by binary. A
    /// narrowing stands only against the same listing.
    pub rerun_listed: BTreeMap<String, String>,
}

impl Plan {
    /// Drops the heavy tests that no longer exist, whichever flavour
    /// remembered them, so none reaches the generated config or the skips.
    pub fn retain_live(&mut self, live: &super::live::Live) {
        let exists = |bin: &str, name: &str| live.get(bin).is_some_and(|t| t.contains(name));
        self.heavy.retain(|(b, n)| exists(b, n));
        self.skip.retain(|s| exists(&s.binary, &s.name));
        self.reuse.retain(|b| live.contains_key(b));
        // A name gone from a binary leaves nothing sound to narrow to, so the
        // binary runs whole.
        // And a binary that lists other tests than when it failed, at the same
        // fingerprint, holds tests nobody has run.
        let listed = &self.rerun_listed;
        self.rerun.retain(|b, names| {
            live.get(b).is_some_and(|t| {
                names.iter().all(|n| t.contains(n))
                    && listed.get(b).is_some_and(|d| *d == super::live::digest(t))
            })
        });
        self.rerun_listed.retain(|b, _| self.rerun.contains_key(b));
    }
}

pub struct Inputs<'a> {
    pub mode:       Mode,
    pub cache:      bool,
    pub candidates: &'a [String],
    pub fp:         &'a Fingerprints,
    pub graph:      &'a Graph,
    pub history:    &'a History,
    pub flavour:    &'a str,
    pub threshold:  f64,
}

pub fn plan(i: &Inputs) -> Plan {
    let empty = Flavour::default();
    let f = i.history.flavour(i.flavour).unwrap_or(&empty);
    let mut p = Plan::default();

    for name in i.candidates {
        let now = i.fp.full.get(name);
        let green = f.green.get(name);
        if i.mode == Mode::Full {
            p.run.push((name.clone(), Why::Asked));
            continue;
        }
        match green {
            Some(g) if Some(&g.full) == now => p.settled.push(name.clone()),
            None => p.run.push((name.clone(), Why::NeverGreen)),
            Some(g) => p.run.push((name.clone(), moved(name, g, i.fp, i.graph))),
        }
    }

    let running: BTreeSet<&str> = p.run.iter().map(|(n, _)| n.as_str()).collect();

    // A binary of a member that runs is left out when it ran whole and passed at
    // the inputs it has now. A full run asks for every binary, and without the
    // cache nothing is taken on an earlier pass.
    if i.cache && i.mode != Mode::Full {
        p.reuse = f
            .bins
            .iter()
            .filter(|(bin, at)| {
                running.contains(package_of(bin)) && i.fp.of_binary(bin) == Some(*at)
            })
            .map(|(bin, _)| bin.clone())
            .collect();
    }
    let reused: BTreeSet<&str> = p.reuse.iter().map(String::as_str).collect();

    // A binary that failed in some tests at the inputs it has now runs only those:
    // the rest passed in that same run. Without the cache, or on a full run,
    // nothing is taken on an earlier pass.
    if i.cache && i.mode != Mode::Full {
        p.rerun = f
            .red
            .iter()
            .filter(|(bin, red)| {
                running.contains(package_of(bin))
                    && !reused.contains(bin.as_str())
                    && i.fp.of_binary(bin) == Some(&red.at)
            })
            .map(|(bin, red)| (bin.clone(), red.names.clone()))
            .collect();
        p.rerun_listed = p
            .rerun
            .keys()
            .filter_map(|bin| f.red.get(bin).map(|r| (bin.clone(), r.listed.clone())))
            .collect();
    }

    p.heavy = i
        .history
        .heavy(i.flavour, i.threshold)
        .into_iter()
        .filter(|(bin, _)| running.contains(package_of(bin)) && !reused.contains(bin.as_str()))
        .collect();

    for (bin, name) in &p.heavy {
        let record = f.tests.get(bin).and_then(|t| t.get(name));
        let at = i.fp.of_binary(bin);
        let why = if i.cache && at.is_some() && record.and_then(|r| r.passed_at.as_ref()) == at {
            Some(SkipWhy::Cached)
        } else if i.mode == Mode::Cheap && record.is_none_or(|r| r.passed) {
            Some(SkipWhy::Deferred)
        } else {
            None
        };
        if let Some(why) = why {
            p.skip.push(Skip {
                binary: bin.clone(),
                name: name.clone(),
                why,
            });
        }
    }
    p
}

/// What a member's fingerprint holds of `m` when `m` is `name` itself (its own
/// inputs) or something its tests are built from (that member's shared inputs).
fn input_of<'a>(fp: &'a Fingerprints, name: &str, m: &str) -> Option<&'a String> {
    if m == name { fp.own.get(m) } else { fp.shared.get(m) }
}

/// Which inputs moved under a member since its suite last passed.
fn moved(name: &str, g: &Green, fp: &Fingerprints, graph: &Graph) -> Why {
    let mut who: Vec<String> = std::iter::once(name.to_string())
        .chain(graph.test_closure(name))
        .filter(|m| input_of(fp, name, m) != g.own.get(m))
        .collect();
    who.sort();
    if who.is_empty() { Why::Workspace } else { Why::Moved(who) }
}

/// The members a finished run leaves green: those it ran whose every case
/// passed, none of whose heavy tests it deferred.
///
/// `complete` says every test the run selected did run: nextest finished with
/// success or with test failures, rather than on a build error, an interrupt
/// or a timeout that stopped the run, and no filter of the caller's narrowed
/// it. An incomplete run leaves nothing green, since a member missing from the
/// report looks exactly like one with nothing to report.
pub fn greens(
    plan: &Plan,
    cases: &[Case],
    complete: bool,
    live: Option<&super::live::Live>,
) -> Vec<String> {
    if !complete {
        return Vec::new();
    }
    // A run that failed somewhere may have stopped there (`--fail-fast`) and
    // exited as one that finished, so what it did not start looks like what it
    // passed. Without a listing to tell, nothing is settled.
    if live.is_none() && cases.iter().any(|c| c.outcome == Outcome::Fail) {
        return Vec::new();
    }
    let coverage = Coverage::new(plan, cases, live);
    let failed: BTreeSet<&str> = cases
        .iter()
        .filter(|c| c.outcome == Outcome::Fail)
        .map(|c| c.package())
        .collect();
    let deferred: BTreeSet<&str> = plan
        .skip
        .iter()
        .filter(|s| s.why == SkipWhy::Deferred)
        .map(|s| package_of(&s.binary))
        .collect();
    // A member with a listed binary that was not run whole has not passed whole.
    let unfinished: BTreeSet<&str> = live
        .into_iter()
        .flatten()
        .map(|(bin, _)| bin.as_str())
        .filter(|bin| coverage.whole(bin) == Some(false))
        .map(package_of)
        .collect();
    plan.run
        .iter()
        .map(|(n, _)| n.as_str())
        .filter(|n| !failed.contains(n) && !deferred.contains(n) && !unfinished.contains(n))
        .map(str::to_string)
        .collect()
}

/// Why a run that was narrowed by the caller and ran no test at all is a failure
/// rather than a success, when the plan left tests out.
///
/// The filter may name only tests the plan left out as cached or deferred, or
/// binaries it left out whole, or the passing tests of a binary it narrowed to
/// its failures; the run then starts nothing and `--no-tests=warn` lets it exit
/// green. Printing green for tests that did not run is the answer this refuses.
pub fn empty_filtered_run(plan: &Plan, cases: &[Case], filtered: bool) -> Option<String> {
    let ran = cases.iter().any(|c| c.outcome != Outcome::Skipped);
    let cached = plan
        .skip
        .iter()
        .filter(|s| s.why == SkipWhy::Cached)
        .count();
    let deferred = plan
        .skip
        .iter()
        .filter(|s| s.why == SkipWhy::Deferred)
        .count();
    let (reused, narrowed) = (plan.reuse.len(), plan.rerun.len());
    if !filtered || ran || cached + deferred + reused + narrowed == 0 {
        return None;
    }
    Some(format!(
        "the filter matched no test that ran, and the plan left tests out: {cached} heavy tests \
         cached, {deferred} deferred by --cheap, {reused} binaries passed at their current \
         inputs, {narrowed} narrowed to their failures; this ran nothing, so it is no pass. Ask \
         again with --full or --no-cache to run what the filter names"
    ))
}

/// The record a green member keeps: its fingerprint, its own inputs and the
/// shared inputs of its closure.
pub fn green_record(name: &str, fp: &Fingerprints, graph: &Graph) -> Green {
    let own: BTreeMap<String, String> = std::iter::once(name.to_string())
        .chain(graph.test_closure(name))
        .filter_map(|m| input_of(fp, name, &m).map(|o| (m.clone(), o.clone())))
        .collect();
    Green {
        full: fp.full.get(name).cloned().unwrap_or_default(),
        own,
    }
}

/// What a finished run settles about each test binary that ran.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BinaryOutcomes {
    /// Binaries that ran and passed, with the fingerprint they passed at.
    pub passed: Vec<(String, String)>,
    /// Binaries in which a test failed, whose record of a pass is no longer true.
    pub failed: Vec<String>,
    /// Of those, the ones that ran whole with nothing deferred: each by the tests
    /// that failed, at the fingerprint it failed at, so the next run at it runs
    /// those alone.
    pub red:    Vec<(String, Red)>,
}

impl BinaryOutcomes {
    /// Folds the run into the record: a binary that failed loses its pass, even
    /// one made at the fingerprint it failed at (a test that depends on
    /// something no fingerprint holds), and one that passed gains it.
    pub fn apply(self, record: &mut Flavour) {
        for bin in &self.failed {
            record.bins.remove(bin);
        }
        // A pass or a failure replaces whatever was said of the binary before.
        for bin in self.passed.iter().map(|(b, _)| b) {
            record.red.remove(bin);
        }
        for bin in &self.failed {
            record.red.remove(bin);
        }
        record.bins.extend(self.passed);
        record.red.extend(self.red);
    }
}

/// The binaries a run leaves passed or failed, from its report.
///
/// A binary passed when it appears in the report, none of its cases failed and
/// the run deferred none of its heavy tests; the heavy tests a cache skipped
/// passed at the same fingerprint, so they stand. `complete` is as for
/// [`greens`]: an incomplete run settles nothing, since a binary missing from
/// its report looks exactly like one that was never started. A binary that
/// failed loses its record even though it is rebuilt on different inputs than
/// the record named, so a stale pass cannot outlive a failure.
///
/// **Whole** is decided against `live`, never against nextest's exit code: a run
/// that stops at its first failure (`--fail-fast`, `--max-fail`) exits as one
/// that finished and leaves the tests it never started out of the report. A
/// binary counts as having run whole only when every test it lists appears in
/// the report, was skipped by the plan as cached (a deferred one is held back by the callers), or was left out by a
/// narrowing to its failures. A failed binary is narrowed to later only when
/// that holds; a passed one is recorded unless it is known not to hold, and where
/// `live` is unknown a pass is judged as it always was.
pub fn binary_outcomes(
    plan: &Plan,
    cases: &[Case],
    fp: &Fingerprints,
    complete: bool,
    live: Option<&super::live::Live>,
) -> BinaryOutcomes {
    let mut out = BinaryOutcomes::default();
    if !complete {
        return out;
    }
    // Without a listing a run that failed may have stopped at the failure, so no
    // binary of it is known to have passed.
    let unknown_after_failure = live.is_none() && cases.iter().any(|c| c.outcome == Outcome::Fail);
    let coverage = Coverage::new(plan, cases, live);
    let whole = |bin: &str| coverage.whole(bin);
    let deferred: BTreeSet<&str> = plan
        .skip
        .iter()
        .filter(|s| s.why == SkipWhy::Deferred)
        .map(|s| s.binary.as_str())
        .collect();
    let mut verdict: BTreeMap<&str, bool> = BTreeMap::new();
    let mut red: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for c in cases {
        let ok = verdict.entry(c.binary.as_str()).or_insert(true);
        *ok &= c.outcome != Outcome::Fail;
        if c.outcome == Outcome::Fail {
            red.entry(c.binary.as_str())
                .or_default()
                .insert(c.name.clone());
        }
    }
    for (bin, ok) in verdict {
        if !ok {
            out.failed.push(bin.to_string());
            // Deferred heavy tests are neither passed nor failed, so a binary
            // holding some is run whole next time rather than narrowed.
            if !deferred.contains(bin)
                && whole(bin) == Some(true)
                && let Some(at) = fp.of_binary(bin)
            {
                let names = red.remove(bin).unwrap_or_default().into_iter().collect();
                let listed = live
                    .and_then(|l| l.get(bin))
                    .map(super::live::digest)
                    .unwrap_or_default();
                out.red.push((bin.to_string(), Red {
                    at: at.clone(),
                    names,
                    listed,
                }));
            }
        } else if !deferred.contains(bin)
            && whole(bin) != Some(false)
            && !unknown_after_failure
            && let Some(at) = fp.of_binary(bin)
        {
            out.passed.push((bin.to_string(), at.clone()));
        }
    }
    out
}

/// What a report covers of each listed test binary.
struct Coverage<'a> {
    reported: BTreeSet<(&'a str, &'a str)>,
    skipped:  BTreeSet<(&'a str, &'a str)>,
    plan:     &'a Plan,
    live:     Option<&'a super::live::Live>,
}

impl<'a> Coverage<'a> {
    fn new(plan: &'a Plan, cases: &'a [Case], live: Option<&'a super::live::Live>) -> Self {
        Coverage {
            reported: cases
                .iter()
                .map(|c| (c.binary.as_str(), c.name.as_str()))
                .collect(),
            skipped: plan
                .skip
                .iter()
                .map(|s| (s.binary.as_str(), s.name.as_str()))
                .collect(),
            plan,
            live,
        }
    }

    /// Whether the run covered every test the binary lists: each is in the report,
    /// was skipped by the plan as cached or deferred (the callers hold deferred back), or was left out by a narrowing
    /// to failures. `None` where the listing does not hold the binary.
    fn whole(&self, bin: &str) -> Option<bool> {
        let tests = self.live?.get(bin)?;
        // A binary the plan left out whole passed at these inputs and is covered.
        if self.plan.reuse.iter().any(|b| b == bin) {
            return Some(true);
        }
        Some(tests.iter().all(|t| {
            self.reported.contains(&(bin, t.as_str()))
                || self.skipped.contains(&(bin, t.as_str()))
                || self
                    .plan
                    .rerun
                    .get(bin)
                    .is_some_and(|names| !names.contains(t))
        }))
    }
}

/// The binaries of the members that ran which hold no test at all, with the
/// fingerprint they stand at. Nothing of theirs appears in a report, so without
/// this they would be started again by every run to find nothing in them.
pub fn idle_binaries(
    plan: &Plan,
    live: &super::live::Live,
    fp: &Fingerprints,
    complete: bool,
) -> Vec<(String, String)> {
    if !complete {
        return Vec::new();
    }
    let running: BTreeSet<&str> = plan.run.iter().map(|(n, _)| n.as_str()).collect();
    live.iter()
        .filter(|(bin, tests)| tests.is_empty() && running.contains(package_of(bin)))
        .filter_map(|(bin, _)| fp.of_binary(bin).map(|at| (bin.clone(), at.clone())))
        .collect()
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;
