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

/// Check every row reference of the rows `reg` holds: its shape, and whether the row a key names
/// stands, for a reader outside the engine that holds a registry's rows as text.
///
/// A key in a field typed as a kind that names no row is `unresolved-reference` at the row's first
/// line, saying the field references the row and that no row declares it, decided by the
/// resolver's own decision of which row a kind and a key name, asked over `reg`. This stands for
/// such readers until they read through `References::in_rows`, which reads every reference of the
/// rows through the resolver and names the line each stands on; the engine reads through it and
/// asks this function only for the shape, so it reports one fault once.
///
/// A row reference is a bare slug. The field's type already names the
/// namespace, so repeating it in the value would be a second place for the two
/// to disagree, and a qualified value is refused rather than accepted as a
/// second spelling: one thing written two ways needs normalising everywhere it
/// is read, and the normalisations drift.
pub fn validate_row_references(reg: &TextView, kinds: &Kinds) -> Vec<RegistryFinding> {
    checked::<true>(reg, kinds)
}

/// The shape of every row reference alone, which the engine's check asks, and a reader that reads
/// the references of the rows through `References::in_rows`: whether a row stands is
/// `References::in_rows`'s to say there.
pub fn row_reference_shapes(reg: &TextView, kinds: &Kinds) -> Vec<RegistryFinding> {
    checked::<false>(reg, kinds)
}

/// The findings of every row reference, with whether each named row stands where `ROWS`.
fn checked<const ROWS: bool>(reg: &TextView, kinds: &Kinds) -> Vec<RegistryFinding> {
    let bearing = row_reference_fields(kinds);
    let mut out = Vec::new();

    for row in reg.rows() {
        let empty = Vec::new();
        let fields = bearing.get(&row.kind).unwrap_or(&empty);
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
                if is_valid_slug(item) {
                    if ROWS && let Some(f) = no_row(reg, kinds, row, name, target, item) {
                        out.push(f);
                    }
                    continue;
                }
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
            }
        }
    }
    out
}

/// The finding for a key `slug` of `target` in field `field` of `row` where the resolver's decision
/// of a row, asked over `reg`, finds no row, and nothing where it finds one.
fn no_row(
    reg: &TextView,
    kinds: &Kinds,
    row: &TextRow,
    field: &str,
    target: &str,
    slug: &str,
) -> Option<RegistryFinding> {
    let qualified = format!("{target}::{slug}");
    let names = [target.to_string(), slug.to_string()];
    let asked = crate::resolver::locate(
        kinds,
        &Origin::Own,
        &names,
        &qualified,
        |kind, key| reg.get(&format!("{kind}::{key}")),
        |_| false,
    );
    let Err(crate::resolver::Miss::NoRow(_)) = asked else { return None };
    Some(RegistryFinding {
        kind:    "unresolved-reference",
        message: format!(
            "{}: field `{field}` references `{qualified}`, which no row declares.{}",
            row.qualified(),
            nearest(reg, target, slug)
        ),
        source:  Some(row.source.clone()),
        line:    Some(row.line),
    })
}

/// A row-reference item that is not a slug.
fn malformed_slug(row: &TextRow, field: &str, item: &str, hint: String) -> RegistryFinding {
    RegistryFinding {
        kind:    "malformed-row-reference",
        message: format!(
            "{}: field `{field}` holds `{item}`, which is not a slug (snake_case, starting with a letter).{hint}",
            row.qualified()
        ),
        source:  Some(row.source.clone()),
        line:    Some(row.line),
    }
}

/// The closest existing slug in the target namespace, when one is close enough
/// to be worth naming. A typo and a genuinely absent row are different
/// problems, and the message should not make them read alike.
pub(crate) fn nearest(reg: &TextView, namespace: &str, slug: &str) -> String {
    Nearest::default().of(reg, namespace, slug)
}

/// The closest rows of one run, asked once for each kind and key: the keys of a kind are gathered
/// once, ordered by length, and a key is compared only with those whose length can be close enough,
/// since two keys differ by at least the difference of their lengths.
#[derive(Default)]
pub(crate) struct Nearest {
    keys: core::cell::RefCell<BTreeMap<String, Vec<(usize, usize, String)>>>,
    said: core::cell::RefCell<BTreeMap<(String, String), String>>,
}

impl Nearest {
    /// [`nearest`], kept for the run.
    pub(crate) fn of(&self, reg: &TextView, namespace: &str, slug: &str) -> String {
        let asked = (namespace.to_string(), slug.to_string());
        if let Some(said) = self.said.borrow().get(&asked) {
            return said.clone();
        }
        let said = self.find(reg, namespace, slug);
        self.said.borrow_mut().insert(asked, said.clone());
        said
    }

    fn find(&self, reg: &TextView, namespace: &str, slug: &str) -> String {
        let mut keys = self.keys.borrow_mut();
        let keys = keys.entry(namespace.to_string()).or_insert_with(|| {
            let mut keys: Vec<(usize, usize, String)> = reg
                .rows_of(namespace)
                .iter()
                .filter_map(|q| {
                    crate::names(q)
                        .ok()
                        .and_then(|n| n.get(1).map(|s| s.to_string()))
                })
                .enumerate()
                .map(|(order, s)| (s.len(), order, s))
                .collect();
            keys.sort();
            keys
        });
        if keys.is_empty() {
            return format!(" Namespace `{namespace}` has no rows at all.");
        }
        // A third of the length, so a short slug is not matched to an unrelated short slug: `at`
        // and `on` differ by two and share nothing.
        let reach = slug.len().max(1) / 3;
        let low = keys.partition_point(|(len, ..)| *len + reach < slug.len());
        let high = keys.partition_point(|(len, ..)| *len <= slug.len() + reach);
        let best = keys[low .. high.max(low)]
            .iter()
            .map(|(_, order, s)| (edit_distance(slug, s), *order, s))
            .min();
        match best {
            Some((d, _, s)) if d * 3 <= slug.len().max(1) => format!(" Did you mean `{s}`?"),
            _ => String::new(),
        }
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
/// as `unresolved-reference`; treating it as an edge would answer a question
/// about a row that does not exist, and it is what made a lint disagree with
/// `refsto` about the same data.
fn for_each_edge(reg: &TextView, kinds: &Kinds, mut emit: impl FnMut(String, String)) {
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
    reg: &TextView,
    kinds: &Kinds,
    mut emit: impl FnMut(String, String, &str),
) {
    let bearing = row_reference_fields(kinds);
    let citing = reference_fields(kinds);
    let keys = link::namespace_keys(kinds);
    for row in reg.rows() {
        let empty = Vec::new();
        for (name, target) in bearing.get(&row.kind).unwrap_or(&empty) {
            let Some(raw) = row.fields.get(name) else {
                continue;
            };
            for slug in raw.split(", ").map(str::trim).filter(|s| !s.is_empty()) {
                let q = format!("{target}::{slug}");
                if reg.get(&q).is_some() {
                    emit(q, row.qualified(), name.as_str());
                }
            }
        }
        let none = Vec::new();
        for name in citing.get(&row.kind).unwrap_or(&none) {
            let Some(raw) = row.fields.get(name) else {
                continue;
            };
            for item in raw.split(", ").map(str::trim) {
                let Some((target, slug)) = link_target(item, &keys) else {
                    continue;
                };
                let q = format!("{target}::{slug}");
                if reg.get(&q).is_some() {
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
pub fn referrers(reg: &TextView, kinds: &Kinds, qualified: &str) -> Vec<String> {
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
pub fn reverse_edges(reg: &TextView, kinds: &Kinds) -> BTreeMap<String, Vec<String>> {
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
