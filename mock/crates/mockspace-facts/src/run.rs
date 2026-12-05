//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run: read the sources, then say what the rows say.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::config::Config;
use crate::fact::{Fact, Inlined, Kind, digest, inline};
use crate::resolve::{Index, Plain, Tree, folded};
use crate::row::{Refusal, Row, RowReader, Value};
use crate::scan::{Cited, after_markers, name_tokens, prefixed_paths, shape_segments, whole_path};
use crate::stamp::first_form;
use crate::walk::files_of;

/// What a run gave.
#[derive(Debug)]
pub struct Run {
    /// Every fact, sorted by its line, equal facts kept.
    pub facts:    Vec<Fact>,
    /// Each file or directory that could not be read, in the order met.
    pub refusals: Vec<Refusal>,
}

impl Run {
    /// The facts as the text a run prints: each line and a newline after it.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        for f in &self.facts {
            out.push_str(&f.line());
            out.push('\n');
        }
        out
    }
}

/// One row as read, with the file it was read from and the reader that read it where readers
/// differed.
struct Item {
    file:   String,
    reader: Option<String>,
    key:    String,
    id_of:  Option<String>,
    row:    Row,
}

impl Item {
    fn place(&self) -> String {
        format!("{}::{}", self.row.space, self.key)
    }
}

/// What a source says of how its files are read.
struct SourceRead<'a> {
    root:    &'a Path,
    readers: &'a [&'a dyn RowReader],
    space:   &'a str,
    config:  &'a Config,
}

/// What reading adds to: the rows, the loose facts and the refusals of a run.
#[derive(Default)]
struct Gathered {
    items:    Vec<Item>,
    loose:    Vec<Fact>,
    refusals: Vec<Refusal>,
}

/// What a value is resolved against: the config, the rows of the run and the files under its root.
struct Lookup<'a> {
    config: &'a Config,
    index:  &'a Index,
    tree:   &'a Tree,
}

/// Read `root` as `config` says, through `readers`, and give its facts. Nothing is written.
#[must_use]
pub fn facts(root: &Path, config: &Config, readers: &[&dyn RowReader]) -> Run {
    let mut got = Gathered::default();
    for source in &config.sources {
        let mut chosen: Vec<&dyn RowReader> = Vec::new();
        for name in &source.readers {
            match readers.iter().find(|r| r.name() == name) {
                Some(r) => chosen.push(*r),
                None => {
                    got.refusals.push(Refusal {
                        file:   source.under.clone(),
                        reason: format!("no reader named `{name}` was given to the run"),
                    });
                },
            }
        }
        if chosen.len() != source.readers.len() {
            continue;
        }
        let start = got.items.len();
        let read = SourceRead {
            root,
            readers: &chosen,
            space: &source.space,
            config,
        };
        for file in files_of(root, source, &mut got.refusals) {
            read_file(&read, &file, &mut got);
        }
        if chosen.iter().any(|r| r.keyed_by_file()) {
            refuse_repeated_keys(&mut got.items, start, &mut got.refusals);
        }
    }
    let mut index = Index::default();
    for it in &got.items {
        index.add(&it.row.space, &it.key);
    }
    let tree = Tree::new(root);
    let lookup = Lookup {
        config,
        index: &index,
        tree: &tree,
    };
    let mut out: Vec<Fact> = std::mem::take(&mut got.loose);
    for it in &got.items {
        emit_item(it, &lookup, &mut out);
    }
    out.sort_by_cached_key(Fact::line);
    // Sorted, so the order a run reports in does not depend on the order a directory lists in.
    got.refusals
        .sort_by(|a, b| (&a.file, &a.reason).cmp(&(&b.file, &b.reason)));
    Run {
        facts:    out,
        refusals: got.refusals,
    }
}

fn read_file(read: &SourceRead, file: &str, got: &mut Gathered) {
    let bytes = match fs::read(read.root.join(file)) {
        Ok(b) => b,
        Err(e) => {
            got.refusals.push(Refusal {
                file:   file.to_string(),
                reason: format!("cannot read: {e}"),
            });
            return;
        },
    };
    let mut oks = Vec::new();
    for r in read.readers {
        match r.read(file, &bytes, read.space) {
            Ok(rows) => oks.push((r.name().to_string(), rows)),
            Err(refusal) => got.refusals.push(refusal),
        }
    }
    let Some(first) = oks.first() else { return };
    for l in &first.1.loose {
        // The place of a loose key holds no path: the file it is written in is a `file` fact.
        let place = format!("loose::{}", l.key);
        got.loose.push(Fact::new(Kind::Loose, &place, l.holds));
        got.loose
            .push(Fact::new(Kind::File, &place, file).with("holds", l.holds));
    }
    let all_read = oks.len() == read.readers.len();
    let same_count = oks.iter().all(|o| o.1.rows.len() == first.1.rows.len());
    let mut push = |row: &Row, reader: Option<&str>| {
        let (key, id_of) = key_of(row, &read.config.identity_fields);
        got.items.push(Item {
            file: file.to_string(),
            reader: reader.map(str::to_string),
            key,
            id_of,
            row: row.clone(),
        });
    };
    if all_read && same_count {
        // Readers that gave as many rows are compared a row at a time: a row they read alike is
        // one fact set, and only a row they part on is named by reader.
        for (i, row) in first.1.rows.iter().enumerate() {
            if oks.iter().all(|o| o.1.rows[i] == *row) {
                push(row, None);
            } else {
                oks.iter()
                    .for_each(|(name, rows)| push(&rows.rows[i], Some(name)));
            }
        }
    } else {
        oks.iter()
            .for_each(|(name, rows)| rows.rows.iter().for_each(|row| push(row, Some(name))));
    }
}

/// The key of a row: the first of `identity` it has with a value, and that field; or a digest of
/// all its fields, which keeps its name wherever its file is.
fn key_of(row: &Row, identity: &[String]) -> (String, Option<String>) {
    for field in identity {
        for (name, value) in &row.fields {
            if name != field {
                continue;
            }
            if let Value::Text(_) | Value::Int(_) = value {
                let text = value.render();
                if !text.is_empty() {
                    return (text, Some(field.clone()));
                }
            }
        }
    }
    // Every name, type word and text is led by its length, so no two rows with different fields
    // are hashed from the same bytes, whatever a value contains.
    let mut bytes = Vec::new();
    for (name, value) in &row.fields {
        for part in [name.as_str(), value.kind(), value.render().as_str()] {
            bytes.extend_from_slice(&(part.len() as u64).to_be_bytes());
            bytes.extend_from_slice(part.as_bytes());
        }
    }
    (format!("~{}", digest(&bytes)), None)
}

fn emit_item(it: &Item, lookup: &Lookup, out: &mut Vec<Fact>) {
    let config = lookup.config;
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
        stamps(&place, &it.key, config, &tag, out);
    }
    for (name, value) in &it.row.fields {
        let field_place = format!("{place}::{name}");
        out.push(tag(field_fact(&field_place, value, config.inline_max)));
        let mut strings = Vec::new();
        value.strings(&mut strings);
        for s in strings {
            string_facts(lookup, &field_place, name, s, &tag, out);
        }
    }
}

/// The stamped names among the names of `s`, one fact each, with how often it was written.
fn stamps(place: &str, s: &str, config: &Config, tag: &dyn Fn(Fact) -> Fact, out: &mut Vec<Fact>) {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for token in name_tokens(s) {
        if first_form(&config.stamp_forms, token).is_some() {
            *seen.entry(token).or_default() += 1;
        }
    }
    for (token, count) in seen {
        let Some((form, len)) = first_form(&config.stamp_forms, token) else {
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

fn string_facts(
    lookup: &Lookup,
    place: &str,
    field: &str,
    s: &str,
    tag: &dyn Fn(Fact) -> Fact,
    out: &mut Vec<Fact>,
) {
    let Lookup {
        config,
        index,
        tree,
    } = *lookup;
    if let Some(segs) = shape_segments(s) {
        out.push(tag(shaped(place, s, &segs, config, index, tree)));
    } else if config.reference_fields.iter().any(|f| f == field)
        && !s.is_empty()
        && !s.contains(char::is_whitespace)
    {
        out.push(tag(plain(place, s, index)));
    }
    for name in after_markers(s, &config.reference_markers) {
        out.push(tag(plain(place, name, index)));
    }
    for cited in prefixed_paths(s, &config.citation_prefixes) {
        out.push(tag(path_fact(place, &cited, tree)));
    }
    if config.citation_fields.iter().any(|f| f == field)
        && let Some(cited) = whole_path(s)
    {
        out.push(tag(path_fact(place, &cited, tree)));
    }
    stamps(place, s, config, tag, out);
}

/// A string of two names or more joined by `::`: a reference to a row of the run, a rooted
/// citation, or a reference to what the run does not read.
fn shaped(
    place: &str,
    s: &str,
    segs: &[&str],
    config: &Config,
    index: &Index,
    tree: &Tree,
) -> Fact {
    if let Some(space) = index.space(segs[0]) {
        let id = segs[1 ..].join("::");
        let state = if index.has(&space, &id) { "resolved" } else { "dead" };
        return Fact::new(Kind::Reference, place, s)
            .with("to", format!("{space}::{id}"))
            .with("state", state);
    }
    if let Some(root) = config
        .roots
        .iter()
        .find(|r| folded(&r.name) == folded(segs[0]))
    {
        let reached = tree.reach(&root.under, &segs[1 ..]);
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
fn plain(place: &str, id: &str, index: &Index) -> Fact {
    let (to, state) = match index.plain(id) {
        Plain::None => ("-".to_string(), "dead"),
        Plain::One(space) => (format!("{space}::{id}"), "resolved"),
        Plain::Many(space) => (format!("{space}::{id}"), "ambiguous"),
    };
    Fact::new(Kind::Reference, place, id)
        .with("to", to)
        .with("state", state)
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

/// Of the rows read from `start` on, which a reader keyed by file gave, keep the first of each
/// key and refuse the file of every later one, naming the first. Two files of one key would be one
/// place with two files and two texts nobody could tell apart.
fn refuse_repeated_keys(items: &mut Vec<Item>, start: usize, refusals: &mut Vec<Refusal>) {
    let tail = items.split_off(start);
    let mut first: BTreeMap<(String, String), String> = BTreeMap::new();
    for it in tail {
        let key = (it.row.space.clone(), it.key.clone());
        match first.get(&key) {
            Some(file) if *file != it.file => {
                refusals.push(Refusal {
                    file:   it.file.clone(),
                    reason: format!("the key `{}` is also the key of {file}", it.key),
                });
            },
            Some(_) => items.push(it),
            None => {
                first.insert(key, it.file.clone());
                items.push(it);
            },
        }
    }
}
