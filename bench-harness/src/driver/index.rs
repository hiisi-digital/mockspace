//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Summary rows, human units, and the index over every run.

use std::collections::BTreeMap;
use std::path::Path;

use mockspace_bench_layout as layout;

use crate::error::BenchError;

/// One row of the end-of-run summary.
pub(super) struct SummaryRow {
    pub(super) bench:         String,
    pub(super) n:             usize,
    pub(super) variant:       String,
    pub(super) median_ns:     f64,
    pub(super) ratio_vs_best: f64,
    pub(super) regression:    bool,
}

pub(super) fn fmt_ns(ns: f64) -> String {
    if ns >= 1_000_000.0 {
        format!("{:.2} ms", ns / 1_000_000.0)
    } else if ns >= 1_000.0 {
        format!("{:.2} us", ns / 1_000.0)
    } else {
        format!("{ns:.0} ns")
    }
}

/// What a write of the index did: where it is, whether the results
/// directory's ignore file names it, and whether the repository still tracks
/// it, which no ignore file undoes.
#[derive(Debug)]
pub struct IndexWritten {
    /// `results/INDEX.md`.
    pub path:    std::path::PathBuf,
    /// An ignore file names the index: the results directory's by its line, or
    /// any other of the clone's, as git reads them.
    pub ignored: bool,
    /// git tracks the index in the clone `results/` sits in.
    pub tracked: bool,
    /// git answers for a clone `results/` sits in. Where it does not, no
    /// commit can take the index in.
    pub cloned:  bool,
}

impl IndexWritten {
    /// One line for the person running the write, where the index is not kept
    /// out of git, naming what keeps it out; `None` where it is, or where there
    /// is no clone to commit it to.
    #[must_use]
    pub fn warning(&self) -> Option<String> {
        if self.tracked {
            return Some(format!(
                "the bench results index {} is tracked by git, so every branch that adds a run \
                 changes it and two such branches conflict in it. It is generated where it is \
                 read: take it out with `git rm --cached {}` and commit that.",
                self.path.display(),
                self.path.display()
            ));
        }
        if self.cloned && !self.ignored {
            return Some(format!(
                "the bench results index {} is not ignored: the `{}` beside it has no `/{}` line \
                 and no other ignore file names it. Add the line, so no commit takes the index in.",
                self.path.display(),
                layout::GITIGNORE_FILE,
                layout::INDEX_FILE
            ));
        }
        None
    }
}

/// Write `results/INDEX.md` from the runs under `root`.
///
/// The index is generated on the machine that reads it and is in no commit:
/// every run writes it again at its end and `mock bench index` writes it on
/// demand. Git ignores it through the results directory's own ignore file,
/// which the write adds with [`layout::RESULTS_GITIGNORE`] where the directory
/// has none and never rewrites: the same bytes on every branch, tracked, so
/// two branches that each add it merge with no conflict and nothing in the
/// clone's git directory is written. Nothing reads the index back. Every write
/// renders it whole from the run directories, so a copy left from before is
/// replaced, never trusted, and two branches that each add runs share no file
/// to meet in.
///
/// Derived from the run directories alone, so two machines that each ran a
/// bench produce the same index once both runs are in the tree, and a
/// report-only pass or a run that measured nothing leaves every earlier row
/// standing because the rows are read back from the runs that hold them. Per
/// cell and machine class: the latest run with a summary, its rows, how many
/// runs there are, and a link to every run's report.
///
/// A run with no summary is counted and linked all the same: one whose
/// `after_cell` hook failed, and one whose machine was not quiet enough
/// (`unmet` in its record), which keeps its readings, its verdict and each
/// arm's numbers and writes no row. The table is the newest run's that has one.
///
/// # Errors
///
/// The write of the index or of a missing ignore file failing. A `root` that
/// does not exist writes nothing and returns `None`.
pub fn write_index(root: &Path) -> Result<Option<IndexWritten>, BenchError> {
    if !root.exists() {
        return Ok(None);
    }
    let path = root.join(layout::INDEX_FILE);
    std::fs::write(&path, render_index(root))
        .map_err(|e| BenchError::io("writing results/INDEX.md", e))?;
    let ignore = root.join(layout::GITIGNORE_FILE);
    let ignored = match std::fs::read_to_string(&ignore) {
        Ok(text) => {
            text.lines()
                .any(|l| l.trim() == format!("/{}", layout::INDEX_FILE))
                || ignored_by_git(root)
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            std::fs::write(&ignore, layout::RESULTS_GITIGNORE)
                .map_err(|e| BenchError::io("writing results/.gitignore", e))?;
            true
        },
        Err(e) => return Err(BenchError::io("reading results/.gitignore", e)),
    };
    Ok(Some(IndexWritten {
        tracked: tracked(root),
        cloned: git_says(root, &["rev-parse", "--git-dir"]),
        path,
        ignored,
    }))
}

/// Whether git tracks `results/INDEX.md` in the clone `root` sits in. Outside
/// a clone, or with no git to ask, it is not.
fn tracked(root: &Path) -> bool {
    git_says(root, &[
        "ls-files",
        "--error-unmatch",
        "--",
        layout::INDEX_FILE,
    ])
}

/// Whether an ignore pattern of the clone `root` sits in, any of its ignore
/// files or its exclude file, names `results/INDEX.md`, tracked or not.
/// Outside a clone, or with no git to ask, none does.
fn ignored_by_git(root: &Path) -> bool {
    git_says(root, &[
        "check-ignore",
        "-q",
        "--no-index",
        "--",
        layout::INDEX_FILE,
    ])
}

/// Whether `git -C root <args>` succeeds, its output dropped. The variables a
/// git hook sets are cleared so the question is asked of the clone `root` is in.
fn git_says(root: &Path, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(root).args(args);
    for k in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_COMMON_DIR"] {
        cmd.env_remove(k);
    }
    cmd.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn render_index(root: &Path) -> String {
    let mut md = String::from(
        "# Bench Results Index\n\nGenerated on this machine from the runs under `results/`, one \
         directory per run at `<bench>/<cell>/<machine class>/<run>/`, by every run and by \
         `mock bench index`. Ignored by git and in no commit: the runs are the record. Each run \
         holds its samples, meta, report and summary.\n",
    );
    let runs = layout::runs(root);
    let mut groups: BTreeMap<(String, String, String), Vec<&layout::RunDir>> = BTreeMap::new();
    for r in &runs {
        groups
            .entry((r.bench.clone(), r.cell.name(), r.machine.clone()))
            .or_default()
            .push(r);
    }
    let mut last_cell = (String::new(), String::new());
    for ((bench, cell, machine), group) in &groups {
        if (bench, cell) != (&last_cell.0, &last_cell.1) {
            md.push_str(&format!("\n## {bench}/{cell}\n"));
            last_cell = (bench.clone(), cell.clone());
            let machines: Vec<&str> = groups
                .keys()
                .filter(|(b, c, _)| b == bench && c == cell)
                .map(|(_, _, m)| m.as_str())
                .collect();
            md.push_str(&measures_section(root, bench, cell, &machines));
        }
        md.push_str(&format!("\n### {machine}, {} run(s)\n\n", group.len()));
        let latest = group.iter().rev().find_map(|r| {
            let text = std::fs::read_to_string(r.dir.join(layout::SUMMARY_FILE)).ok()?;
            Some((r, crate::history::parse_summary(&text)))
        });
        if let Some((r, rows)) = latest {
            let best = rows
                .iter()
                .map(|e| e.median_ns)
                .fold(f64::INFINITY, f64::min);
            md.push_str(&format!(
                "Latest: `{}`\n\n| variant | median | vs best |\n|---|---|---|\n",
                r.run
            ));
            for e in &rows {
                let ratio = if best > 0.0 { e.median_ns / best } else { 1.0 };
                md.push_str(&format!(
                    "| {} | {} | {ratio:.2}x |\n",
                    e.variant,
                    fmt_ns(e.median_ns)
                ));
            }
            md.push('\n');
        }
        for r in group {
            if r.dir.join(layout::REPORT_FILE).is_file() {
                let rel = r
                    .dir
                    .join(layout::REPORT_FILE)
                    .strip_prefix(root)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                md.push_str(&format!("- [{}]({rel})\n", r.run));
            }
        }
    }
    md
}

/// The pooled measures of one cell at the commit of its newest run that
/// recorded any: a measure of the seed alone pooled over every machine class,
/// once, and a measure of the machine per class. Empty where no run of the cell
/// recorded a measure; a line naming the fault where the runs do not read.
fn measures_section(root: &Path, bench: &str, cell: &str, machines: &[&str]) -> String {
    let Some(cell_v) = layout::Cell::parse(cell) else {
        return String::new();
    };
    let mut pools = Vec::new();
    for (i, machine) in machines.iter().enumerate() {
        match crate::measure::pool(root, bench, &cell_v, machine) {
            Ok(ps) => {
                pools.extend(
                    ps.into_iter()
                        .filter(|p| p.decl.depends == crate::measure::Depends::Machine || i == 0)
                        .map(|p| (*machine, p)),
                )
            },
            Err(e) => return format!("\nMeasures: not pooled, a run does not read: {e}\n"),
        }
    }
    let Some(commit) = pools
        .iter()
        .max_by(|a, b| a.1.newest.cmp(&b.1.newest))
        .map(|(_, p)| p.commit.clone())
    else {
        return String::new();
    };
    let mut md = format!(
        "\nMeasures at `{commit}`, pooled over its runs: a measure of the seed over every machine \
         class, one of the machine within its class.\n\n\
         | arm | measure | unit | depends | class | seeds | runs | median | 95% interval | conflicts |\n\
         |---|---|---|---|---|---|---|---|---|---|\n"
    );
    let fmt = crate::measure::report::fmt_value;
    for (machine, p) in pools.iter().filter(|(_, p)| p.commit == commit) {
        let Some(e) = p.entry(0) else { continue };
        let class = if p.decl.depends == crate::measure::Depends::Seed {
            format!("{} class(es)", p.machines.len())
        } else {
            (*machine).to_string()
        };
        md.push_str(&format!(
            "| {} | {} | {} | {} | {class} | {} | {} | {} | [{}, {}] | {} |\n",
            p.variant,
            p.decl.name,
            p.decl.unit,
            p.decl.depends.word(),
            e.seeds,
            p.runs,
            fmt(e.median),
            fmt(e.lo),
            fmt(e.hi),
            p.conflicts
        ));
    }
    md
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod record_tests;

#[cfg(test)]
mod tests {
    use super::*;

    const M: &str = "linux-x86_64-c4-bare-amd";

    fn temp_root(_tag: &str) -> std::path::PathBuf {
        let root = mockspace_manifest::scratch::held();
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn run(root: &Path, machine: &str, run: &str, median: f64, summary: bool) {
        let cell = layout::Cell {
            sweep: "hash".into(),
            n:     64,
        };
        let dir = root.join(layout::run_rel("hash", &cell, machine, run));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(layout::REPORT_FILE), "# f\n").unwrap();
        if summary {
            let e = crate::history::HistoryEntry {
                timestamp:  1,
                git_commit: "a".into(),
                benchmark:  "hash_n64".into(),
                variant:    "fnv1a".into(),
                n:          64,
                mode:       "warm".into(),
                median_ns:  median,
                ci_lo_ns:   median,
                ci_hi_ns:   median,
            };
            std::fs::write(
                dir.join(layout::SUMMARY_FILE),
                crate::history::render_summary(&[e]),
            )
            .unwrap();
        }
    }

    #[test]
    fn the_index_shows_each_machine_s_latest_run_and_links_every_report() {
        let root = temp_root("write");
        run(&root, M, "20261114T000000Z-a", 10.0, true);
        run(&root, M, "20261115T000000Z-b", 12.0, true);
        run(
            &root,
            "macos-aarch64-c8-bare-apple",
            "20261115T000000Z-b",
            7.0,
            true,
        );
        write_index(&root).unwrap();
        let md = std::fs::read_to_string(root.join("INDEX.md")).unwrap();
        assert!(md.contains("## hash/hash_n64"), "{md}");
        assert!(md.contains(&format!("### {M}, 2 run(s)")), "{md}");
        assert!(md.contains("Latest: `20261115T000000Z-b`"), "{md}");
        assert!(
            md.contains("| fnv1a | 12 ns |"),
            "the latest run's row, not the older one:\n{md}"
        );
        assert!(
            md.contains("| fnv1a | 7 ns |"),
            "the other machine's run:\n{md}"
        );
        assert!(
            md.contains(&format!("hash/hash_n64/{M}/20261114T000000Z-a/report.md")),
            "{md}"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    /// `--report-only` measures nothing and a run whose cells all failed leaves
    /// no summary, and the index rebuilt after either still carries the last
    /// measured run's rows, read back from that run's own summary.
    #[test]
    fn a_run_with_no_summary_leaves_the_last_measured_rows_standing() {
        let root = temp_root("preserve");
        run(&root, M, "20261114T000000Z-a", 10.0, true);
        run(&root, M, "20261115T000000Z-b", 99.0, false);
        write_index(&root).unwrap();
        let md = std::fs::read_to_string(root.join("INDEX.md")).unwrap();
        assert!(md.contains("Latest: `20261114T000000Z-a`"), "{md}");
        assert!(md.contains("| fnv1a | 10 ns |"), "{md}");
        assert!(!md.contains("99 ns"), "{md}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// A run whose machine was not quiet enough writes its record and its report
    /// and no row, as a cell whose hook failed does. The index counts it among the
    /// cell's runs and links its report, and takes its table of the latest run
    /// from the newest run that has a row.
    ///
    /// Mutation that fails it: an unmet run left out of the count or its links, or
    /// its (absent) rows making the table empty.
    #[test]
    fn the_index_counts_and_links_an_unmet_run_and_takes_its_table_from_the_newest_row() {
        let root = temp_root("unmet");
        run(&root, M, "20261114T000000Z-a", 10.0, true);
        run(&root, M, "20261115T000000Z-b", 12.0, true);
        // The newest run: a record and a report, no summary.
        run(&root, M, "20261116T000000Z-c", 99.0, false);
        let cell = layout::Cell {
            sweep: "hash".into(),
            n:     64,
        };
        let dir = root.join(layout::run_rel("hash", &cell, M, "20261116T000000Z-c"));
        std::fs::write(
            dir.join(layout::META_FILE),
            "{\"execution\":{\"quiet\":{\"verdict\":\"unmet\"}}}",
        )
        .unwrap();
        write_index(&root).unwrap();
        let md = std::fs::read_to_string(root.join("INDEX.md")).unwrap();
        assert!(
            md.contains(&format!("### {M}, 3 run(s)")),
            "the unmet run is counted: {md}"
        );
        assert!(
            md.contains("Latest: `20261115T000000Z-b`"),
            "the newest run with a row: {md}"
        );
        assert!(md.contains("| fnv1a | 12 ns |"), "{md}");
        assert!(!md.contains("99 ns"), "{md}");
        for r in ["20261114T000000Z-a", "20261115T000000Z-b", "20261116T000000Z-c"] {
            assert!(
                md.contains(&format!("hash/hash_n64/{M}/{r}/report.md")),
                "{r} is linked: {md}"
            );
        }
        std::fs::remove_dir_all(&root).ok();
    }

    /// A fresh tree with nothing measured yet has no rows to show and must not
    /// invent one.
    #[test]
    fn a_tree_with_no_runs_writes_no_table() {
        let root = temp_root("fresh");
        write_index(&root).unwrap();
        let md = std::fs::read_to_string(root.join("INDEX.md")).unwrap();
        assert!(!md.contains("Latest:"), "{md}");
        assert!(!md.contains("## "), "{md}");
        std::fs::remove_dir_all(&root).ok();
    }
}
