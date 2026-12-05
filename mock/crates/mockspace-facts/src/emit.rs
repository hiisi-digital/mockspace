//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the rows of a run say: the facts of each, whichever shape read them.

use std::collections::BTreeMap;

use crate::config::Settings;
use crate::fact::{Fact, Inlined, Kind, inline};
use crate::resolve::{Landed, Names, Targets, Tree, folded};
use crate::row::{Row, Value};
use crate::scan::{Cited, after_markers, name_tokens, prefixed_paths, shape_segments, whole_path};
use crate::stamp::first_form;

/// How the resolver is asked about what a field declared to refer writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// A key of a row of a declared kind, asked as `<kind>::<key>`: a row that is not there is
    /// `dead`.
    Key,
    /// A path, asked as written: a landing, else a citation of a root, else `foreign`.
    Path,
}

/// A reference a row writes because its kind declares the field to hold one: the field, what was
/// written, the text the resolver is asked, and how.
pub struct Written {
    /// The field it is written in.
    pub field: String,
    /// What the row wrote.
    pub value: String,
    /// What the resolver is asked: `<kind>::<key>` for a key, the path for a path.
    pub text:  String,
    /// How it is asked.
    pub asked: Asked,
}

/// One row as read, with the file it was read from and the reader that read it where readers
/// differed.
pub struct Item {
    /// The file the row is written in, from the root.
    pub file:   String,
    /// The reader, where readers parted on the row.
    pub reader: Option<String>,
    /// The row's key.
    pub key:    String,
    /// The field that gave the key, where one did.
    pub id_of:  Option<String>,
    /// The row.
    pub row:    Row,
    /// The references the row's kind declares, one for each value written in such a field.
    pub refs:   Vec<Written>,
}

impl Item {
    /// The place of the row: its space folded, then its key.
    #[must_use]
    pub fn place(&self) -> String {
        format!("{}::{}", folded(&self.row.space), self.key)
    }

    /// Whether a reference for the strings of `field` is already said: it gave the row's key,
    /// which refers to nothing, or its kind declares it a reference and `refs` holds each value.
    fn answers(&self, field: &str) -> bool {
        self.id_of.as_deref() == Some(field) || self.refs.iter().any(|w| w.field == field)
    }
}

/// What the strings of a row are scanned with where a config lists fields and markers: only the
/// shape that has a config for them has it.
pub struct Scan<'a> {
    /// The fields whose plain strings are references to the id of a row.
    pub reference_fields:  &'a [String],
    /// The words after which a name in a string is a reference to the id of a row.
    pub reference_markers: &'a [String],
    /// Where a plain name lands.
    pub names:             &'a dyn Names,
}

/// What a value is resolved against: the settings, the scan, where references land and the files
/// under the root of the run.
pub struct Lookup<'a> {
    /// What both shapes are read with.
    pub settings: &'a Settings,
    /// What the strings are scanned with for plain names, where the shape has any.
    pub scan:     Option<Scan<'a>>,
    /// Where a written reference lands.
    pub targets:  &'a dyn Targets,
    /// The files under the root.
    pub tree:     &'a Tree,
}

/// The facts of every item, unsorted.
#[must_use]
pub fn emit(items: &[Item], lookup: &Lookup) -> Vec<Fact> {
    let mut out = Vec::new();
    for it in items {
        emit_item(it, lookup, &mut out);
    }
    out
}

fn emit_item(it: &Item, lookup: &Lookup, out: &mut Vec<Fact>) {
    let place = it.place();
    let tag = |f: Fact| {
        match &it.reader {
            Some(r) => f.with("reader", r.as_str()),
            None => f,
        }
    };
    out.push(tag(Fact::new(
        Kind::Row,
        &place,
        it.row.fields.len().to_string(),
    )));
    out.push(tag(Fact::new(Kind::File, &place, &it.file)));
    if let Some(field) = &it.id_of {
        out.push(tag(Fact::new(Kind::Id, &place, field.as_str())));
        stamps(&place, &it.key, lookup.settings, &tag, out);
    }
    for (name, value) in &it.row.fields {
        let field_place = format!("{place}::{name}");
        out.push(tag(field_fact(
            &field_place,
            value,
            lookup.settings.inline_max(),
        )));
        let mut strings = Vec::new();
        value.strings(&mut strings);
        for s in strings {
            string_facts(lookup, &field_place, (name, it.answers(name)), s, &tag, out);
        }
    }
    for written in &it.refs {
        let field_place = format!("{place}::{}", written.field);
        let segs: Vec<&str> = written.text.split("::").collect();
        let fact = match written.asked {
            Asked::Path => {
                shaped(
                    &field_place,
                    &written.value,
                    &segs,
                    lookup.settings,
                    lookup.targets,
                    lookup.tree,
                )
            },
            Asked::Key => {
                let landed = lookup.targets.landed(&segs).unwrap_or_else(|| {
                    Landed {
                        to:    written.text.clone(),
                        state: "dead",
                    }
                });
                Fact::new(Kind::Reference, field_place, &written.value)
                    .with("to", landed.to)
                    .with("state", landed.state)
            },
        };
        out.push(tag(fact));
    }
}

/// The stamped names among the names of `s`, one fact each, with how often it was written.
fn stamps(
    place: &str,
    s: &str,
    settings: &Settings,
    tag: &dyn Fn(Fact) -> Fact,
    out: &mut Vec<Fact>,
) {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for token in name_tokens(s) {
        if first_form(settings.stamp_forms(), token).is_some() {
            *seen.entry(token).or_default() += 1;
        }
    }
    for (token, count) in seen {
        let Some((form, len)) = first_form(settings.stamp_forms(), token) else {
            continue;
        };
        let folded_name =
            mockspace_refnames::fold(token).map_or_else(|| "-".to_string(), |f| f.to_string());
        let mut fact = Fact::new(Kind::Stamp, place, token)
            .with("form", form.to_string())
            .with("rest", &token[len ..])
            .with("folded", folded_name);
        if count > 1 {
            fact = fact.with("n", count.to_string());
        }
        out.push(tag(fact));
    }
}

/// The facts of one string of a field. `answered` says the field's references are already said:
/// it gave the row's key or its kind declares it, so the string is read for no reference by its
/// shape, by a listed field or by a marker, and what the field cites by a path and its stamped
/// names are read as everywhere.
fn string_facts(
    lookup: &Lookup,
    place: &str,
    (field, answered): (&str, bool),
    s: &str,
    tag: &dyn Fn(Fact) -> Fact,
    out: &mut Vec<Fact>,
) {
    let Lookup {
        settings,
        scan,
        targets,
        tree,
    } = lookup;
    let targets: &dyn Targets = *targets;
    if !answered {
        if let Some(segs) = shape_segments(s) {
            out.push(tag(shaped(place, s, &segs, settings, targets, tree)));
        } else if let Some(scan) = scan
            && scan.reference_fields.iter().any(|f| f == field)
            && !s.is_empty()
            && !s.contains(char::is_whitespace)
        {
            out.push(tag(plain(place, s, scan.names)));
        }
        if let Some(scan) = scan {
            for name in after_markers(s, scan.reference_markers) {
                out.push(tag(plain(place, name, scan.names)));
            }
        }
    }
    for cited in prefixed_paths(s, settings.citation_prefixes()) {
        out.push(tag(path_fact(place, &cited, tree)));
    }
    if settings.citation_fields().iter().any(|f| f == field)
        && let Some(cited) = whole_path(s)
    {
        out.push(tag(path_fact(place, &cited, tree)));
    }
    stamps(place, s, settings, tag, out);
}

/// A string of two names or more joined by `::`: a reference to a row of the run, a rooted
/// citation, or a reference to what the run does not read.
fn shaped(
    place: &str,
    s: &str,
    segs: &[&str],
    settings: &Settings,
    targets: &dyn Targets,
    tree: &Tree,
) -> Fact {
    if let Some(landed) = targets.landed(segs) {
        return Fact::new(Kind::Reference, place, s)
            .with("to", landed.to)
            .with("state", landed.state);
    }
    if let Some(root) = settings
        .roots()
        .iter()
        .find(|r| folded(r.name()) == folded(segs[0]))
    {
        let reached = tree.reach(root.under(), &segs[1 ..]);
        let fact = Fact::new(Kind::Citation, place, s).with("state", reached.state);
        return match reached.anchor {
            Some(anchor) => fact.with("anchor", anchor),
            None => fact,
        };
    }
    Fact::new(Kind::Reference, place, s)
        .with("to", s)
        .with("state", "foreign")
}

/// A name that is the id of a row, wherever the row lies.
fn plain(place: &str, id: &str, names: &dyn Names) -> Fact {
    let landed = names.named(id);
    Fact::new(Kind::Reference, place, id)
        .with("to", landed.to)
        .with("state", landed.state)
}

fn path_fact(place: &str, cited: &Cited, tree: &Tree) -> Fact {
    let fact = Fact::new(Kind::Citation, place, cited.path.as_str())
        .with("state", tree.path_state(&cited.path));
    match &cited.line {
        Some(line) => fact.with("line", line.as_str()),
        None => fact,
    }
}

/// One field of a row: its text, or its digest where the text is longer than `max`, and its type
/// where it is not a string, so a value retyped is a changed fact.
fn field_fact(place: &str, value: &Value, max: usize) -> Fact {
    let fact = match inline(&value.render(), max) {
        Inlined::Whole(text) => Fact::new(Kind::Field, place, text),
        Inlined::Digest {
            hex,
            len,
        } => {
            Fact::new(Kind::Field, place, hex)
                .with("digest", "sha256")
                .with("len", len.to_string())
        },
    };
    match value.kind() {
        "string" => fact,
        kind => fact.with("type", kind),
    }
}
