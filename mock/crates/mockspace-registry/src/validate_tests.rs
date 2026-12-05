//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The hand-kept list of finding kinds in `validate.rs`, held to what emits them.
//!
//! The set of kinds a function can emit is not reachable from a test by
//! reflection, so it is read out of the source. The reader is narrow on purpose,
//! and has a planted case showing it reports the drift it exists for, since a
//! reader returning the empty set agrees with nothing and one returning the list
//! agrees with everything.

use std::collections::BTreeSet;

use super::FINDING_KINDS;

/// Every file that emits a registry finding kind, as source.
const PRODUCERS: [&str; 7] = [
    include_str!("validate.rs"),
    include_str!("validate_provenance.rs"),
    include_str!("validate_schemas.rs"),
    include_str!("typed/refusal.rs"),
    include_str!("resolve.rs"),
    include_str!("rowref/mod.rs"),
    include_str!("check.rs"),
];

fn listed(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|k| (*k).to_string()).collect()
}

/// Whether `kind` is emitted in `sources`: as a `kind:` field, as a match arm
/// handing one to it, or printed by the caller as `ERROR [<kind>]`. The list
/// carries each kind as a bare `"<kind>",` line, which is none of the three, so
/// listing a kind is not emitting it.
fn emitted(kind: &str, sources: &[&str]) -> bool {
    let quoted = format!("\"{kind}\"");
    let printed = format!("ERROR [{kind}]");
    sources.iter().any(|src| {
        src.contains(&printed)
            || src
                .lines()
                .map(str::trim)
                .any(|l| (l.starts_with("kind:") || l.contains("=> \"")) && l.contains(&quoted))
    })
}

/// Every kind a `kind:` field names in `sources`.
///
/// Fields only. A match arm or a printed `ERROR [..]` is not read here, because
/// both also carry strings that are not registry kinds, so a kind emitted only
/// that way and missing from the list is not caught by this reader.
fn kinds_named(sources: &[&str]) -> BTreeSet<String> {
    sources
        .iter()
        .flat_map(|s| s.lines())
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("kind:"))
        .filter_map(|r| r.trim().strip_prefix('"')?.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn finding_kinds_are_producible() {
    let unproduced: Vec<&str> = FINDING_KINDS
        .iter()
        .copied()
        .filter(|k| !emitted(k, &PRODUCERS))
        .collect();
    assert!(
        unproduced.is_empty(),
        "listed and never emitted, so a severity configured for one governs nothing: {unproduced:?}"
    );
}

#[test]
fn every_named_kind_is_listed() {
    let missing: Vec<String> = kinds_named(&PRODUCERS)
        .into_iter()
        .filter(|k| !FINDING_KINDS.contains(&k.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "emitted and not listed, which is how three kinds once went missing from it: {missing:?}"
    );
}

#[test]
fn the_kind_reader_tells_listing_from_emitting() {
    let src = "const KINDS: &[&str] = &[\n    \"listed-only\",\n];\nRegistryFinding {\n    \
               kind: \"by-field\",\n};\nlet k = match a {\n    A::B => \"by-arm\",\n};\n\
               eprintln!(\"  ERROR [by-print]: x\");\n";
    for k in ["by-field", "by-arm", "by-print"] {
        assert!(emitted(k, &[src]), "`{k}` is emitted in the planted source");
    }
    assert!(!emitted("listed-only", &[src]), "listing is not emitting");
    assert!(!emitted("absent", &[src]));
    assert_eq!(kinds_named(&[src]), listed(&["by-field"]));
}
