//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The values of every run of a cell at one commit, taken together.
//!
//! A run directory is written once, so pooling is a reading across runs and
//! never a file of its own. A measure that depends only on the seed has one
//! value per seed whichever machine measured it: its pool is every run at the
//! commit on every machine class, one value per seed, and a seed two runs
//! measured differently is counted as a conflict, the earlier run's value
//! standing in the pool, since a value that depends
//! on the machine was declared as one that does not. A measure that depends on
//! the machine pools only the runs of one machine class, every value kept.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use mockspace_bench_layout::{self as layout, Cell, MEASURES_FILE, META_FILE};

use super::{Catalogue, Decl, Depends, Entry, Seeds, parse_csv};

/// One arm's measure, pooled over the runs of one commit.
#[derive(Clone, Debug, PartialEq)]
pub struct Pooled {
    /// The commit the runs measured.
    pub commit:    String,
    /// The arm.
    pub variant:   String,
    /// The measure as declared.
    pub decl:      Decl,
    /// The pooled values, with the seed each was measured at.
    pub values:    Vec<(u64, f64)>,
    /// The runs that added to it.
    pub runs:      usize,
    /// The machine classes those runs were taken on.
    pub machines:  BTreeSet<String>,
    /// Seeds two runs measured with different values, for a measure declared
    /// to depend only on the seed.
    pub conflicts: usize,
    /// The newest run that added to it.
    pub newest:    String,
}

impl Pooled {
    /// The summary of the pooled values, its interval drawn with `seed`.
    #[must_use]
    pub fn entry(&self, seed: u64) -> Option<Entry> {
        let v: Vec<f64> = self.values.iter().map(|(_, v)| *v).collect();
        Entry::of(&v, seed)
    }
}

/// What a run's record says of its measures.
pub(crate) struct RunMeasures {
    pub(crate) commit:    String,
    pub(crate) catalogue: Catalogue,
    pub(crate) seeds:     Option<Seeds>,
}

/// The commit, the catalogue and the seed range a run's record holds, or `None`
/// for a run that recorded no measures.
pub(crate) fn run_measures(dir: &Path) -> Option<RunMeasures> {
    let text = std::fs::read_to_string(dir.join(META_FILE)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let m = v.get("measures")?;
    Some(RunMeasures {
        commit:    v.get("git_commit")?.as_str()?.to_string(),
        catalogue: serde_json::from_value(m.get("catalogue")?.clone()).ok()?,
        seeds:     m.get("seeds").and_then(|s| serde_json::from_value(s.clone()).ok()),
    })
}

/// The seed indices runs of the cell at `commit` from `master` already measured,
/// on any machine class: what a run given no block steps past.
#[must_use]
pub fn measured_indices(results_root: &Path, bench: &str, cell: &Cell, commit: &str, master: u64) -> BTreeSet<u64> {
    let mut out = BTreeSet::new();
    for r in layout::runs(results_root) {
        if r.bench != bench || &r.cell != cell {
            continue;
        }
        let Some(m) = run_measures(&r.dir) else { continue };
        if m.commit != commit {
            continue;
        }
        if let Some(s) = m.seeds.filter(|s| s.master == master) {
            out.extend(s.start .. s.start + s.count);
        }
    }
    out
}

/// Every arm's every measure of one cell, pooled per commit: a measure that
/// depends only on the seed over every machine class, one that depends on the
/// machine over the runs on `machine`. Ordered by commit of the newest run,
/// oldest first, then arm and measure. A run whose measures file does not read
/// is named in the error rather than left out, since leaving it out would move
/// every number pooled with it.
pub fn pool(results_root: &Path, bench: &str, cell: &Cell, machine: &str) -> Result<Vec<Pooled>, String> {
    let mut groups: BTreeMap<(String, String, String), Pooled> = BTreeMap::new();
    let mut seen: BTreeMap<(String, String, String), BTreeMap<u64, f64>> = BTreeMap::new();
    // Oldest run first across every machine class, a run id opening with its
    // UTC start: where two runs measured a seed differently, the value the
    // earlier one measured stands in the pool and the later one is the conflict.
    let mut runs = layout::runs(results_root);
    runs.sort_by(|a, b| (&a.run, &a.machine).cmp(&(&b.run, &b.machine)));
    for r in runs {
        if r.bench != bench || &r.cell != cell {
            continue;
        }
        let Some(m) = run_measures(&r.dir) else { continue };
        let Ok(text) = std::fs::read_to_string(r.dir.join(MEASURES_FILE)) else { continue };
        let rows = parse_csv(&text).map_err(|e| format!("{}: {e}", r.dir.join(MEASURES_FILE).display()))?;
        let mut touched: BTreeSet<(String, String, String)> = BTreeSet::new();
        for row in rows {
            let Some(decl) = m.catalogue.get(&row.measure) else { continue };
            if decl.depends == Depends::Machine && r.machine != machine {
                continue;
            }
            let key = (m.commit.clone(), row.arm.clone(), row.measure.clone());
            let p = groups.entry(key.clone()).or_insert_with(|| Pooled {
                commit:    m.commit.clone(),
                variant:   row.arm.clone(),
                decl:      decl.clone(),
                values:    Vec::new(),
                runs:      0,
                machines:  BTreeSet::new(),
                conflicts: 0,
                newest:    String::new(),
            });
            match decl.depends {
                Depends::Seed => {
                    let by_seed = seen.entry(key.clone()).or_default();
                    match by_seed.get(&row.seed) {
                        Some(v) if v.to_bits() == row.value.to_bits() => {},
                        Some(_) => p.conflicts += 1,
                        None => {
                            by_seed.insert(row.seed, row.value);
                            p.values.push((row.seed, row.value));
                        },
                    }
                },
                Depends::Machine => p.values.push((row.seed, row.value)),
            }
            if touched.insert(key) {
                p.runs += 1;
                p.machines.insert(r.machine.clone());
                if r.run > p.newest {
                    p.newest = r.run.clone();
                }
            }
        }
    }
    let mut out: Vec<Pooled> = groups.into_values().collect();
    out.sort_by(|a, b| {
        let newest_of = |p: &Pooled| p.newest.clone();
        (newest_of(a), &a.variant, &a.decl.name).cmp(&(newest_of(b), &b.variant, &b.decl.name))
    });
    Ok(out)
}
