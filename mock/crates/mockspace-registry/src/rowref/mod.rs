//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

mod link;
pub use link::*;

/// The row-reference fields of each kind: field name, target kind.
///
/// A field typed as a kind holds keys of that kind, one or, written with `[]`, several. A type
/// naming no declared kind is refused with its kind, so every target here is declared.
pub fn row_reference_fields(kinds: &Kinds) -> BTreeMap<String, Vec<(String, String)>> {
    kinds
        .iter()
        .map(|k| {
            let fields = k
                .fields
                .iter()
                .filter_map(|f| {
                    match &f.ty.scalar {
                        Scalar::Row(target) => Some((f.name.clone(), target.clone())),
                        _ => None,
                    }
                })
                .collect();
            (k.name.clone(), fields)
        })
        .collect()
}

/// Check every row reference against the rows that exist.
///
/// A row reference is a bare slug. The field's type already names the
/// namespace, so repeating it in the value would be a second place for the two
/// to disagree, and a qualified value is refused rather than accepted as a
/// second spelling: one thing written two ways needs normalising everywhere it
/// is read, and the normalisations drift.
pub fn validate_row_references(reg: &Registry, kinds: &Kinds) -> Vec<RegistryFinding> {
    let bearing = row_reference_fields(kinds);
    let mut out = Vec::new();

    for row in reg.rows.values() {
        let empty = Vec::new();
        let fields = bearing.get(&row.namespace).unwrap_or(&empty);
        for (name, target) in fields {
            let Some(raw) = row.fields.get(name) else {
                continue;
            };
            // An explicitly empty list is no entries, not one empty entry.
            //
            // `evidence = []` says somebody looked and there is nothing to
            // point at, which is a different claim from omitting the field,
            // which says nobody has looked. Splitting an empty string yields
            // one empty item, so the two collapsed and only omission was
            // expressible: a project writing the honest form got one
            // malformed-reference error per row and had to delete the
            // distinction to get a clean gate.
            //
            // Checked before the split rather than inside it, so the rule
            // below is untouched.
            if raw.trim().is_empty() {
                continue;
            }
            // Empty elements are not skipped. `", display"` and `"a, , b"`
            // are a stray separator in hand-written TOML, and skipping them
            // meant a trailing comma was reported while a leading one was not,
            // which is an arbitrary difference for an author to run into.
            for item in raw.split(", ").map(str::trim) {
                if !is_valid_slug(item) {
                    let hint = match crate::names(item).ok().as_deref() {
                        Some(&[ns, slug]) if ns == target => {
                            format!(" Write `{slug}`: the field's type already says `{target}`.")
                        },
                        Some(&[ns, _]) => {
                            format!(
                                " It names namespace `{ns}`, but this field is typed `{target}`; a field references one namespace and the type is where that is stated."
                            )
                        },
                        _ => String::new(),
                    };
                    out.push(malformed_slug(row, name, item, hint));
                    continue;
                }
                out.extend(dangling(reg, row, name, target, item));
            }
        }
    }
    // The row links held in `ref` fields are checked beside the typed ones, in
    // the same call, so neither caller has a second function to remember.
    out.extend(validate_links(reg, kinds));
    out
}

/// A row-reference item that is not a slug, said once for the typed fields and
/// the links alike.
fn malformed_slug(row: &RegistryRow, field: &str, item: &str, hint: String) -> RegistryFinding {
    RegistryFinding {
        kind:    "malformed-row-reference",
        message: format!(
            "{}: field `{field}` holds `{item}`, which is not a slug (snake_case, starting with a letter).{hint}",
            row.qualified()
        ),
        source:  Some(row.source.clone()),
        gate:    GateScope::Always,
    }
}

/// The finding for a reference to `target::slug` when no row declares it, and
/// nothing when one does. Shared by the typed fields and the links, so a
/// dangling reference reads the same whichever field held it.
fn dangling(
    reg: &Registry,
    row: &RegistryRow,
    field: &str,
    target: &str,
    slug: &str,
) -> Option<RegistryFinding> {
    let qualified = format!("{target}::{slug}");
    if reg.rows.contains_key(&qualified) {
        return None;
    }
    let near = nearest(reg, target, slug);
    Some(RegistryFinding {
        kind:    "unknown-row-reference",
        message: format!(
            "{}: field `{field}` references `{qualified}`, which no row declares.{near}",
            row.qualified()
        ),
        source:  Some(row.source.clone()),
        gate:    GateScope::WhenChanged(row.source.clone()),
    })
}

/// The closest existing slug in the target namespace, when one is close enough
/// to be worth naming. A typo and a genuinely absent row are different
/// problems, and the message should not make them read alike.
fn nearest(reg: &Registry, namespace: &str, slug: &str) -> String {
    let empty = Vec::new();
    let ids = reg.by_namespace.get(namespace).unwrap_or(&empty);
    if ids.is_empty() {
        return format!(" Namespace `{namespace}` has no rows at all.");
    }
    let best = ids
        .iter()
        .filter_map(|q| crate::names(q).ok().and_then(|n| n.get(1).copied()))
        .map(|s| (edit_distance(slug, s), s))
        .min_by_key(|(d, _)| *d);
    match best {
        // A third of the length, so a short slug is not matched to an
        // unrelated short slug: `at` and `on` differ by two and share nothing.
        Some((d, s)) if d * 3 <= slug.len().max(1) => format!(" Did you mean `{s}`?"),
        _ => String::new(),
    }
}

/// Levenshtein distance, two rows at a time.
///
/// Written out rather than pulled in: the crate has no dependency for this,
/// and a suggestion is the only consumer, so being approximate would be fine
/// and being exact costs a dozen lines.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0 ..= b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// Call `emit(target, source)` once for every reverse edge in the registry.
///
/// One definition of what an edge is, because there were two: `referrers`
/// scanned for one target and `build_view` collected them all, each splitting
/// the field's own way. They agreed, and the only assertion tying them covered
/// one identifier on one fixture, so an edit to either spelling would have left
/// the test green while a document and a lint diverged.
///
/// **An edge whose target is not a row is not emitted.** A field naming a slug
/// nothing declares is a dangling reference, which the loader already reports
/// as `unknown-row-reference`; treating it as an edge would answer a question
/// about a row that does not exist, and it is what made a lint disagree with
/// `refsto` about the same data.
fn for_each_edge(reg: &Registry, kinds: &Kinds, mut emit: impl FnMut(String, String)) {
    for_each_edge_by_field(reg, kinds, |target, source, _| emit(target, source));
}

/// The same walk, handing over the field that holds each edge as well.
///
/// An edge comes from two kinds of field. A field typed as a namespace holds
/// bare slugs of that namespace. A field typed `ref` or `ref[]` holds file
/// citations and row links, and only the items that are links
/// (`namespace::slug`, see [`link_target`]) are edges. Both go through this one
/// function, so `refsto`, the lint view and `links_of` cannot disagree about
/// what a link is.
fn for_each_edge_by_field(
    reg: &Registry,
    kinds: &Kinds,
    mut emit: impl FnMut(String, String, &str),
) {
    let bearing = row_reference_fields(kinds);
    let citing = reference_fields(kinds);
    let keys = link::namespace_keys(kinds);
    for row in reg.rows.values() {
        let empty = Vec::new();
        for (name, target) in bearing.get(&row.namespace).unwrap_or(&empty) {
            let Some(raw) = row.fields.get(name) else {
                continue;
            };
            for slug in raw.split(", ").map(str::trim).filter(|s| !s.is_empty()) {
                let q = format!("{target}::{slug}");
                if reg.rows.contains_key(&q) {
                    emit(q, row.qualified(), name.as_str());
                }
            }
        }
        let none = Vec::new();
        for name in citing.get(&row.namespace).unwrap_or(&none) {
            let Some(raw) = row.fields.get(name) else {
                continue;
            };
            for item in raw.split(", ").map(str::trim) {
                let Some((target, slug)) = link_target(item, &keys) else {
                    continue;
                };
                let q = format!("{target}::{slug}");
                if reg.rows.contains_key(&q) {
                    emit(q, row.qualified(), name.as_str());
                }
            }
        }
    }
}

/// Every row that references `qualified` through a typed row-reference field.
///
/// The direction the data is not stored in. A row states what it references;
/// what references it is derived, so the two cannot disagree and neither has
/// to be maintained. This is what makes a demand-side question answerable:
/// given a slot, which rows answer it.
///
/// Returned as `namespace::slug`, sorted, each appearing once however many of
/// its fields point at the target.
pub fn referrers(reg: &Registry, kinds: &Kinds, qualified: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for_each_edge(reg, kinds, |target, source| {
        if target == qualified {
            out.insert(source);
        }
    });
    out.into_iter().collect()
}

#[cfg(test)]
mod link_tests;
#[cfg(test)]
mod render_tests;
#[cfg(test)]
mod tests;

/// For each row that is referenced, the rows that reference it, sorted and each once.
///
/// One pass over every edge rather than `referrers` per row, which would be quadratic on a
/// corpus of a few thousand rows. Same definition of an edge either way, because both go
/// through `for_each_edge`, so a check asking "what references this" cannot get a different
/// answer from `refsto` in a document.
pub fn reverse_edges(reg: &Registry, kinds: &Kinds) -> BTreeMap<String, Vec<String>> {
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for_each_edge(reg, kinds, |target, source| {
        edges.entry(target).or_default().push(source);
    });
    for v in edges.values_mut() {
        v.sort();
        v.dedup();
    }
    edges
}
