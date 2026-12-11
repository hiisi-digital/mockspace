//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Cross-crate lint: every source type must appear in its own crate's design documents.
//!
//! For each crate, the type names written in its `README.md.tmpl`, `DESIGN.md.tmpl` and
//! `DEEPDIVE_*.md.tmpl`, taken as one set, must hold every struct, enum and trait its source
//! defines. A name in another crate's documents does not count, nor one in `SHAME.md.tmpl`.
//! Only structs, enums and traits are read: a function, a constant, a macro or a method left
//! standing is refused by nothing, and a type named in another document of the same crate passes.
//! Only the crate's root source file, `src/lib.rs`, is read: a type defined in any other module
//! file of the crate is not seen, whatever the documents name, and a crate with no `src/lib.rs`
//! has nothing read.
//!
//! Types not found in the set block build and push. On commit, they warn
//! prominently but do not block (to allow local iteration).
//!
//! If the crate has a SHAME.md.tmpl entry for the type (50+ word explanation),
//! the severity is downgraded to advisory (warn everywhere, never blocks).
//!
//! Severity: BUILD_GATE (commit=warn, build=error, push=error) by default.
//! ADVISORY (commit=warn, build=warn, push=warn) with sufficient SHAME entry.
//!
//! Exempt: proc-macro crates (their types are parse-time internals),
//! types inside `macro_rules!` bodies.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::{Lint, LintContext, LintError, WorkspaceLint};

const LINT_NAME: &str = "undocumented-type";

pub struct UndocumentedType;

impl Lint for UndocumentedType {
    fn default_severity(&self) -> crate::Severity {
        crate::Severity::BUILD_GATE
    }

    fn name(&self) -> &'static str {
        LINT_NAME
    }

    fn source_only(&self) -> bool {
        false
    }
}

impl WorkspaceLint for UndocumentedType {
    fn check_all(&self, crates: &[(&str, &LintContext)]) -> Vec<LintError> {
        let mut errors = Vec::new();
        for &(crate_name, ctx) in crates {
            // The crate's own design documents, as one set: a type is documented where its own
            // crate's `README.md.tmpl`, `DESIGN.md.tmpl` or a `DEEPDIVE_*.md.tmpl` names it. A
            // name in another crate's documents, or only in `SHAME.md.tmpl`, documents nothing.
            let mut documented_types: HashSet<String> = HashSet::new();
            for doc in ctx.doc_templates() {
                collect_type_names_from_docs(doc, &mut documented_types);
            }

            // Skip proc-macro crate source unless the project opted into
            // linting proc-macro source (mockspace.toml
            // `lint_proc_macro_source = true`).
            if ctx.should_skip_proc_macro_source_lint() {
                continue;
            }

            let source_types = collect_source_type_defs(ctx);
            for (type_name, line) in source_types {
                if documented_types.contains(&type_name) {
                    continue;
                }

                // Check SHAME.md.tmpl for an entry.
                if let Some(shame) = ctx.shame_doc()
                    && let Some(explanation) = find_shame_entry(shame, &type_name)
                {
                    let word_count = explanation.split_whitespace().count();
                    if word_count >= 50 {
                        errors.push(LintError::warning(
                            crate_name.to_string(),
                            line,
                            LINT_NAME,
                            format!(
                                "`{type_name}` is in SHAME.md.tmpl ({word_count} words): \
                                     add it to a design doc via a design round to resolve",
                            ),
                        ));
                        continue;
                    } else {
                        errors.push(LintError::build_error(
                                crate_name.to_string(),
                                line,
                                LINT_NAME,
                                format!(
                                    "`{type_name}` SHAME.md.tmpl entry too short ({word_count}/50 words): \
                                     explain why it exists and how it will be documented. \
                                     BLOCKS BUILD AND PUSH until fixed.",
                                ),
                            ));
                        continue;
                    }
                }

                errors.push(LintError::build_error(
                    crate_name.to_string(),
                    line,
                    LINT_NAME,
                    format!(
                        "`{type_name}` not mentioned in this crate's design docs. \
                         BLOCKS BUILD AND PUSH. Fix: add to DESIGN.md.tmpl via a design round, \
                         or create a SHAME.md.tmpl entry (50+ words) to unblock temporarily.",
                    ),
                ));
            }
        }

        errors
    }
}

/// Collect identifiers from doc content that could name a type.
///
/// The set is used for inclusion checks, so it has to be a superset of what
/// `collect_source_type_defs` can produce. Anything the source side collects
/// and this side cannot is a type with no way to be documented, and the lint
/// blocks a build that has no fix available.
fn collect_type_names_from_docs(content: &str, out: &mut HashSet<String>) {
    for word in content.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if is_type_name(word) {
            out.insert(word.to_string());
        }
    }
}

/// A type name: starts with an uppercase letter. That is the whole test.
///
/// It used to demand two characters and at least one lowercase letter, to keep
/// `ALL_CAPS` constants out. The source side has no such filter, so a marker
/// named `S` and a carrier named `C8` were collected from the tree and could
/// never be collected from a document: writing them into the design changed
/// nothing and the build stayed blocked with no remedy. A constant named in
/// prose now vouches for a type of the same spelling, which costs one missed
/// report on a name that reads as a constant anyway.
fn is_type_name(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
}

/// Collect all struct/enum/trait definitions from a crate's source.
// FIXME: walks the root tree only, so an undocumented pub item in a module
// file is never seen; the lint whose whole subject is public items still
// misses most of them in a multi-file crate. tracked: #33
fn collect_source_type_defs(ctx: &LintContext) -> Vec<(String, usize)> {
    let mut defs = Vec::new();
    let root = ctx.tree().root_node();
    collect_defs(root, ctx.source(), &mut defs);
    defs
}

fn collect_defs(node: Node, source: &str, out: &mut Vec<(String, usize)>) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        // Skip macro_definition bodies.
        if child.kind() == "macro_definition" {
            continue;
        }

        // Skip test modules. A fixture declared to exercise a trait is not
        // public surface: it has no consumer, and demanding it appear in a
        // design document would put test scaffolding in the shipping
        // contract.
        if crate::is_cfg_test_mod(child, source) {
            continue;
        }

        match child.kind() {
            "struct_item" | "enum_item" | "trait_item" => {
                if let Some(name_node) = child.child_by_field_name("name") {
                    let name = source[name_node.byte_range()].to_string();
                    let line = child.start_position().row + 1;

                    // Check for lint:allow suppression.
                    let line_text = source.lines().nth(child.start_position().row).unwrap_or("");
                    if !crate::line_lint_allowed(line_text, "undocumented_type") {
                        out.push((name, line));
                    }
                }
            },
            _ => {},
        }

        if child.named_child_count() > 0 {
            collect_defs(child, source, out);
        }
    }
}

/// Find a SHAME.md.tmpl entry for a type and return its explanation text.
///
/// Expected format:
/// ```markdown
/// ## TypeName
///
/// Explanation paragraph (50+ words)...
/// ```
///
/// The heading is the whole of a line: `## <type>` and nothing after it. A longer name that begins
/// with the type's, and a deeper heading (`### <type>`) that holds `## <type>` inside it, are not
/// the entry. It runs to the next heading of the entry's level or above, or to the end of file.
fn find_shame_entry<'a>(shame_content: &'a str, type_name: &str) -> Option<&'a str> {
    let header = format!("## {type_name}");
    let mut offset = 0;
    let mut from = None;
    for line in shame_content.split_inclusive('\n') {
        let at = offset;
        offset += line.len();
        let line = line.trim_end();
        match from {
            None if line == header => from = Some(offset),
            Some(start) if line.starts_with("## ") || line.starts_with("# ") => {
                return non_empty(&shame_content[start .. at]);
            },
            _ => {},
        }
    }
    from.and_then(|start| non_empty(&shame_content[start ..]))
}

fn non_empty(entry: &str) -> Option<&str> {
    let entry = entry.trim();
    if entry.is_empty() { None } else { Some(entry) }
}

#[cfg(test)]
mod cfg_test_module_tests {
    use super::*;
    use crate::testkit::LintFixture;

    /// Build a context whose tree is parsed from the source under test.
    /// `file_size`'s helper parses an empty string, which is fine for a lint
    /// that only counts lines and useless for one that walks the AST.
    fn ctx_for(source: &'static str, design: &'static str) -> LintContext<'static> {
        Box::leak(Box::new(LintFixture::new(source).with_design_doc(design))).ctx()
    }

    fn reported(source: &'static str, design: &'static str) -> Vec<String> {
        let ctx = ctx_for(source, design);
        UndocumentedType
            .check_all(&[("test-crate", &ctx)])
            .into_iter()
            .map(|e| e.message)
            .collect()
    }

    #[test]
    fn a_fixture_inside_a_test_module_is_not_public_surface() {
        // The case that produced this: two structs implementing a trait so the type-level
        // list could be exercised. Neither has a consumer, and the only ways to
        // satisfy the lint were to put test scaffolding in a design document or
        // to write a SHAME entry for it.
        let reports = reported(
            "#[cfg(test)]\nmod tests {\n    struct Fixture;\n    enum Shape { A }\n}\n",
            "# test-crate\n\nNothing documented here.\n",
        );
        assert!(
            reports.is_empty(),
            "test fixtures were reported as undocumented public types: {reports:?}"
        );
    }

    #[test]
    fn an_undocumented_type_outside_a_test_module_is_still_reported() {
        // The control. Without it, a lint that reported nothing at all would
        // satisfy the test above.
        let reports = reported(
            "pub struct Real;\n",
            "# test-crate\n\nNothing documented here.\n",
        );
        assert!(
            reports.iter().any(|m| m.contains("Real")),
            "the lint stopped reporting real undocumented types: {reports:?}"
        );
    }

    #[test]
    fn a_module_that_is_not_test_only_is_still_walked() {
        // `not(test)` reads as a test module to a substring search, which would
        // hide every type in an ordinary module behind it.
        let reports = reported(
            "#[cfg(not(test))]\nmod real {\n    pub struct Hidden;\n}\n",
            "# test-crate\n\nNothing documented here.\n",
        );
        assert!(
            reports.iter().any(|m| m.contains("Hidden")),
            "a `cfg(not(test))` module was skipped as if it were a test module: {reports:?}"
        );
    }

    #[test]
    fn a_documented_type_is_not_reported() {
        let reports = reported("pub struct Real;\n", "# test-crate\n\nThe `Real` type.\n");
        assert!(
            reports.is_empty(),
            "a documented type was reported: {reports:?}"
        );
    }

    #[test]
    fn a_type_name_with_no_lowercase_letter_can_be_documented() {
        // `C8` is collected from source and could never be collected from a
        // doc, so the lint had no satisfiable fix: documenting it changed
        // nothing and the build stayed blocked.
        let reports = reported("pub struct C8;\n", "# test-crate\n\nThe `C8` carrier.\n");
        assert!(
            reports.is_empty(),
            "a documented type with no lowercase letter was still reported: {reports:?}"
        );
    }

    #[test]
    fn a_single_letter_type_name_can_be_documented() {
        // The length floor is the same defect on a different axis. A strategy
        // marker named `S` is a real shape and had no way to be documented.
        let reports = reported("pub struct S;\n", "# test-crate\n\nThe `S` marker.\n");
        assert!(
            reports.is_empty(),
            "a documented single-letter type was still reported: {reports:?}"
        );
    }

    #[test]
    fn an_undocumented_type_with_no_lowercase_letter_is_still_reported() {
        // The control for the two above. Widening the doc side until nothing
        // is ever reported would pass both of them.
        let reports = reported("pub struct C8;\n", "# test-crate\n\nNothing here.\n");
        assert!(
            reports.iter().any(|m| m.contains("C8")),
            "an undocumented `C8` went unreported: {reports:?}"
        );
    }

    #[test]
    fn an_undocumented_single_letter_type_is_still_reported() {
        let reports = reported("pub struct S;\n", "# test-crate\n\nNothing here.\n");
        assert!(
            reports.iter().any(|m| m.contains('S')),
            "an undocumented `S` went unreported: {reports:?}"
        );
    }

    /// The findings over several crates, each `(name, source, documents)` with its documents
    /// `(file, text)`, as `(crate, message, severity)`.
    fn across(crates: &[(&str, &str, &[(&str, &str)])]) -> Vec<(String, String, crate::Severity)> {
        let ctxs: Vec<(&str, LintContext<'static>)> = crates
            .iter()
            .map(|&(name, source, docs)| {
                let mut fixture = LintFixture::new(source);
                for &(file, text) in docs {
                    fixture = fixture.with_doc(file, text);
                }
                (name, Box::leak(Box::new(fixture)).ctx())
            })
            .collect();
        let refs: Vec<(&str, &LintContext)> = ctxs.iter().map(|(n, c)| (*n, c)).collect();
        UndocumentedType
            .check_all(&refs)
            .into_iter()
            .map(|e| (e.crate_name, e.message, e.severity))
            .collect()
    }

    #[test]
    fn a_type_named_only_in_another_crates_design_is_reported() {
        let found = across(&[
            ("a", "pub struct Shared;\n", &[(
                "DESIGN.md.tmpl",
                "# a\n\nNothing here.\n",
            )]),
            ("b", "pub struct Other;\n", &[(
                "DESIGN.md.tmpl",
                "# b\n\n`Other` and `Shared`.\n",
            )]),
        ]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, "a");
        assert!(found[0].1.contains("Shared"), "{found:?}");
        assert_eq!(found[0].2, crate::Severity::BUILD_GATE);
    }

    #[test]
    fn a_type_named_in_its_own_crates_design_passes() {
        // Each of the three documents names one type, and the three are one set; the other
        // crate's document naming the same words is no part of it.
        let found = across(&[
            (
                "a",
                "pub struct InReadme;\npub enum InDesign { A }\npub trait InDeepdive {}\n",
                &[
                    ("README.md.tmpl", "`InReadme`\n"),
                    ("DESIGN.md.tmpl", "`InDesign`\n"),
                    ("DEEPDIVE_x.md.tmpl", "`InDeepdive`\n"),
                ],
            ),
            ("b", "pub struct B;\n", &[("DESIGN.md.tmpl", "`B`\n")]),
        ]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_type_a_correction_gave_up_and_left_standing_is_reported() {
        // The design was rewritten without `Old` and the source was not: nothing reads the
        // history, and the type names no document of its crate, though another crate's document
        // still does.
        let found = across(&[
            ("a", "pub struct Old;\npub struct Kept;\n", &[(
                "DESIGN.md.tmpl",
                "# a\n\nThe corrected design holds `Kept`.\n",
            )]),
            ("b", "pub struct B;\n", &[(
                "DESIGN.md.tmpl",
                "`B`, built on the old `Old`.\n",
            )]),
        ]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, "a");
        assert!(found[0].1.contains("Old"), "{found:?}");
        // What it does not hold: a type taken out of one document and still named in another
        // document of the same crate passes, and a function left standing is read by nothing.
        let found = across(&[("a", "pub struct Old;\npub fn old_fn() {}\n", &[
            ("DESIGN.md.tmpl", "# a\n\nThe corrected design.\n"),
            ("DEEPDIVE_history.md.tmpl", "How `Old` came to be.\n"),
        ])]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_shame_entry_makes_the_finding_advisory() {
        let long = "It stays until the next round names it again, because the two crates that \
                    build on it still read it and moving them takes a round of its own, which \
                    is planned for after the present one lands, and until then the type is \
                    kept exactly as it is and nothing new is built on top of it.";
        assert!(long.split_whitespace().count() >= 50);
        let shame: &'static str =
            Box::leak(format!("# shame\n\n## Old\n\n{long}\n").into_boxed_str());
        let found = across(&[("a", "pub struct Old;\n", &[
            ("DESIGN.md.tmpl", "# a\n\nNothing.\n"),
            ("SHAME.md.tmpl", shame),
        ])]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].2, crate::Severity::ADVISORY);
        // A short entry does not: the type is not documented by being named in SHAME.
        let found = across(&[("a", "pub struct Old;\n", &[
            ("DESIGN.md.tmpl", "# a\n\nNothing.\n"),
            ("SHAME.md.tmpl", "# shame\n\n## Old\n\nToo short.\n"),
        ])]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].2, crate::Severity::BUILD_GATE);
        assert!(found[0].1.contains("too short"), "{found:?}");
    }

    /// An entry is a whole heading of the level the file gives a type. A longer name that begins
    /// with the type's, and a deeper heading that holds the entry's heading inside it, make no
    /// entry for the shorter name, and an entry ends where the next heading of its level begins.
    #[test]
    fn a_shame_entry_is_a_whole_heading_and_no_prefix_or_deeper_heading_of_it() {
        let long = "It stays until the next round names it again, because the two crates that \
                    build on it still read it and moving them takes a round of its own, which \
                    is planned for after the present one lands, and until then the type is \
                    kept exactly as it is and nothing new is built on top of it.";
        assert!(long.split_whitespace().count() >= 50);
        let verdict = |shame: String| {
            let shame: &'static str = Box::leak(shame.into_boxed_str());
            across(&[("a", "pub struct Old;\n", &[
                ("DESIGN.md.tmpl", "# a\n\nNothing.\n"),
                ("SHAME.md.tmpl", shame),
            ])])
        };

        // The control: the entry for `Old` itself makes the finding advisory.
        let found = verdict(format!("# shame\n\n## Old\n\n{long}\n"));
        assert_eq!(found[0].2, crate::Severity::ADVISORY, "{found:?}");

        // An entry for a longer name that begins with `Old` is no entry for `Old`.
        let found = verdict(format!("# shame\n\n## OldThing\n\n{long}\n"));
        assert_ne!(found[0].2, crate::Severity::ADVISORY, "{found:?}");
        assert!(found[0].1.contains("not mentioned"), "{found:?}");

        // Nor is a deeper heading that holds `## Old` inside its own.
        let found = verdict(format!("# shame\n\n## Other\n\n### Old\n\n{long}\n"));
        assert_ne!(found[0].2, crate::Severity::ADVISORY, "{found:?}");
        assert!(found[0].1.contains("not mentioned"), "{found:?}");

        // An entry ends at the next heading of its level, so the words of the entry after it are
        // not its own.
        let found = verdict(format!("# shame\n\n## Old\n\nToo short.\n\n## Next\n\n{long}\n"));
        assert!(found[0].1.contains("too short"), "{found:?}");
        // And a deeper heading inside the entry belongs to it.
        let found = verdict(format!("# shame\n\n## Old\n\nBecause.\n\n### Why\n\n{long}\n"));
        assert_eq!(found[0].2, crate::Severity::ADVISORY, "{found:?}");
    }

    #[test]
    fn a_lowercase_word_does_not_document_a_type_of_the_same_letters() {
        // The doc side stays keyed on the leading uppercase. Dropping that too
        // would let any prose word vouch for a type.
        let reports = reported("pub struct Real;\n", "# test-crate\n\nthe real thing.\n");
        assert!(
            reports.iter().any(|m| m.contains("Real")),
            "a lowercase word documented an uppercase type: {reports:?}"
        );
    }
}
