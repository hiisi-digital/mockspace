//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The values of every run of a cell at one commit, taken together.
//!
//! A run directory is written once, so pooling is a reading across runs and
//! never a file of its own. Only accepted values pool: those of an arm and
//! measure the run's measure summary holds a row of, which is what its history
//! took in. A run whose `after_cell` hook failed it wrote no summary, and one
//! whose machine was not quiet enough wrote no row of a measure of the machine,
//! so neither adds those values here, nor counts their seeds as measured.
//!
//! A measure that depends only on the seed has one value per seed whichever
//! machine measured it: its pool is every run at the commit on every machine
//! class, one value per seed, and a seed two runs measured differently is
//! counted as a conflict, the earlier run's value standing in the pool, since a
//! value that depends on the machine was declared as one that does not. A
//! measure that depends on the machine pools only the runs of one machine
//! class, every value kept.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use mockspace_bench_layout::{
    self as layout,
    Cell,
    MEASURE_SUMMARY_FILE,
    MEASURES_FILE,
    META_FILE,
};

use super::{Catalogue, Decl, Depends, Entry, Row, Seeds, parse_csv, parse_summary};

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

/// What one run's history took in of its measures.
struct Accepted {
    commit:    String,
    catalogue: Catalogue,
    seeds:     Seeds,
    rows:      Vec<Row>,
}

/// The accepted values of the run in `dir`: `None` where it has no measure
/// summary, so its history took in none. Where it has one, its record and its
/// values file are read too, and a file that is missing or does not read is the
/// error, naming it, since leaving the run out would move every number pooled
/// with it.
fn accepted(dir: &Path) -> Result<Option<Accepted>, String> {
    let summary_path = dir.join(MEASURE_SUMMARY_FILE);
    let summary = match std::fs::read_to_string(&summary_path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", summary_path.display())),
    };
    let named = |path: &Path, e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let taken: BTreeSet<(String, String)> = parse_summary(&summary)
        .map_err(|e| named(&summary_path, &e))?
        .into_iter()
        .map(|r| (r.variant, r.measure))
        .collect();

    let meta_path = dir.join(META_FILE);
    let meta = std::fs::read_to_string(&meta_path).map_err(|e| named(&meta_path, &e))?;
    let v: serde_json::Value = serde_json::from_str(&meta).map_err(|e| named(&meta_path, &e))?;
    let field = |key: &str| named(&meta_path, &format!("no `{key}`"));
    let m = v.get("measures").ok_or_else(|| field("measures"))?;
    let commit = v
        .get("git_commit")
        .and_then(|c| c.as_str())
        .ok_or_else(|| field("git_commit"))?
        .to_string();
    let catalogue: Catalogue = serde_json::from_value(
        m.get("catalogue")
            .ok_or_else(|| field("measures.catalogue"))?
            .clone(),
    )
    .map_err(|e| named(&meta_path, &e))?;
    let seeds: Seeds = serde_json::from_value(
        m.get("seeds")
            .ok_or_else(|| field("measures.seeds"))?
            .clone(),
    )
    .map_err(|e| named(&meta_path, &e))?;

    let values_path = dir.join(MEASURES_FILE);
    let values = std::fs::read_to_string(&values_path).map_err(|e| named(&values_path, &e))?;
    let rows = parse_csv(&values)
        .map_err(|e| named(&values_path, &e))?
        .into_iter()
        .filter(|r| taken.contains(&(r.arm.clone(), r.measure.clone())))
        .collect();
    Ok(Some(Accepted {
        commit,
        catalogue,
        seeds,
        rows,
    }))
}

/// The seed indices accepted runs of the cell at `commit` from `master`
/// already measured, on any machine class: what a run given no block steps
/// past. A run whose history took in nothing measured nothing here.
pub fn measured_indices(
    results_root: &Path,
    bench: &str,
    cell: &Cell,
    commit: &str,
    master: u64,
) -> Result<BTreeSet<u64>, String> {
    let mut out = BTreeSet::new();
    for r in layout::runs(results_root) {
        if r.bench != bench || &r.cell != cell {
            continue;
        }
        let Some(a) = accepted(&r.dir)? else { continue };
        if a.commit == commit && a.seeds.master() == master && !a.rows.is_empty() {
            out.extend(a.seeds.indices());
        }
    }
    Ok(out)
}

/// Every arm's every accepted measure of one cell, pooled per commit: a
/// measure that depends only on the seed over every machine class, one that
/// depends on the machine over the runs on `machine`. Ordered by the newest run
/// of each pool, oldest first, then arm and measure. A run with a measure
/// summary whose record, summary or values do not read is the error, naming
/// the file.
pub fn pool(
    results_root: &Path,
    bench: &str,
    cell: &Cell,
    machine: &str,
) -> Result<Vec<Pooled>, String> {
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
        let Some(a) = accepted(&r.dir)? else { continue };
        let mut touched: BTreeSet<(String, String, String)> = BTreeSet::new();
        for row in a.rows {
            let Some(decl) = a.catalogue.get(&row.measure) else { continue };
            if decl.depends == Depends::Machine && r.machine != machine {
                continue;
            }
            let key = (a.commit.clone(), row.arm.clone(), row.measure.clone());
            let p = groups.entry(key.clone()).or_insert_with(|| {
                Pooled {
                    commit:    a.commit.clone(),
                    variant:   row.arm.clone(),
                    decl:      decl.clone(),
                    values:    Vec::new(),
                    runs:      0,
                    machines:  BTreeSet::new(),
                    conflicts: 0,
                    newest:    String::new(),
                }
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
        (&a.newest, &a.variant, &a.decl.name).cmp(&(&b.newest, &b.variant, &b.decl.name))
    });
    Ok(out)
}
