//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

#[path = "validate_provenance.rs"]
mod provenance;
pub use provenance::validate_provenance;

/// One registry validation finding.
#[derive(Debug, Clone)]
pub struct RegistryFinding {
    /// Which check produced it, so severity can be configured per kind rather
    /// than for the registry as a whole.
    pub kind:    &'static str,
    pub message: String,
    /// Where to print it from: the file the finding is about, when it has one. Says nothing about
    /// whether the finding gates; `gate` does.
    pub source:  Option<PathBuf>,
    /// The line of `source` the finding is about: set for a finding about a row or a source of the
    /// registry, from its place; none for one about a whole file, such as a template.
    pub line:    Option<u32>,
    /// Which runs the finding blocks, set where the finding is made.
    pub gate:    GateScope,
}

/// Which runs a registry finding blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateScope {
    /// Every run blocks on it. The default for anything about the registry itself: duplicate
    /// identifiers, cycles, provenance, declarations, values.
    Always,
    /// A reference to a row. Only a run whose changed files include this one (the file that holds
    /// the reference) blocks; any other run reports it as a warning, so a row can be retired
    /// before every citation of it is gone, and the error arrives with the next change to the
    /// citing file.
    WhenChanged(PathBuf),
}

/// The finding kinds this validation produces, for per-kind severity config.
///
/// Every check of a row is the reader's, typed in one place: what a declaration, a source, a row
/// and the whole set are refused for. Beside those, the checks of what rows say about the world
/// outside them: a citation into a file, a reference to a row, a cycle of references.
///
/// NOTE: the per-finding severity map (`table.findings`) is a real, working mechanism elsewhere:
/// ordinary lints registered with `mockspace_lint_rules::run_lint` consult it already. No registry
/// check is dispatched that way: the engine calls `check` and prints its findings directly.
/// `unknown-config-key` is the one exception (severity is read at that call site under the lint
/// name `registry-config-keys`).
pub const FINDING_KINDS: &[&str] = &[
    "reference-cycle",
    "malformed-provenance",
    "unknown-provenance-root",
    "unresolvable-provenance",
    "ambiguous-provenance",
    "needless-extension",
    "unresolvable-heading",
    "fragile-line-citation",
    "malformed-row-reference",
    "unknown-row-reference",
    // Refused by the read of a declaration layer and the checks of the folded kinds.
    "unread-declaration",
    "unknown-config-key",
    "duplicate-namespace-key",
    "misplaced-field-bound",
    "unfit-field-value",
    "unknown-field-type",
    "field-without-type",
    "reserved-field",
    "unfit-path-field",
    "unfit-named-field",
    "malformed-namespace-key",
    "namespace-root-collision",
    "namespace-reserved-name",
    "namespace-shadows-type",
    "row-reference-to-a-value-namespace",
    // Refused by a carrier, or by the registry as it types a row.
    "unreadable-source",
    "not-rows",
    "undeclared-kind",
    "missing-id",
    "malformed-key",
    "undeclared-field",
    "duplicate-field",
    "wrong-type",
    "missing-field",
    "value-not-in-set",
    "value-out-of-bounds",
    "malformed-expression",
    "folded-field-written",
    // Refused by the rules over the whole set.
    "duplicate-id",
    "id-is-a-branch",
    "unfoldable-id",
    // Refused by the resolver, of the spaces a registry read and of a row's answers.
    "unnamed-space",
    "space-named-like-a-kind",
    "space-named-like-a-root",
    "space-named-twice",
    "answer-of-wrong-type",
    "unresolved-expression",
    "expression-cycle",
];

/// Keys a `[ref.roots.<name>]` table may carry. Mirrors `RawRefRoot`.
///
/// Checked because a
/// root-level key written one line too far down the file lands inside whichever
/// table precedes it. `canon_paths` went in under a `[ref.roots.*]` table, was
/// read as a key of that root, and was discarded without a word, so the feature
/// it configures stayed off while the config plainly said otherwise. That cost
/// a debugging cycle to find and would have cost more had the feature been one
/// whose absence is quiet.
pub const REF_ROOT_KEYS: &[&str] = &["path", "frozen", "links", "label", "internal"];

/// Keys `[registry]` may carry. Mirrors `RegistryDecl`.
const REGISTRY_KEYS: &[&str] = &["namespace", "store", "resolve"];

/// Report keys of the tables the registry reads that deserialize into nothing: in `[ref]`, in
/// `[ref.roots.*]` and in `[registry]`. The keys of a namespace declaration are reported by the
/// read of its layer, as `unknown-config-key` too. The keys of the document
/// root are whoever owns the rest of the config's to hold: this crate reads `registry` and `ref`
/// there and passes over every other.
///
/// The registry's row data is covered by generated schemas run through a TOML
/// validator, which is why this file deliberately does not re-check what a schema
/// can express. **The config file is not covered by any of that.** `serde` does
/// not deny unknown fields here, so a key that mockspace does not implement, or a
/// key with a typo in it, is read and discarded in silence.
///
/// That is not hypothetical. The largest registry in the workspace declares
/// `prefix` on twelve of its fifteen namespaces. Mockspace has no such field, so
/// all twelve are discarded, and the rows in those namespaces carry plain slugs
/// with no prefix in them: the declaration does nothing and its author cannot
/// tell. Whether `prefix` should exist is a separate question this does not
/// answer. What it ends is the silence.
pub fn config_unknown_keys(config_text: &str) -> Vec<RegistryFinding> {
    let mut out = Vec::new();
    let Ok(doc) = config_text.parse::<toml_edit::DocumentMut>() else {
        return out; // a config that does not parse is somebody else's error
    };

    // `[ref]` itself. `roots` is the only thing it carries, so anything else
    // here is a key that read as configuration and was not.
    if let Some(refs) = doc.get("ref").and_then(|i| i.as_table_like()) {
        for (k, _) in refs.iter() {
            if k != "roots" {
                out.push(RegistryFinding {
                    kind:    "unknown-config-key",
                    message: format!(
                        "[ref] declares `{k}`, which mockspace does not read there. It is \
                         discarded silently; the only key `[ref]` carries is `roots`."
                    ),
                    source:  None,
                    line:    None,
                    gate:    GateScope::Always,
                });
            }
        }
    }

    // `[ref.roots.<name>]`, because a stray key lands here by accident rather
    // than by being written here on purpose: TOML gives a bare key to whichever
    // table header precedes it, and these tables sit near the top of a config
    // where root-level keys are also written.
    //
    // NOTE: `as_table_like` rather than `as_table` throughout. A root written
    // inline, `seed = { path = "p" }`, is the same configuration and the first
    // version skipped it in silence, which is the silence this exists to end.
    if let Some(roots) = doc
        .get("ref")
        .and_then(|i| i.as_table_like())
        .and_then(|t| t.get("roots"))
        .and_then(|i| i.as_table_like())
    {
        for (name, item) in roots.iter() {
            let Some(table) = item.as_table_like() else {
                continue;
            };
            for (k, _) in table.iter() {
                if !REF_ROOT_KEYS.contains(&k) {
                    out.push(RegistryFinding {
                        kind:    "unknown-config-key",
                        message: format!(
                            "[ref.roots.{name}] declares `{k}`, which mockspace does not read \
                             there. It is discarded silently. A bare key belongs to whichever \
                             table header precedes it, so a root-level setting written below one \
                             of these lands here and has no effect at all."
                        ),
                        source:  None,
                        line:    None,
                        gate:    GateScope::Always,
                    });
                }
            }
        }
    }

    let Some(reg) = doc.get("registry").and_then(|i| i.as_table()) else {
        return out;
    };
    // `[registry]` itself, which carries the namespaces and the stores and nothing else. A
    // misspelt `[[registry.namspace]]` lands here, and reads as a project with one namespace fewer.
    for (k, _) in reg.iter() {
        if !REGISTRY_KEYS.contains(&k) {
            out.push(RegistryFinding {
                kind:    "unknown-config-key",
                message: format!(
                    "[registry] declares `{k}`, which mockspace does not read there. It is discarded \
                     silently; `[registry]` carries `namespace`, `store` and `resolve`."
                ),
                source:  None,
                line:    None,
                gate:    GateScope::Always,
            });
        }
    }
    // `[registry.resolve]`, whose keys are the ones `ResolveDecl` takes, read from its derive.
    if let Some(resolve) = reg.get("resolve").and_then(|i| i.as_table_like()) {
        let known = crate::typed::fields_of::<crate::resolver::ResolveDecl>();
        for (k, _) in resolve.iter() {
            if !known.contains(&k) {
                out.push(RegistryFinding {
                    kind:    "unknown-config-key",
                    message: format!(
                        "[registry.resolve] declares `{k}`, which mockspace does not read there. It is \
                         discarded silently; `[registry.resolve]` carries {}.",
                        known
                            .iter()
                            .map(|k| format!("`{k}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    source:  None,
                    line:    None,
                    gate:    GateScope::Always,
                });
            }
        }
    }
    // A key of `[[registry.store]]` that is not read refuses the config as it parses (the one
    // declaration is `deny_unknown_fields`), so there is nothing to report here. A key of
    // `[[registry.namespace]]` is reported by the read of the declaration layer it sits in.
    out
}

/// What the registry refused of its sources, its rows and the whole set, as the findings of
/// their kinds. The refusals of the declarations are the kinds table's, reported by [`crate::check`].
pub fn validate(reg: &Registry<Closed>) -> Vec<RegistryFinding> {
    reg.refusals()
        .iter()
        .map(crate::check::finding_of)
        .collect()
}

/// Placeholder-shaped tokens still present in a generated document.
///
/// A safety net rather than a check of any one code path. Documents are
/// generated by several paths (the design document, the per-crate documents,
/// the root passthroughs, the registry tables), and each resolves references
/// itself. Two of them silently did not, so every reference in them rendered
/// literally and nothing said so, because the dangling-reference check runs
/// over what was offered to the resolver and these were never offered.
///
/// Scanning the output instead of the paths means a path added later cannot
/// reintroduce the failure quietly: whatever writes the document, an
/// unresolved token in it is reported.
///
/// Fenced blocks are skipped, matching resolution: a document explaining the
/// syntax shows it, and that is not a defect.
pub fn unresolved_in_generated(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fences = mockspace_refnames::Fences::new();
    for line in text.lines() {
        if !fences.prose(line) {
            continue;
        }
        for (raw, _) in crate::placeholder_exprs(line) {
            out.push(raw);
        }
    }
    out
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;
