//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Cross-crate lint: active changelists must compare to deprecated ones.
//!
//! When a changelist is deprecated and a new one created in its place,
//! the new changelist must include a "Comparison to deprecated changelist"
//! section that:
//! 1. Contains a `## Comparison to deprecated changelist` header
//! 2. Has `###` subheaders matching each `##` header in the deprecated CL
//! 3. Mentions all backtick-wrapped type/trait/macro names from the deprecated CL
//!
//! Severity: PUSH_GATE (warn on commit, warn on build, error on push).

use crate::changelist_helpers::{self, ClKind, ClStatus, ParsedChangelist};
use crate::{Lint, LintContext, LintError, WorkspaceLint, type_scanner};

const LINT_NAME: &str = "deprecation-comparison";

pub struct DeprecationComparison;

impl Lint for DeprecationComparison {
    fn default_severity(&self) -> crate::Severity {
        crate::Severity::PUSH_GATE
    }

    fn name(&self) -> &'static str {
        LINT_NAME
    }

    fn source_only(&self) -> bool {
        false
    }
}

impl WorkspaceLint for DeprecationComparison {
    fn check_all(&self, crates: &[(&str, &LintContext)]) -> Vec<LintError> {
        let Some((_, first)) = crates.first() else {
            return Vec::new();
        };
        let view = first.view();
        let workspace_root = first.workspace_root();

        let design_rounds = workspace_root.join("design_rounds");
        let all_cls = changelist_helpers::find_changelists(view, &design_rounds);

        if !all_cls
            .iter()
            .any(|cl| cl.name().status().is_deprecated())
        {
            return Vec::new();
        }

        // Collect SHAME.md.tmpl contents from every crate so the escape
        // hatch is uniform: a sufficient SHAME entry keyed by either the
        // active CL filename (`## 202604191900_changelist.doc.lock.md`)
        // or the generic header `## deprecation-comparison` waives the
        // error for the CL in question.
        let shame_blobs: Vec<&str> = crates
            .iter()
            .filter_map(|(_, ctx)| ctx.shame_doc())
            .collect();

        let mut errors = Vec::new();

        for kind in [ClKind::Doc, ClKind::Src] {
            // The live changelist of the kind answers; no live changelist, no violation.
            let Some(live) = live_of_kind(&all_cls, kind) else {
                continue;
            };

            // SHAME check: keyed by the live CL filename.
            let live_filename = live.name().file_name();
            if shame_entry_with_min_words(&shame_blobs, &live_filename, 50) {
                continue;
            }

            let Some(live_content) = view.text(design_rounds.join(&live_filename)) else {
                continue;
            };
            // The texts of the deprecated changelists of the kind, in the order of their numbers.
            let texts: Vec<(String, &str)> =
                changelist_helpers::deprecated_in_order(&all_cls, kind)
                    .into_iter()
                    .filter_map(|cl| {
                        let filename = cl.name().file_name();
                        let text = view.text(design_rounds.join(&filename))?;
                        Some((filename, text))
                    })
                    .collect();
            let ordered: Vec<(&str, &str)> = texts
                .iter()
                .map(|(name, text)| (name.as_str(), *text))
                .collect();

            errors.extend(errors_of_kind(kind, &ordered, &live_filename, live_content));
        }

        errors
    }
}

/// The live changelist of a kind: the active one, or else the locked one.
pub(crate) fn live_of_kind(cls: &[ParsedChangelist], kind: ClKind) -> Option<&ParsedChangelist> {
    let of_status = |status: ClStatus| {
        cls.iter()
            .find(|cl| cl.name().kind() == kind && cl.name().status() == status)
    };
    of_status(ClStatus::Active).or_else(|| of_status(ClStatus::Locked))
}

/// The deprecated changelists of `kind` that no later one answered, given as `(file name, text)` in
/// the order of their numbers and then their ids. One is answered once a changelist of its kind
/// after it holds a comparison section passing the comparison check against it, and one that says
/// nothing but a bare title owes nothing and answers nothing. Only frozen texts are read, so an
/// answer, once given, holds.
pub(crate) fn unanswered<'a>(
    kind: ClKind,
    ordered: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    ordered
        .iter()
        .enumerate()
        .filter(|(_, (_, text))| owes_a_comparison(text))
        .filter(|(i, (name, text))| {
            !ordered[i + 1 ..].iter().any(|(later_name, later_text)| {
                check_comparison(name, text, later_name, later_text, kind).is_empty()
            })
        })
        .map(|(_, pair)| *pair)
        .collect()
}

/// What the live changelist of `kind` is refused for: its one comparison section must answer every
/// deprecated changelist of the kind that no later one answered.
pub(crate) fn errors_of_kind(
    kind: ClKind,
    ordered: &[(&str, &str)],
    live_filename: &str,
    live_content: &str,
) -> Vec<LintError> {
    let owed = unanswered(kind, ordered);
    if owed.len() > 1 && find_comparison_section(live_content).is_none() {
        let kind_label = if kind == ClKind::Doc { "doc" } else { "src" };
        let names: Vec<String> = owed.iter().map(|(name, _)| format!("`{name}`")).collect();
        return vec![LintError::push_error(
            "workspace".to_string(),
            0,
            LINT_NAME,
            format!(
                "{kind_label} changelist `{live_filename}` replaces deprecated {} but is missing a \
                 `## Comparison to deprecated changelist` section. One section answers every one of them.",
                names.join(", "),
            ),
        )];
    }
    owed.iter()
        .flat_map(|(name, text)| check_comparison(name, text, live_filename, live_content, kind))
        .collect()
}

/// True if any of the SHAME blobs contains a `## <key>` entry with at
/// least `min_words` of body text after the header and before the next
/// `## ` header. Matches the SHAME format used by `undocumented_type` and
/// `design_doc_source_mismatch`.
fn shame_entry_with_min_words(shame_blobs: &[&str], key: &str, min_words: usize) -> bool {
    let header = format!("## {key}");
    for blob in shame_blobs {
        if let Some(start) = blob.find(&header) {
            let after = &blob[start + header.len() ..];
            let end = after.find("\n## ").unwrap_or(after.len());
            let body = after[.. end].trim();
            if body.split_whitespace().count() >= min_words {
                return true;
            }
        }
    }
    false
}

/// Check that the active CL has a proper comparison section for the deprecated CL.
pub(crate) fn check_comparison(
    dep_filename: &str,
    dep_content: &str,
    active_filename: &str,
    active_content: &str,
    kind: ClKind,
) -> Vec<LintError> {
    let mut errors = Vec::new();
    let kind_label = match kind {
        ClKind::Doc => "doc",
        ClKind::Src => "src",
    };

    // 1. Check for comparison section header (case-insensitive)
    let comparison_section = find_comparison_section(active_content);
    if comparison_section.is_none() {
        errors.push(LintError::push_error(
            "workspace".to_string(),
            0,
            LINT_NAME,
            format!(
                "{kind_label} changelist `{active_filename}` replaces deprecated \
                 `{dep_filename}` but is missing a `## Comparison to deprecated changelist` \
                 section. Add this section to explain what changed from the deprecated version.",
            ),
        ));
        return errors;
    }

    let comparison_text = comparison_section.unwrap();

    // 2. Check that each ## header from deprecated CL has a matching ### subheader
    let dep_headers = extract_h2_headers(dep_content);
    let comparison_subheaders = extract_h3_headers_lowercase(&comparison_text);

    for header in &dep_headers {
        let header_lower = header.to_lowercase();
        if !comparison_subheaders.iter().any(|h| h == &header_lower) {
            errors.push(LintError::push_error(
                "workspace".to_string(),
                0,
                LINT_NAME,
                format!(
                    "{kind_label} changelist `{active_filename}`: comparison section \
                     is missing a `### {header}` subheader corresponding to `## {header}` \
                     in deprecated `{dep_filename}`.",
                ),
            ));
        }
    }

    // 3. Check that all backtick-wrapped type names from deprecated CL appear
    //    in the comparison section
    let dep_names = type_scanner::extract_backtick_names(dep_content);
    for name in &dep_names {
        if !comparison_text.contains(name) {
            errors.push(LintError::push_error(
                "workspace".to_string(),
                0,
                LINT_NAME,
                format!(
                    "{kind_label} changelist `{active_filename}`: comparison section \
                     does not mention `{name}` which appears in deprecated `{dep_filename}`. \
                     Address all types/traits/macros from the deprecated changelist.",
                ),
            ));
        }
    }

    errors
}

/// Find the comparison section and return its full text (from the header to the
/// next `##` header or end of file).
fn find_comparison_section(content: &str) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    let mut start = None;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ")
            && trimmed[3 ..]
                .trim()
                .to_lowercase()
                .starts_with("comparison to deprecated changelist")
        {
            start = Some(i);
            break;
        }
    }

    let start = start?;

    // Find the end: next ## header or end of file
    let mut end = lines.len();
    for i in (start + 1) .. lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.starts_with("## ") && !trimmed.starts_with("### ") {
            end = i;
            break;
        }
    }

    Some(lines[start .. end].join("\n"))
}

/// Extract all `## Header` text from markdown (the header titles, not the `##` prefix).
pub(crate) fn extract_h2_headers(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("## ") && !trimmed.starts_with("### ") {
                Some(trimmed[3 ..].trim().to_string())
            } else {
                None
            }
        })
        .collect()
}

/// Extract all `### Header` titles from text, lowercased for comparison.
fn extract_h3_headers_lowercase(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("### ") {
                Some(trimmed[4 ..].trim().to_lowercase())
            } else {
                None
            }
        })
        .collect()
}

/// Whether the changelist that replaces a deprecated one owes the comparison section.
///
/// A deprecated changelist holding nothing but a bare title was a stub retired beside a changelist
/// that was already the round's record, so it was replaced by nothing and has no headers or names to
/// compare. That holds whatever the status of the changelist beside it, which `unlock` can withdraw.
pub(crate) fn owes_a_comparison(deprecated_text: &str) -> bool {
    !crate::changelist_seal::is_bare_title(deprecated_text)
}

#[cfg(test)]
#[path = "deprecation_comparison_check_tests.rs"]
mod check_tests;

#[cfg(test)]
#[path = "deprecation_comparison_tests.rs"]
mod answered_tests;
