//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! How a run reports the findings of the registry: what it prints, what it counts, and the scan of
//! a generation run for a reference that stayed literal.
//!
//! Every finding blocks every run. A reference to a row that answers nothing, a row citing a row
//! that is gone, a template or a document citing one, is an error on the commit gate, the push gate
//! and a plain run alike, wherever it is written, so a row cannot be deleted or renamed while
//! anything still cites it. The only finding that is ever printed as a warning is a key of the
//! config that nothing reads, at the level the config's own lint setting gives it.

use std::path::Path;

use crate::registry::RegistryFinding;

/// What a printed finding is labelled: every finding of the registry is an error, and the one
/// warning is a key of the config that nothing reads, at the level its lint setting gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Label {
    Error,
    Warning,
}

/// Prints each finding as an error and returns how many there were.
pub(crate) fn report(findings: impl IntoIterator<Item = RegistryFinding>) -> usize {
    let mut errors = 0;
    for f in findings {
        errors += 1;
        eprintln!("{}", printed(&f, Label::Error));
    }
    errors
}

/// The one printed line of a finding: `  ERROR [kind] file:line: message`, or `warning` for one
/// that does not block, with ` file` where it has no line and no place where it has no file.
pub(crate) fn printed(f: &RegistryFinding, level: Label) -> String {
    let label = match level {
        Label::Error => "ERROR",
        Label::Warning => "warning",
    };
    let at = match (&f.source, f.line) {
        (Some(file), Some(line)) => format!(" {}:{line}", file.display()),
        (Some(file), None) => format!(" {}", file.display()),
        (None, _) => String::new(),
    };
    format!("  {label} [{}]{at}: {}", f.kind, f.message)
}

/// The finding for the references of one generated document that were rendered literally, `found`
/// as the generation's scan gives them, braces included, and `template` the document's template
/// where it has one.
///
/// A reference to a row under the standard is not reported here: its source is read on every run
/// through the resolver (`reference_files`), and the same fault would be said twice. What this
/// reports is what that reading does not take: a crate, an undeclared root, a reference in the
/// spelling before the standard, which the reference migration rewrites, and any other text the
/// standard refuses. It is a defect of the document itself and blocks every run. A group holding a
/// text the standard refuses says how a repository in the older spelling is migrated.
pub(crate) fn dangling(
    file: &str,
    found: &[&str],
    template: Option<&Path>,
    roots: &std::collections::BTreeMap<String, String>,
) -> Vec<RegistryFinding> {
    let inner = |e: &str| {
        e.trim_matches(|c: char| c == '{' || c == '}')
            .trim()
            .to_owned()
    };
    let unread: Vec<&str> = found
        .iter()
        .copied()
        .filter(|e| !crate::registry::names_a_row(&inner(e), roots))
        .collect();
    if unread.is_empty() {
        return Vec::new();
    }
    let mut shown = unread.clone();
    shown.sort_unstable();
    shown.dedup();
    shown.truncate(4);
    let refused = unread.iter().any(|e| {
        crate::registry::placeholder_exprs(e)
            .iter()
            .any(|(_, inner)| {
                matches!(
                    crate::registry::FileRef::read(inner),
                    Err(crate::registry::NotAReference::Syntax(_))
                ) && crate::registry::names(inner).is_err()
            })
    });
    let hint = if refused {
        format!(
            " Some are not references under the letkajenkka standard; `cargo mock migrate {}` rewrites a \
             repository written in the spelling before it.",
            crate::registry::MIGRATION
        )
    } else {
        String::new()
    };
    vec![RegistryFinding {
        kind:    "dangling-reference",
        message: format!(
            "{file}: {} reference(s) resolved to nothing and were rendered literally ({}). A reference \
             that resolves to nothing is worse than prose, because it looks checked.{hint}",
            unread.len(),
            shown.join(", ")
        ),
        source:  template.map(Path::to_path_buf),
        line:    None,
    }]
}
