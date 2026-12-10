//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The record of one cell, `meta.json`.
//!
//! The file is written from the derived type [`Record`] through `serde_json`, so
//! a nested object and a `null` need no writer of their own. The keys a record
//! has always had keep their order and their values as numbers and strings; the
//! text of a number may differ, `2` and `2.0` reading as one number.

use serde::Serialize;

use crate::env::EnvMeta;
use crate::interval::Analysis;

/// The name the record gives the framework that wrote it.
pub const FRAMEWORK: &str = "mockspace-bench-harness";

/// The keys of a cell's record, in the order they are written.
///
/// `build_profile` is left out where the tool passed none: no claim beats a
/// wrong one.
#[derive(Debug, Serialize)]
pub struct Record<'a> {
    cpu:           &'a str,
    os:            &'a str,
    rustc:         &'a str,
    git_commit:    &'a str,
    timestamp:     u64,
    counter_freq:  u64,
    framework:     &'static str,
    machine_class: &'a str,
    run:           &'a str,
    cpus_online:   u64,
    load_1m:       Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    build_profile: Option<&'a str>,
    /// Each arm's numbers, keyed by the arm's name and then by mode. A record
    /// holds the group whole or leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    analysis:      Option<&'a Analysis>,
}

impl<'a> Record<'a> {
    /// The record of the run `run`, from the environment the cell ended in.
    /// `machine_class` and `run` name the run directory the file sits in, so the
    /// two cannot be told apart from the path and the file.
    #[must_use]
    pub fn of(meta: &'a EnvMeta, run: &'a str, build_profile: Option<&'a str>) -> Self {
        Self {
            cpu: &meta.cpu,
            os: &meta.os,
            rustc: &meta.rustc,
            git_commit: &meta.git_commit,
            timestamp: meta.timestamp,
            counter_freq: meta.counter_freq,
            framework: FRAMEWORK,
            machine_class: &meta.machine_class,
            run,
            cpus_online: meta.cpus_online,
            load_1m: meta.load_1m,
            build_profile,
            analysis: None,
        }
    }

    /// The record with each arm's numbers in it, as the group `analysis`.
    #[must_use]
    pub fn with_analysis(mut self, analysis: Option<&'a Analysis>) -> Self {
        self.analysis = analysis;
        self
    }

    /// The record as the text `meta.json` holds.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a record of strings and numbers always serialises")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> EnvMeta {
        EnvMeta {
            cpu:           "Some CPU \"quoted\" \\ model".into(),
            os:            "Linux 6.1".into(),
            rustc:         "rustc 1.90.0".into(),
            git_commit:    "abc1234-dirty".into(),
            timestamp:     1_765_000_000,
            counter_freq:  24_000_000,
            machine_class: "linux-x86_64-c4-container-intel".into(),
            cpus_online:   4,
            load_1m:       Some(0.52),
        }
    }

    /// Where each key sits in the text, in the order the file has written them.
    fn key_order(json: &str, keys: &[&str]) -> Vec<usize> {
        keys.iter()
            .map(|k| {
                json.find(&format!("\"{k}\":"))
                    .unwrap_or_else(|| panic!("`{k}` is missing: {json}"))
            })
            .collect()
    }

    const KEYS: [&str; 12] = [
        "cpu",
        "os",
        "rustc",
        "git_commit",
        "timestamp",
        "counter_freq",
        "framework",
        "machine_class",
        "run",
        "cpus_online",
        "load_1m",
        "build_profile",
    ];

    /// Mutation that fails it: a key dropped or renamed in `Record`, a `timestamp`
    /// or a count written as a string, `build_profile` written as `null` where
    /// none is known, or the keys written in another order.
    #[test]
    fn the_record_keeps_every_key_and_value_it_wrote_before() {
        let meta = full();
        let json = Record::of(
            &meta,
            "20261115T093000Z-abc",
            Some("opt-level=0,lto=\"off\""),
        )
        .to_json();
        let v: serde_json::Value = serde_json::from_str(&json).expect(&json);
        let obj = v.as_object().expect("the record is an object");
        assert_eq!(obj.len(), 12, "twelve keys, no more: {json}");
        assert_eq!(v["cpu"], "Some CPU \"quoted\" \\ model");
        assert_eq!(v["os"], "Linux 6.1");
        assert_eq!(v["rustc"], "rustc 1.90.0");
        assert_eq!(v["git_commit"], "abc1234-dirty");
        assert!(
            v["timestamp"].is_u64(),
            "an integer, not a string or a float: {json}"
        );
        assert_eq!(v["timestamp"], 1_765_000_000_u64);
        assert!(v["counter_freq"].is_u64(), "{json}");
        assert_eq!(v["counter_freq"], 24_000_000_u64);
        assert_eq!(v["framework"], "mockspace-bench-harness");
        assert_eq!(v["machine_class"], "linux-x86_64-c4-container-intel");
        assert_eq!(v["run"], "20261115T093000Z-abc");
        assert!(v["cpus_online"].is_u64(), "{json}");
        assert_eq!(v["cpus_online"], 4);
        assert_eq!(v["load_1m"], 0.52);
        assert_eq!(v["build_profile"], "opt-level=0,lto=\"off\"");
        let at = key_order(&json, &KEYS);
        assert!(
            at.windows(2).all(|w| w[0] < w[1]),
            "today's order is kept: {json}"
        );

        // Nothing set, nothing known: every value is an empty string or a zero, the
        // load is `null`, and `build_profile` is not there at all.
        let empty = EnvMeta::default();
        let json = Record::of(&empty, "r", None).to_json();
        let v: serde_json::Value = serde_json::from_str(&json).expect(&json);
        assert_eq!(v.as_object().expect("an object").len(), 11, "{json}");
        assert!(
            v.get("build_profile").is_none(),
            "no claim beats a wrong one: {json}"
        );
        assert!(v["load_1m"].is_null(), "{json}");
        assert_eq!(v["timestamp"], 0);
        assert_eq!(v["cpu"], "");
        assert_eq!(v["run"], "r");
        assert!(
            !json.contains("opt-level=3"),
            "the old hardcoded literal must be gone: {json}"
        );
    }

    /// The group `analysis` is each arm's entry at `analysis.<arm>.warm` with its
    /// six keys, `coverage` `null` at one worker process, and the group is not
    /// there at all where none was given, so a record is the one kind or the
    /// other.
    ///
    /// Mutation that fails it: a key of the entry dropped or renamed, the group
    /// written empty where none is given, or the arm's mode left out of the key.
    #[test]
    fn the_analysis_group_holds_each_arm_s_warm_entry_with_its_six_keys() {
        use crate::sample::Sample;
        let s = |pass: usize, arm: &str, ns: f64| {
            Sample {
                run: 1,
                pass,
                mode: "warm".into(),
                variant: arm.into(),
                algo_ns: ns,
                ..Sample::default()
            }
        };
        let samples =
            [s(1, "fast", 10.0), s(2, "fast", 14.0), s(1, "solo", 20.0), s(1, "solo", 24.0)];
        let analysis = Analysis::of(&samples, "warm", 1, 5);
        let meta = EnvMeta::default();
        let json = Record::of(&meta, "r", None)
            .with_analysis(Some(&analysis))
            .to_json();
        let v: serde_json::Value = serde_json::from_str(&json).expect(&json);
        let fast = v["analysis"]["fast"]["warm"]
            .as_object()
            .expect("analysis.fast.warm");
        let keys: Vec<&str> = fast.keys().map(String::as_str).collect();
        let mut want =
            ["ci_hi_ns", "ci_lo_ns", "coverage", "median_ns", "workers", "workers_short"];
        want.sort_unstable();
        let mut got = keys.clone();
        got.sort_unstable();
        assert_eq!(got, want, "six keys: {json}");
        assert_eq!(v["analysis"]["fast"]["warm"]["workers"], 2);
        assert_eq!(v["analysis"]["fast"]["warm"]["coverage"], 0.5);
        assert_eq!(v["analysis"]["fast"]["warm"]["ci_lo_ns"], 10.0);
        assert_eq!(v["analysis"]["fast"]["warm"]["ci_hi_ns"], 14.0);
        let solo = &v["analysis"]["solo"]["warm"];
        assert_eq!(solo["workers"], 1);
        assert!(
            solo["coverage"].is_null(),
            "no interval at one worker process: {json}"
        );
        assert!(
            solo.get("coverage").is_some(),
            "the key is there and null: {json}"
        );
        // The keys of today are all still there beside it.
        assert_eq!(v.as_object().expect("an object").len(), 11 + 1, "{json}");

        let none = Record::of(&meta, "r", None).with_analysis(None).to_json();
        assert!(
            !none.contains("analysis"),
            "a record without the group has none of it: {none}"
        );
    }
}
