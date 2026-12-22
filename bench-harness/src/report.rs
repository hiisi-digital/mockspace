//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Markdown report generation from analysis results.
//!
//! Builds a run's `report.md` from a [`crate::analysis::DataSet`]:
//! header + key findings, methodology, end-to-end + algo-only +
//! per-cooldown tables, optional throughput / performance-model
//! tables when `ops_per_call > 0`, statistical comparison with
//! Benjamini-Hochberg FDR-adjusted p-values, per-pass consistency,
//! per-cooldown coefficient of variation, ASCII histogram of the
//! algo distribution per variant, and an automated diagnostic
//! section.

use crate::analysis::{DataSet, bh_fdr_adjust, compare, pct_delta};

/// Generate a complete markdown report from a [`DataSet`].
pub fn generate(ds: &DataSet, title: &str) -> String {
    let mut md = String::new();
    let base = ds.baseline();

    // ── Header ──
    md.push_str(&format!("# {}\n\n", title));
    md.push_str(&format!(
        "{} variants, {} samples per variant.\n",
        ds.variants.len(),
        base.e2e_all.count
    ));
    md.push_str(&format!("Baseline: **{}**\n\n", base.name));

    if !ds.drift_note.is_empty() {
        md.push_str(&format!("> **WARNING:** {}\n\n", ds.drift_note));
    }

    // ── Procedural highlights (shared with the stdout summary) ──
    // The same detector engine that produces the terminal one-liners renders
    // here in full: each fired highlight expanded with how it composed and why
    // it matters, so the findings analyse the data rather than only tabulate it.
    if ds.variants.len() > 1 {
        let rs = crate::summary::summarise(ds, title, ds.meta.master_seed);
        md.push_str(&rs.render_markdown());
    }

    // ── Executive summary ──
    if ds.variants.len() > 1 {
        md.push_str("## Key findings\n\n");

        let mut by_median: Vec<(usize, f64)> = ds
            .variants
            .iter()
            .enumerate()
            .map(|(i, v)| (i, v.algo_all.median))
            .collect();
        by_median.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (fastest_idx, fastest_med) = by_median[0];
        let fastest = &ds.variants[fastest_idx];
        let base_med = base.algo_all.median;
        let fastest_pct =
            if base_med > 0.0 { (fastest_med - base_med) / base_med * 100.0 } else { 0.0 };

        if fastest_idx == ds.baseline_idx {
            md.push_str(&format!(
                "- **Baseline ({}) is the fastest** at {:.1} ns median\n",
                fastest.name, fastest_med
            ));
        } else {
            md.push_str(&format!(
                "- **Fastest: {}** at {:.1} ns median ({:+.1}% vs baseline)\n",
                fastest.name, fastest_med, fastest_pct
            ));
        }

        let base_vals: Vec<f64> = base.keyed_algo.iter().map(|t| t.3).collect();
        let mut improvements = 0usize;
        let mut regressions = 0usize;
        for (i, v) in ds.variants.iter().enumerate() {
            if i == ds.baseline_idx {
                continue;
            }
            let v_vals: Vec<f64> = v.keyed_algo.iter().map(|t| t.3).collect();
            let cmp = compare(&v_vals, &base_vals, 0xCAFE);
            if cmp.significant {
                if cmp.median_diff_ns < 0.0 {
                    improvements += 1;
                } else {
                    regressions += 1;
                }
            }
        }
        if improvements > 0 {
            md.push_str(&format!(
                "- {} variant{} significantly faster than baseline\n",
                improvements,
                if improvements == 1 { "" } else { "s" }
            ));
        }
        if regressions > 0 {
            md.push_str(&format!(
                "- {} variant{} significantly slower than baseline\n",
                regressions,
                if regressions == 1 { "" } else { "s" }
            ));
        }

        let (_, slowest_med) = by_median[by_median.len() - 1];
        if fastest_med > 0.0 {
            md.push_str(&format!(
                "- Spread: {:.2}x (fastest {:.1} ns, slowest {:.1} ns)\n",
                slowest_med / fastest_med,
                fastest_med,
                slowest_med
            ));
        }

        md.push('\n');
    }

    // ── Methodology ──
    let m = &ds.meta;
    if m.passes > 0 || m.harness_runs > 0 {
        md.push_str("## Methodology\n\n");
        md.push_str("| Parameter | Value |\n|---|---|\n");
        md.push_str(&format!("| Workload | {} |\n", title));
        if m.passes > 0 {
            md.push_str(&format!("| Passes | {} |\n", m.passes));
        }
        if m.runs_per_pass > 0 {
            md.push_str(&format!("| Runs per pass | {} |\n", m.runs_per_pass));
        }
        if m.batch_size > 0 {
            md.push_str(&format!("| Batch size | {} |\n", m.batch_size));
        }
        if m.harness_runs > 0 {
            md.push_str(&format!("| Harness runs | {} |\n", m.harness_runs));
        }
        if !m.cooldowns_ms.is_empty() {
            let cds: Vec<String> = m.cooldowns_ms.iter().map(|c| format!("{}ms", c)).collect();
            md.push_str(&format!("| Cooldown schedule | {} |\n", cds.join(", ")));
        }
        if m.master_seed != 0 {
            md.push_str(&format!("| Master seed | {:#018x} |\n", m.master_seed));
        }
        if m.counter_freq > 0 {
            md.push_str(&format!("| Counter frequency | {} Hz |\n", m.counter_freq));
        }
        md.push_str(&format!("| Drift correction | {} |\n", m.drift_correction));
        md.push('\n');
    }

    // ── End-to-end combined ──
    md.push_str("## End-to-end (all cooldowns combined)\n\n");
    md.push_str("| Variant | mean | median | best 20% | mid 60% | worst 20% | Δ mean |\n");
    md.push_str("|---|---|---|---|---|---|---|\n");
    for v in &ds.variants {
        let d = pct_delta(v.e2e_all.mean, base.e2e_all.mean);
        let label = if v.name == base.name { "base".into() } else { format!("{:+.2}%", d) };
        md.push_str(&format!(
            "| {} | {:.0}ns | {:.0}ns | {:.0}ns | {:.0}ns | {:.0}ns | {} |\n",
            v.name,
            v.e2e_all.mean,
            v.e2e_all.median,
            v.e2e_all.best_20pct,
            v.e2e_all.mid_60pct,
            v.e2e_all.worst_20pct,
            label
        ));
    }

    // ── Function-under-test only, optionally with throughput ──
    let ops = ds.meta.ops_per_call;
    if ops > 0 {
        md.push_str("\n## Function-under-test only (all cooldowns combined)\n\n");
        md.push_str("| Variant | mean | best 20% | worst 20% | Δ mean | throughput (Gops/s) |\n");
        md.push_str("|---|---|---|---|---|---|\n");
        for v in &ds.variants {
            let d = pct_delta(v.algo_all.mean, base.algo_all.mean);
            let label = if v.name == base.name { "base".into() } else { format!("{:+.2}%", d) };
            // throughput in Gops/s = ops / algo_ns
            let throughput_gops =
                if v.algo_all.mean > 0.0 { ops as f64 / v.algo_all.mean } else { 0.0 };
            md.push_str(&format!(
                "| {} | {:.0}ns | {:.0}ns | {:.0}ns | {} | {:.3} |\n",
                v.name,
                v.algo_all.mean,
                v.algo_all.best_20pct,
                v.algo_all.worst_20pct,
                label,
                throughput_gops
            ));
        }
    } else {
        // The `ratio` normalise mode adds a `× base` column: variant / baseline,
        // the reference-floor lens (with the baseline set to a native-ceiling or
        // null-dispatch variant, this reads as "how many times the floor"). When a
        // null-floor cell is declared (`floor:`), the ratio is floor-differenced:
        // `(variant - floor) / (baseline - floor)`, isolating pure dispatch cost
        // above the null-dispatch floor rather than including the shared common
        // cost the floor cell measures.
        let ratio_mode = ds.meta.normalise_mode == "ratio";
        let floor = ds.floor_mean();
        md.push_str("\n## Function-under-test only (all cooldowns combined)\n\n");
        if ratio_mode {
            md.push_str("| Variant | mean | best 20% | worst 20% | Δ mean | × base |\n");
            md.push_str("|---|---|---|---|---|---|\n");
        } else {
            md.push_str("| Variant | mean | best 20% | worst 20% | Δ mean |\n");
            md.push_str("|---|---|---|---|---|\n");
        }
        for v in &ds.variants {
            let d = pct_delta(v.algo_all.mean, base.algo_all.mean);
            let label = if v.name == base.name { "base".into() } else { format!("{:+.2}%", d) };
            if ratio_mode {
                // difference both sides against the floor cell when one is declared.
                let (v_adj, base_adj) = match floor {
                    Some(f) => {
                        (
                            (v.algo_all.mean - f).max(0.0),
                            (base.algo_all.mean - f).max(0.0),
                        )
                    },
                    None => (v.algo_all.mean, base.algo_all.mean),
                };
                let ratio = if base_adj > 0.0 { v_adj / base_adj } else { 0.0 };
                let rlabel =
                    if v.name == base.name { "1.00×".into() } else { format!("{:.2}×", ratio) };
                md.push_str(&format!(
                    "| {} | {:.0}ns | {:.0}ns | {:.0}ns | {} | {} |\n",
                    v.name,
                    v.algo_all.mean,
                    v.algo_all.best_20pct,
                    v.algo_all.worst_20pct,
                    label,
                    rlabel
                ));
            } else {
                md.push_str(&format!(
                    "| {} | {:.0}ns | {:.0}ns | {:.0}ns | {} |\n",
                    v.name, v.algo_all.mean, v.algo_all.best_20pct, v.algo_all.worst_20pct, label
                ));
            }
        }
        if ratio_mode && floor.is_some() {
            md.push_str(&format!(
                "\nThe `× base` column is floor-differenced against the `{}` cell: \
                 `(variant - floor) / (baseline - floor)`, so it isolates dispatch cost above \
                 the null-dispatch floor rather than the shared common cost.\n",
                ds.meta.floor_variant
            ));
        }
    }

    // ── Hardware counters (rendered only when perf counters were captured) ──
    if ds.variants.iter().any(|v| v.mean_instructions > 0.0) {
        md.push_str("\n## Hardware counters (per call)\n\n");
        md.push_str("| Variant | instructions | cycles | IPC | × base instr |\n");
        md.push_str("|---|---|---|---|---|\n");
        let base_instr = base.mean_instructions;
        for v in &ds.variants {
            let ipc = if v.mean_cycles > 0.0 { v.mean_instructions / v.mean_cycles } else { 0.0 };
            let ratio = if base_instr > 0.0 { v.mean_instructions / base_instr } else { 0.0 };
            let rlabel = if v.name == base.name {
                "1.00×".to_string()
            } else {
                format!("{:.2}×", ratio)
            };
            md.push_str(&format!(
                "| {} | {:.0} | {:.0} | {:.3} | {} |\n",
                v.name, v.mean_instructions, v.mean_cycles, ipc, rlabel
            ));
        }
        md.push_str(
            "\nInstructions and cycles are the mean over the variant's samples for the measured region. \
             IPC is instructions per cycle. The instruction ratio isolates whether a variant wins by \
             retiring fewer instructions or by executing the same instructions more efficiently.\n",
        );
    }

    // ── Setup / iteration split (rendered only for matrix-scaffold benches) ──
    // This surfaces the one-time setup cost S that the review panel found hidden
    // in untimed prep, alongside the per-iteration run cost I, and computes the
    // tier breakeven k* = (S_v - S_base) / (I_base - I_v): the number of
    // iterations at which paying variant v's higher setup is repaid by its lower
    // per-iteration cost. A blank k* means v does not trade setup against
    // iteration cost against the baseline (it is dominant or dominated on both).
    if ds.variants.iter().any(|v| v.mean_setup_ns > 0.0) {
        md.push_str("\n## Setup vs iteration cost (per call)\n\n");
        md.push_str("| Variant | setup S (ns) | first-touch (ns) | run I (ns) | k* vs base |\n");
        md.push_str("|---|---|---|---|---|\n");
        let base_s = base.mean_setup_ns;
        let base_i = base.algo_all.mean;
        for v in &ds.variants {
            let ds_setup = v.mean_setup_ns - base_s;
            let di = base_i - v.algo_all.mean;
            // k* is a real crossover only when the setup delta and the
            // iteration-cost delta point the same way (v pays more setup to save
            // per iteration, or the reverse); otherwise there is no break-even.
            let kstar = if v.name == base.name {
                "n/a".to_string()
            } else if di.abs() > f64::EPSILON && (ds_setup / di) > 0.0 {
                format!("{:.0}", ds_setup / di)
            } else {
                "n/a".to_string()
            };
            md.push_str(&format!(
                "| {} | {:.1} | {:.1} | {:.1} | {} |\n",
                v.name, v.mean_setup_ns, v.mean_first_ns, v.algo_all.mean, kstar
            ));
        }
        md.push_str(
            "\nSetup S is the one-time build cost (timed on every call by the matrix scaffold, so it \
             cannot hide in untimed prep). Run I is the calibrated per-iteration cost. First-touch is \
             the cold first pass before caches and the predictor warm. k* is the iteration count at \
             which a higher-setup, lower-per-iteration variant repays its setup against the baseline.\n",
        );
    }

    // ── Performance model (roofline) ──
    if ops > 0 {
        md.push_str("\n## Performance model\n\n");

        let mut peak_gops = 0.0f64;
        let mut peak_variant = "";
        for v in &ds.variants {
            if v.algo_all.best_20pct > 0.0 {
                let gops = ops as f64 / v.algo_all.best_20pct;
                if gops > peak_gops {
                    peak_gops = gops;
                    peak_variant = &v.name;
                }
            }
        }
        md.push_str(&format!(
            "- Peak throughput: **{:.3} Gops/s** ({}; best 20% batches)\n",
            peak_gops, peak_variant
        ));
        md.push_str(&format!("- Ops per call: {}\n", ops));

        md.push_str("\n| Variant | Gops/s (median) | % of peak |\n|---|---|---|\n");
        for v in &ds.variants {
            if v.algo_all.median > 0.0 {
                let gops = ops as f64 / v.algo_all.median;
                let pct = if peak_gops > 0.0 { gops / peak_gops * 100.0 } else { 0.0 };
                md.push_str(&format!("| {} | {:.3} | {:.1}% |\n", v.name, gops, pct));
            }
        }
    }

    // ── Per-cooldown breakdown ──
    md.push_str("\n## Per-cooldown breakdown (e2e mean)\n\n");
    let cds: Vec<u64> = base.e2e_per_cd.keys().cloned().collect();
    md.push_str("| Variant |");
    for cd in &cds {
        md.push_str(&format!(" {}ms |", cd));
    }
    md.push_str(" avg | Δ avg |\n|---|");
    for _ in &cds {
        md.push_str("---|");
    }
    md.push_str("---|---|\n");

    for v in &ds.variants {
        md.push_str(&format!("| {}", v.name));
        let mut sum = 0.0;
        for cd in &cds {
            if let Some(s) = v.e2e_per_cd.get(cd) {
                md.push_str(&format!(" | {:.0}ns", s.mean));
                sum += s.mean;
            } else {
                md.push_str(" | - ");
            }
        }
        let avg = sum / cds.len().max(1) as f64;
        let base_avg: f64 = cds
            .iter()
            .filter_map(|cd| base.e2e_per_cd.get(cd).map(|s| s.mean))
            .sum::<f64>()
            / cds.len().max(1) as f64;
        let d = pct_delta(avg, base_avg);
        let label = if v.name == base.name { "base".into() } else { format!("{:+.2}%", d) };
        md.push_str(&format!(" | {:.0}ns | {} |\n", avg, label));
    }

    // ── Statistical comparison with BH-FDR correction ──
    //
    // Each arm's median and interval are its entry in the record, worked out
    // here from the same samples by the same function: the median of every warm
    // batch, and bounds from its worker processes. Its differences with the
    // baseline, their interval and their tests are over the batches paired with
    // the baseline, at 95%, as the heading says.
    md.push_str(
        "\n## Statistical comparison (algo; interval over worker processes; differences and \
         their 95% bootstrap CI over paired batches)\n\n",
    );
    md.push_str(
        "| Variant | median | Δ median | Δ CI | worker interval | sig? | adj. p | sign p | ties |\n",
    );
    md.push_str("|---|---|---|---|---|---|---|---|---|\n");

    let base_keyed = &ds.variants[ds.baseline_idx].keyed_algo;
    let base_algo: Vec<f64> = base_keyed.iter().map(|&(_, _, _, v)| v).collect();
    let arm_numbers = |v: &crate::analysis::VariantAnalysis| {
        let per_worker =
            crate::interval::batches_per_worker(ds.meta.runs_per_pass, ds.meta.batch_size);
        let workers = crate::interval::workers_from_keyed(&v.keyed_algo);
        crate::interval::entry_of(&workers, per_worker, ds.meta.master_seed)
            .expect("a variant of a dataset has at least one sample")
    };
    let base_entry = arm_numbers(&ds.variants[ds.baseline_idx]);
    let (base_ci_lo, base_med, base_ci_hi) = (
        base_entry.ci_lo_ns(),
        base_entry.median_ns(),
        base_entry.ci_hi_ns(),
    );

    struct CmpRow {
        variant_idx:    usize,
        v_med:          f64,
        v_ci_lo:        f64,
        v_ci_hi:        f64,
        diff_label:     String,
        ci_delta_label: String,
        sig_label:      &'static str,
        sign_p:         f64,
        ties_label:     String,
    }

    let mut rows: Vec<CmpRow> = Vec::new();
    let mut p_values: Vec<(usize, f64)> = Vec::new();

    for (i, v) in ds.variants.iter().enumerate() {
        if i == ds.baseline_idx {
            continue;
        }

        // Re-pair variant samples against base by matching (run, pass, cooldown_ms).
        // One helper, shared with the highlights engine, so the table and the
        // highlights above it can never pair the same samples two ways.
        let (variant_paired, base_paired) = crate::summary::pair_keyed(&v.keyed_algo, base_keyed);

        // Fall back to positional pairing if no key matches
        // (e.g. single-run data).
        let (variant_algo, base_algo_paired) = if variant_paired.is_empty() {
            let va: Vec<f64> = v.keyed_algo.iter().map(|&(_, _, _, x)| x).collect();
            (va, base_algo.clone())
        } else {
            (variant_paired, base_paired)
        };

        let entry = arm_numbers(v);
        let (v_ci_lo, v_med, v_ci_hi) = (entry.ci_lo_ns(), entry.median_ns(), entry.ci_hi_ns());
        let cmp = compare(&variant_algo, &base_algo_paired, 0xC0C0_CAFE ^ i as u64);

        let ci_delta_label = format!("[{:+.0}, {:+.0}]ns", cmp.ci_lo_ns, cmp.ci_hi_ns);

        let sig_label = if cmp.significant { "YES" } else { "no" };
        let diff_label = if cmp.significant {
            format!("{:+.1}ns ({:+.1}%)", cmp.median_diff_ns, cmp.pct)
        } else {
            "no significant difference".into()
        };

        // Warn when ties exceed 10% of total paired samples. The sign
        // test drops ties, so a high tie fraction reduces effective
        // sample size.
        let total_pairs = variant_algo.len().min(base_algo_paired.len()) as u32;
        let ties_label = if total_pairs > 0 && cmp.ties * 10 > total_pairs {
            format!(
                "**{}** ({:.0}%, HIGH)",
                cmp.ties,
                cmp.ties as f64 / total_pairs as f64 * 100.0
            )
        } else if cmp.ties > 0 {
            format!("{}", cmp.ties)
        } else {
            "0".into()
        };

        p_values.push((rows.len(), cmp.sign_test_p));

        rows.push(CmpRow {
            variant_idx: i,
            v_med,
            v_ci_lo,
            v_ci_hi,
            diff_label,
            ci_delta_label,
            sig_label,
            sign_p: cmp.sign_test_p,
            ties_label,
        });
    }

    // Apply Benjamini-Hochberg FDR correction
    bh_fdr_adjust(&mut p_values);
    let mut adj_p_by_row = vec![1.0f64; rows.len()];
    for (row_idx, adj_p) in &p_values {
        adj_p_by_row[*row_idx] = *adj_p;
    }

    // Baseline row
    md.push_str(&format!(
        "| {} | {:.0}ns | base | --- | [{:.0}, {:.0}] | --- | --- | --- | --- |\n",
        base.name, base_med, base_ci_lo, base_ci_hi
    ));

    for (row_idx, row) in rows.iter().enumerate() {
        let adj_p = adj_p_by_row[row_idx];
        let adj_sig = if adj_p < 0.05 { "YES" } else { "no" };
        let sig_display = if adj_sig != row.sig_label {
            format!("{} (adj: {})", row.sig_label, adj_sig)
        } else {
            row.sig_label.to_string()
        };
        let v = &ds.variants[row.variant_idx];
        md.push_str(&format!(
            "| {} | {:.0}ns | {} | {} | [{:.0}, {:.0}] | {} | {:.4} | {:.4} | {} |\n",
            v.name,
            row.v_med,
            row.diff_label,
            row.ci_delta_label,
            row.v_ci_lo,
            row.v_ci_hi,
            sig_display,
            adj_p,
            row.sign_p,
            row.ties_label
        ));
    }

    // ── Per-pass consistency (nonstop) with autocorrelation ──
    //
    // One row per (run, pass) at cooldown 0, and each variant is looked up by
    // that key rather than by position in its own vector: a variant that lost a
    // pass to a timeout has a shorter series, and comparing by index put every
    // row after the gap against a different pass. The column is the algorithm
    // time, which is what the series holds.
    md.push_str("\n## Per-pass consistency (nonstop algo, Δ vs baseline)\n\n");
    let n_passes = base.nonstop_per_pass.len();
    if n_passes > 0 {
        md.push_str("| Run | Pass |");
        md.push_str(&format!(" {} |", base.name));
        for v in &ds.variants {
            if v.name != base.name {
                md.push_str(&format!(" {} |", v.name));
            }
        }
        md.push_str("\n|---|---|");
        md.push_str("---|");
        for v in &ds.variants {
            if v.name != base.name {
                md.push_str("---|");
            }
        }
        md.push('\n');

        for &((run, pass), bval) in &base.nonstop_per_pass {
            md.push_str(&format!("| {} | {} | {:.0}ns", run, pass, bval));
            for v in &ds.variants {
                if v.name == base.name {
                    continue;
                }
                match v.nonstop_per_pass.iter().find(|(k, _)| *k == (run, pass)) {
                    Some(&(_, vval)) => {
                        md.push_str(&format!(" | {:+.1}%", pct_delta(vval, bval)));
                    },
                    None => md.push_str(" | - "),
                }
            }
            md.push_str(" |\n");
        }

        md.push_str("\n**Autocorrelation (lag-1) per-pass series:**\n\n");
        md.push_str("| Variant | r₁ | note |\n|---|---|---|\n");
        for v in &ds.variants {
            let r = v.autocorrelation;
            let note = if r.abs() < 0.2 {
                "ok"
            } else if r > 0.5 {
                "HIGH+ (drift/warm-up)"
            } else if r < -0.5 {
                "HIGH- (thermal bounce)"
            } else if r > 0.2 {
                "moderate+"
            } else {
                "moderate-"
            };
            md.push_str(&format!("| {} | {:.3} | {} |\n", v.name, r, note));
        }

        md.push_str("\n**Consistency summary:**\n\n");
        for v in &ds.variants {
            if v.name == base.name {
                continue;
            }
            // Counted over the passes both variants actually ran, which is what
            // the denominator has to be: an index-paired count divided by the
            // baseline's length reported wins against passes the variant never
            // had.
            let mut wins = 0;
            let mut losses = 0;
            let mut total = 0;
            for &(key, bval) in &base.nonstop_per_pass {
                let Some(&(_, vval)) = v.nonstop_per_pass.iter().find(|(k, _)| *k == key) else {
                    continue;
                };
                total += 1;
                let d = pct_delta(vval, bval);
                if d < -0.1 {
                    wins += 1;
                } else if d > 0.1 {
                    losses += 1;
                }
            }
            md.push_str(&format!(
                "- **{}**: won {}/{}, lost {}/{}\n",
                v.name, wins, total, losses, total
            ));
        }
    }

    // ── Bridge overhead ──
    md.push_str("\n## Bridge overhead per variant\n\n");
    md.push_str("| Variant | mean bridge | algo mean | bridge % | flag |\n");
    md.push_str("|---|---|---|---|---|\n");
    for v in &ds.variants {
        let bridge_mean = v.bridge_all.mean;
        let algo_mean = v.algo_all.mean;
        let pct = if algo_mean > 0.0 { bridge_mean / algo_mean * 100.0 } else { 0.0 };
        let flag = if pct > 5.0 { "HIGH" } else { "" };
        md.push_str(&format!(
            "| {} | {:.1}ns | {:.1}ns | {:.1}% | {} |\n",
            v.name, bridge_mean, algo_mean, pct, flag
        ));
    }

    // ── Quality scores (only if any variant has scores) ──
    let any_scores = ds.variants.iter().any(|v| !v.scores.is_empty());
    if any_scores {
        md.push_str("\n## Quality scores\n\n");
        md.push_str("| Variant | min | mean | median | max |\n");
        md.push_str("|---|---|---|---|---|\n");
        for v in &ds.variants {
            if v.scores.is_empty() {
                md.push_str(&format!("| {} | - | - | - | - |\n", v.name));
                continue;
            }
            let mut s = v.scores.clone();
            s.sort_by(|a, b| a.total_cmp(b));
            let n = s.len();
            let min = s[0];
            let max = s[n - 1];
            let mean = s.iter().sum::<f64>() / n as f64;
            let median = if n % 2 == 0 { (s[n / 2 - 1] + s[n / 2]) / 2.0 } else { s[n / 2] };
            md.push_str(&format!(
                "| {} | {:.2} | {:.2} | {:.2} | {:.2} |\n",
                v.name, min, mean, median, max
            ));
        }
    }

    // ── Per-pattern breakdown (tagged routines) ──
    if !ds.tag_names.is_empty() {
        let tags: Vec<(u8, &str)> = ds.tag_names.iter().map(|(&k, v)| (k, v.as_str())).collect();

        md.push_str("\n## Per-pattern algo timing (ns)\n\n");
        md.push_str("| Variant |");
        for &(_, name) in &tags {
            md.push_str(&format!(" {} med | {} CV |", name, name));
        }
        md.push_str("\n|---|");
        for _ in &tags {
            md.push_str("---|---|");
        }
        md.push('\n');

        for v in &ds.variants {
            md.push_str(&format!("| {}", v.name));
            for &(tag, _) in &tags {
                if let Some(s) = v.algo_per_tag.get(&tag) {
                    let cv = if s.mean > 0.0 { s.std_dev / s.mean * 100.0 } else { 0.0 };
                    md.push_str(&format!(" | {:.1} | {:.1}%", s.median, cv));
                } else {
                    md.push_str(" | - | -");
                }
            }
            md.push_str(" |\n");
        }
    }

    // ── Per-cooldown coefficient of variation ──
    let all_cds: Vec<u64> = base.e2e_per_cd.keys().cloned().collect();
    let nonzero_cds: Vec<u64> = all_cds.iter().cloned().filter(|&cd| cd > 0).collect();
    if !nonzero_cds.is_empty() {
        md.push_str("\n## Per-cooldown coefficient of variation (algo)\n\n");
        md.push_str("Coefficient of variation = std_dev / mean. Lower = more stable.\n\n");
        md.push_str("| Variant |");
        for cd in &nonzero_cds {
            md.push_str(&format!(" {}ms CV |", cd));
        }
        md.push_str("\n|---|");
        for _ in &nonzero_cds {
            md.push_str("---|");
        }
        md.push('\n');
        for v in &ds.variants {
            md.push_str(&format!("| {}", v.name));
            for cd in &nonzero_cds {
                if let Some(s) = v.algo_per_cd.get(cd) {
                    let cv = if s.mean > 0.0 { s.std_dev / s.mean * 100.0 } else { 0.0 };
                    md.push_str(&format!(" | {:.1}%", cv));
                } else {
                    md.push_str(" | -");
                }
            }
            md.push_str(" |\n");
        }
    }

    // ── ASCII histogram of algo_ns distribution per variant ──
    md.push_str("\n## Distribution (algo ns)\n\n");
    md.push_str("```\n");
    let hist_bins = 20;
    let hist_width = 40;
    for v in &ds.variants {
        let vals: Vec<f64> = v.keyed_algo.iter().map(|&(_, _, _, ns)| ns).collect();
        if vals.is_empty() {
            continue;
        }
        let lo = v.algo_all.best_20pct;
        let hi = v.algo_all.worst_20pct;
        if hi <= lo {
            continue;
        }

        let bin_width = (hi - lo) / hist_bins as f64;
        let mut bins = vec![0u32; hist_bins];
        let mut below = 0u32;
        let mut above = 0u32;
        for &x in &vals {
            if x < lo {
                below += 1;
            } else if x >= hi {
                above += 1;
            } else {
                let b = ((x - lo) / bin_width) as usize;
                bins[b.min(hist_bins - 1)] += 1;
            }
        }
        let max_count = *bins.iter().max().unwrap_or(&1).max(&1);

        md.push_str(&format!(
            "{} (n={}, range {:.1}-{:.1} ns)\n",
            v.name,
            vals.len(),
            lo,
            hi
        ));
        for (i, &count) in bins.iter().enumerate() {
            let bar_len = (count as f64 / max_count as f64 * hist_width as f64) as usize;
            let edge = lo + i as f64 * bin_width;
            md.push_str(&format!("  {:7.1} |{}\n", edge, "#".repeat(bar_len)));
        }
        if below > 0 || above > 0 {
            md.push_str(&format!("  ({} below, {} above range)\n", below, above));
        }
        md.push('\n');
    }
    md.push_str("```\n");

    // ── Automated diagnostics ──
    let mut anomalies: Vec<String> = Vec::new();

    for v in &ds.variants {
        let s = &v.algo_all;
        if s.count < 2 {
            continue;
        }

        let cv = if s.mean > 0.0 { s.std_dev / s.mean * 100.0 } else { 0.0 };
        if cv > 20.0 {
            anomalies.push(format!(
                "**{}**: CV={:.1}% (high variance, measurements may be unstable)",
                v.name, cv
            ));
        }

        if s.best_20pct > 0.0 && s.worst_20pct / s.best_20pct > 3.0 {
            anomalies.push(format!(
                "**{}**: worst_20/best_20 = {:.1}x (possible bimodal distribution)",
                v.name,
                s.worst_20pct / s.best_20pct
            ));
        }

        if v.autocorrelation > 0.5 {
            anomalies.push(format!(
                "**{}**: autocorrelation={:.2} (measurement drift or warm-up artifact)",
                v.name, v.autocorrelation
            ));
        }

        if v.bridge_all.median > 0.0 && s.median > 0.0 {
            let bridge_pct = v.bridge_all.median / s.median * 100.0;
            if bridge_pct > 10.0 {
                anomalies.push(format!(
                    "**{}**: bridge={:.1}% of algo (FFI overhead may distort results)",
                    v.name, bridge_pct
                ));
            }
        }
    }

    if !anomalies.is_empty() {
        md.push_str("\n## Diagnostics\n\n");
        for a in &anomalies {
            md.push_str(&format!("- {}\n", a));
        }
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::DataSet;
    use crate::sample::Sample;

    fn sample(variant: &str, algo: f64) -> Sample {
        Sample {
            run:          0,
            pass:         0,
            cooldown_ms:  0,
            mode:         "warm".into(),
            variant:      variant.into(),
            e2e_ns:       algo + 10.0,
            algo_ns:      algo,
            bridge_ns:    10.0,
            batch_idx:    0,
            batch_count:  1,
            score:        None,
            input_tag:    None,
            instructions: 0,
            cycles:       0,
            setup_ns:     0.0,
            first_ns:     0.0,
            digest:       0,
        }
    }

    // two variants, "switch" (baseline, mean ~100) and "threaded" (mean ~50), so
    // the ratio is a clean 0.50x. from_samples sorts by name and defaults
    // baseline_idx to 0, so "switch" (< "threaded") is the baseline.
    fn ds_with(mode: &str, switch_algo: [f64; 3]) -> DataSet {
        let samples: Vec<Sample> = switch_algo
            .iter()
            .flat_map(|&s| [sample("switch", s), sample("threaded", s / 2.0)])
            .collect();
        let mut ds = DataSet::from_samples(&samples, "warm");
        ds.meta.normalise_mode = mode.into();
        ds
    }

    /// One sample at `(run 1, pass, cooldown 0)`: one batch of a worker process.
    fn worker_batch(variant: &str, pass: usize, algo: f64) -> Sample {
        Sample {
            run: 1,
            pass,
            ..sample(variant, algo)
        }
    }

    /// A comparison whose pairing drops a sample: `bbb` ran a fifth worker
    /// process the baseline did not, so the pairing by run, pass and cooldown
    /// leaves it out of the differences.
    fn unpaired_samples() -> Vec<Sample> {
        let mut out = Vec::new();
        for (pass, level) in [(1, 100.0), (2, 101.0), (3, 103.0), (4, 104.0)] {
            out.push(worker_batch("aaa", pass, level));
        }
        for (pass, level) in [(1, 50.0), (2, 51.0), (3, 53.0), (4, 54.0), (5, 500.0)] {
            out.push(worker_batch("bbb", pass, level));
        }
        out
    }

    /// The row of `name` in the statistical comparison table.
    fn comparison_row(md: &str, name: &str) -> String {
        let table = md
            .split("## Statistical comparison")
            .nth(1)
            .expect("the table");
        let table = table.split("\n## ").next().expect("the table's end");
        table
            .lines()
            .find(|l| l.starts_with(&format!("| {name} |")))
            .unwrap_or_else(|| panic!("no row of {name} in {table}"))
            .to_string()
    }

    /// Each arm's median and interval in the comparison table are the arm's
    /// entry: over every warm batch of the arm and its worker processes, not over
    /// the batches the pairing with the baseline leaves. `bbb`'s fifth worker
    /// process is dropped from its differences and counted in its interval: its
    /// median is 53, the median of its five batches, and its bounds are the least
    /// and greatest of its worker medians, 50 and 500; paired, it would read 52
    /// between 50 and 54.
    ///
    /// Mutation that fails it: the median and bootstrap taken over the paired
    /// batches again.
    #[test]
    fn the_report_names_and_prints_each_arm_s_interval_over_worker_processes() {
        let ds = DataSet::from_samples(&unpaired_samples(), "warm");
        let md = generate(&ds, "t");
        let base = comparison_row(&md, "aaa");
        assert!(
            base.starts_with("| aaa | 102ns | base | --- | [100, 104] |"),
            "{base}"
        );
        let row = comparison_row(&md, "bbb");
        assert!(
            row.starts_with("| bbb | 53ns |"),
            "the median of every batch of the arm: {row}"
        );
        assert!(
            row.contains("| [50, 500] |"),
            "the least and greatest worker median: {row}"
        );
        assert!(
            !row.contains("[50, 54]"),
            "not the interval over the paired batches: {row}"
        );
    }

    /// The heading and the column say what each number is: the interval over
    /// worker processes, and the differences, their interval and their tests over
    /// paired batches.
    ///
    /// Mutation that fails it: the old heading, the 95% said of the worker
    /// interval as well, or the column left as `95% CI`.
    #[test]
    fn the_report_heading_says_its_differences_are_over_paired_batches() {
        let md = generate(&DataSet::from_samples(&unpaired_samples(), "warm"), "t");
        let heading = md
            .lines()
            .find(|l| l.starts_with("## Statistical comparison"))
            .expect("the heading");
        assert!(heading.contains("over paired batches"), "{heading}");
        assert!(heading.contains("over worker processes"), "{heading}");
        // The 95% is the differences' interval only: the clause of the worker
        // interval holds no figure, and the clause of the differences holds it.
        let clauses: Vec<&str> = heading.split(';').collect();
        let worker = clauses
            .iter()
            .find(|c| c.contains("worker processes"))
            .expect("the clause of the worker interval");
        let differences = clauses
            .iter()
            .find(|c| c.contains("differences"))
            .expect("the clause of the differences");
        assert!(
            !worker.contains("95%"),
            "no figure on the worker interval: {heading}"
        );
        assert!(
            differences.contains("95%") && differences.contains("over paired batches"),
            "the figure belongs to the differences over paired batches: {heading}"
        );
        assert_eq!(
            heading.matches("95%").count(),
            1,
            "the figure is said once: {heading}"
        );
        let columns = md
            .lines()
            .find(|l| l.starts_with("| Variant | median |"))
            .expect("the table's columns");
        assert!(columns.contains("| worker interval |"), "{columns}");
        assert!(
            !columns.contains("95% CI"),
            "the column no longer calls the interval a CI: {columns}"
        );
        assert!(
            columns.contains("| Δ CI |"),
            "the differences' interval keeps its column: {columns}"
        );
    }

    #[test]
    fn ratio_mode_adds_base_column() {
        let md = generate(&ds_with("ratio", [90.0, 100.0, 110.0]), "t");
        assert!(
            md.contains("| \u{0394} mean | \u{00d7} base |"),
            "ratio header present"
        );
        assert!(md.contains("1.00\u{00d7}"), "baseline row reads 1.00x");
        assert!(md.contains("0.50\u{00d7}"), "threaded is half the baseline");
    }

    #[test]
    fn subtract_mode_omits_base_column() {
        let md = generate(&ds_with("subtract", [90.0, 100.0, 110.0]), "t");
        assert!(
            !md.contains("\u{00d7} base"),
            "no ratio column outside ratio mode"
        );
    }

    #[test]
    fn floor_differences_the_ratio_against_the_named_cell() {
        // switch (baseline) 100, threaded 50, nullfloor 20. With floor = nullfloor
        // the ratio is floor-differenced: threaded = (50-20)/(100-20) = 0.375x, not
        // the raw 0.50x; the floor cell itself reads (20-20)/(100-20) = 0.00x.
        let samples: Vec<Sample> = [100.0, 100.0, 100.0]
            .iter()
            .flat_map(|_| {
                [sample("switch", 100.0), sample("threaded", 50.0), sample("nullfloor", 20.0)]
            })
            .collect();
        let mut ds = DataSet::from_samples(&samples, "warm").with_baseline("switch");
        ds.meta.normalise_mode = "ratio".into();
        ds = ds.with_floor("nullfloor");
        let md = generate(&ds, "t");
        assert!(
            md.contains("0.38\u{00d7}"),
            "threaded floor-differenced ratio ~0.375x, got:\n{md}"
        );
        assert!(
            md.contains("0.00\u{00d7}"),
            "floor cell differences to 0.00x"
        );
        assert!(
            md.contains("floor-differenced against the `nullfloor` cell"),
            "note present"
        );
        // without the floor the same data gives the raw 0.50x.
        let mut ds_raw = DataSet::from_samples(&samples, "warm").with_baseline("switch");
        ds_raw.meta.normalise_mode = "ratio".into();
        let md_raw = generate(&ds_raw, "t");
        assert!(
            md_raw.contains("0.50\u{00d7}"),
            "raw ratio is 0.50x without a floor"
        );
    }

    #[test]
    fn ratio_mode_zero_base_does_not_panic() {
        // an all-zero baseline (e.g. a degenerate floor variant) must render
        // 0.00x for the others without a divide-by-zero panic.
        let md = generate(&ds_with("ratio", [0.0, 0.0, 0.0]), "t");
        assert!(md.contains("1.00\u{00d7}"), "base still 1.00x");
        assert!(md.contains("0.00\u{00d7}"), "guarded ratio renders 0.00x");
    }

    #[test]
    fn hardware_counters_section_renders_only_when_present() {
        // samples carrying perf counts produce the Hardware counters section with
        // IPC and the instruction ratio; zero counts omit it entirely.
        let mk = |variant: &str, instr: u64, cyc: u64| {
            let mut s = sample(variant, 100.0);
            s.instructions = instr;
            s.cycles = cyc;
            s
        };
        // switch: 200/100 = IPC 2.0; threaded: 150/50 = IPC 3.0; instr ratio 0.75.
        let samples = vec![
            mk("switch", 200, 100),
            mk("switch", 200, 100),
            mk("threaded", 150, 50),
            mk("threaded", 150, 50),
        ];
        let md = generate(&DataSet::from_samples(&samples, "warm"), "t");
        assert!(
            md.contains("## Hardware counters"),
            "section renders when counters present"
        );
        assert!(
            md.contains("| instructions | cycles | IPC"),
            "counter columns present"
        );
        assert!(md.contains("2.000"), "switch IPC 2.0");
        assert!(md.contains("3.000"), "threaded IPC 3.0");
        assert!(
            md.contains("0.75\u{00d7}"),
            "instruction ratio threaded/switch = 0.75x"
        );

        // no counters -> no section.
        let md0 = generate(&ds_with("subtract", [100.0, 100.0, 100.0]), "t");
        assert!(
            !md0.contains("## Hardware counters"),
            "section omitted when counters are zero"
        );
    }

    #[test]
    fn setup_iteration_section_renders_with_correct_kstar() {
        // switch (baseline): setup 100, run 100. threaded: setup 300, run 50.
        // k* = (S_v - S_base) / (I_base - I_v) = (300-100)/(100-50) = 4: threaded's
        // extra 200ns setup is repaid by its 50ns/iter saving after 4 iterations.
        let mk = |variant: &str, setup: f64, algo: f64| {
            let mut s = sample(variant, algo);
            s.setup_ns = setup;
            s.first_ns = algo * 1.5;
            s
        };
        let samples = vec![
            mk("switch", 100.0, 100.0),
            mk("switch", 100.0, 100.0),
            mk("threaded", 300.0, 50.0),
            mk("threaded", 300.0, 50.0),
        ];
        let md = generate(&DataSet::from_samples(&samples, "warm"), "t");
        assert!(
            md.contains("## Setup vs iteration cost"),
            "section renders when setup present"
        );
        assert!(
            md.contains("| setup S (ns) | first-touch (ns) | run I (ns) | k* vs base |"),
            "columns present"
        );
        // threaded's k* row: setup 300.0, run 50.0, k* = 4.
        assert!(
            md.contains("| threaded | 300.0 | 75.0 | 50.0 | 4 |"),
            "threaded k* is 4"
        );
        assert!(
            md.contains("| switch | 100.0 | 150.0 | 100.0 | n/a |"),
            "baseline row has no k*"
        );

        // no setup measured -> no section (plain timed! benches).
        let md0 = generate(&ds_with("subtract", [100.0, 100.0, 100.0]), "t");
        assert!(
            !md0.contains("## Setup vs iteration cost"),
            "section omitted when setup is zero"
        );
    }
}

#[cfg(test)]
mod methodology_tests {
    use crate::analysis::DataSet;
    use crate::config::BenchConfig;
    use crate::sample::Sample;

    fn s(variant: &str, algo: f64, batch: usize) -> Sample {
        Sample {
            run:          1,
            pass:         1,
            cooldown_ms:  0,
            mode:         "warm".into(),
            variant:      variant.into(),
            e2e_ns:       algo,
            algo_ns:      algo,
            bridge_ns:    0.0,
            batch_idx:    batch,
            batch_count:  5000,
            score:        None,
            input_tag:    None,
            instructions: 0,
            cycles:       0,
            setup_ns:     0.0,
            first_ns:     0.0,
            digest:       0,
        }
    }

    fn ds() -> DataSet {
        let samples: Vec<Sample> = (0 .. 6)
            .flat_map(|b| [s("aaa", 100.0 + b as f64, b), s("bbb", 50.0 + b as f64, b)])
            .collect();
        DataSet::from_samples(&samples, "warm")
    }

    /// The methodology table is what lets a reader judge how a number was
    /// produced, and it is gated on `meta.passes > 0 || meta.harness_runs > 0`.
    /// Nothing populated either field before, so the whole section was
    /// unreachable on every path and no report ever stated its passes, runs,
    /// batch size, cooldown schedule, seed or counter frequency.
    #[test]
    fn a_report_states_the_methodology_it_was_produced_under() {
        let cfg = BenchConfig {
            passes: 7,
            runs_per_pass: 1234,
            batch_size: 100,
            harness_runs: 2,
            cooldowns_ms: vec![0, 250],
            master_seed: 0xDEAD_BEEF_0000_0001,
            ..BenchConfig::default()
        };
        let md = super::generate(&ds().with_methodology(&cfg), "t");
        assert!(
            md.contains("## Methodology"),
            "the report carries no methodology section"
        );
        assert!(md.contains("| Passes | 7 |"), "no pass count");
        assert!(md.contains("| Runs per pass | 1234 |"), "no run count");
        assert!(md.contains("| Batch size | 100 |"), "no batch size");
        assert!(md.contains("| Harness runs | 2 |"), "no harness run count");
        assert!(md.contains("| Master seed |"), "no master seed");
        assert!(
            md.contains("| Cooldown schedule | 0ms, 250ms |"),
            "no schedule"
        );
    }

    /// Catalogued gap, not a regression. `write_run` persists the samples and an
    /// `EnvMeta` sidecar; neither carries `passes`, `runs_per_pass`,
    /// `batch_size`, `harness_runs`, `cooldowns_ms` or `master_seed`. So a
    /// findings file regenerated with `--report-only` is missing the whole
    /// methodology section that the original run's file carries, and nothing in
    /// either file says the two were produced differently.
    ///
    /// Green when the run parameters reach the sidecar and `report_from_csv`
    /// reads them back.
    #[test]
    #[ignore = "catalogue: run parameters are not persisted, so --report-only \
                cannot restate the methodology of the run it re-renders"]
    fn a_report_regenerated_from_a_csv_states_the_same_methodology() {
        let dir = mockspace_manifest::scratch::held();
        std::fs::create_dir_all(&dir).expect("temp dir");
        let csv = dir.join(mockspace_bench_layout::SAMPLES_FILE);
        let out = dir.join(mockspace_bench_layout::REPORT_FILE);
        let cfg = BenchConfig {
            passes: 7,
            runs_per_pass: 1234,
            batch_size: 100,
            harness_runs: 2,
            cooldowns_ms: vec![0, 250],
            master_seed: 0xDEAD_BEEF_0000_0001,
            ..BenchConfig::default()
        };
        let result = crate::sample::BenchResult {
            title:       "t".into(),
            env:         crate::env::EnvMeta::default(),
            samples:     (0 .. 6)
                .flat_map(|b| [s("aaa", 100.0 + b as f64, b), s("bbb", 50.0 + b as f64, b)])
                .collect(),
            cache_path:  csv.display().to_string(),
            report_path: out.display().to_string(),
        };
        crate::harness::write_run(&result, &dir, "20261115T000000Z-a").expect("run");
        crate::report_from_csv(&csv, &out.display().to_string(), "warm", "t").expect("report");
        let md = std::fs::read_to_string(&out).expect("read");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            md.contains("| Passes | 7 |"),
            "the regenerated report states no pass count; the original states {}",
            cfg.passes
        );
    }

    /// The seed the report's Highlights section bootstraps with is
    /// `ds.meta.master_seed`, so a dataset built for reporting has to carry the
    /// seed the run actually used. A dataset that reports seed 0 is reporting a
    /// seed no run ever had.
    #[test]
    fn a_dataset_built_for_a_config_carries_that_configs_methodology() {
        let cfg = BenchConfig {
            passes: 7,
            runs_per_pass: 1234,
            batch_size: 100,
            harness_runs: 2,
            cooldowns_ms: vec![0, 250],
            master_seed: 0xDEAD_BEEF_0000_0001,
            ..BenchConfig::default()
        };
        let d = ds().with_methodology(&cfg);
        assert_eq!(d.meta.passes, 7);
        assert_eq!(d.meta.runs_per_pass, 1234);
        assert_eq!(d.meta.batch_size, 100);
        assert_eq!(d.meta.harness_runs, 2);
        assert_eq!(d.meta.cooldowns_ms, vec![0, 250]);
        assert_eq!(d.meta.master_seed, 0xDEAD_BEEF_0000_0001);
        assert_ne!(
            d.meta.master_seed, 0,
            "seed 0 is the bootstrap RNG's fixed point; a report must never \
             bootstrap with it"
        );
    }
}
