//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run: read the sources, then say what the rows say.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::config::Config;
use crate::emit::{Item, Lookup, Scan, emit};
use crate::fact::{Fact, Kind, digest};
use crate::resolve::{Index, Tree, folded};
use crate::row::{Refusal, Row, RowReader, Value};
use crate::shape::Shape;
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

    /// A run of `facts` and `refusals`, each sorted, so the order a run reports in does not
    /// depend on the order a directory lists in.
    #[must_use]
    pub(crate) fn sorted(mut facts: Vec<Fact>, mut refusals: Vec<Refusal>) -> Self {
        facts.sort_by_cached_key(Fact::line);
        refusals.sort_by(|a, b| (&a.file, &a.reason).cmp(&(&b.file, &b.reason)));
        Self {
            facts,
            refusals,
        }
    }
}

/// Read `root` as `shape` says, through `readers`, and give its facts. Nothing is written.
#[must_use]
pub fn facts<S: Shape + ?Sized>(root: &Path, shape: &S, readers: &[&dyn RowReader]) -> Run {
    shape.facts(root, readers)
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

/// The rows of a tree as the header of each table says, and the files that are one row each.
impl Shape for Config {
    fn facts(&self, root: &Path, readers: &[&dyn RowReader]) -> Run {
        let mut got = Gathered::default();
        for source in self.sources() {
            let mut chosen: Vec<&dyn RowReader> = Vec::new();
            for name in source.readers() {
                match readers.iter().find(|r| r.name() == name) {
                    Some(r) => chosen.push(*r),
                    None => {
                        got.refusals.push(Refusal {
                            file:   source.under().to_string(),
                            reason: format!("no reader named `{name}` was given to the run"),
                        });
                    },
                }
            }
            if chosen.len() != source.readers().len() {
                continue;
            }
            let start = got.items.len();
            let read = SourceRead {
                root,
                readers: &chosen,
                space: source.space(),
                config: self,
            };
            for file in files_of(root, source, &mut got.refusals) {
                read_file(&read, &file, &mut got);
            }
            if chosen.iter().any(|r| r.keyed_by_file()) {
                refuse_repeated_keys(&mut got.items, start, &mut got.refusals);
            }
        }
        refuse_spellings(&mut got.items, &mut got.refusals);
        let mut index = Index::default();
        for it in &got.items {
            index.add(&it.row.space, &it.key);
        }
        let tree = Tree::new(root);
        let lookup = Lookup {
            settings: self.settings(),
            scan:     Some(Scan {
                reference_fields:  self.reference_fields(),
                reference_markers: self.reference_markers(),
                names:             &index,
            }),
            targets:  &index,
            tree:     &tree,
        };
        let mut out: Vec<Fact> = std::mem::take(&mut got.loose);
        out.extend(emit(&got.items, &lookup));
        Run::sorted(out, got.refusals)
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
        let (key, id_of) = key_of(row, read.config.identity_fields());
        got.items.push(Item {
            file: file.to_string(),
            reader: reader.map(str::to_string),
            key,
            id_of,
            row: row.clone(),
            refs: Vec::new(),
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

/// Withhold every row of one folded space and one key that is written under headers of more than
/// one spelling, as the registry withholds two rows of one id, and refuse it once, naming the key,
/// the space and each header with the file it stands in. Rows written alike under one header are
/// not this: they stay, an equal pair of lines.
fn refuse_spellings(items: &mut Vec<Item>, refusals: &mut Vec<Refusal>) {
    let mut written: BTreeMap<(String, String), BTreeSet<(String, String)>> = BTreeMap::new();
    for it in items.iter() {
        written
            .entry((folded(&it.row.space), it.key.clone()))
            .or_default()
            .insert((it.row.space.clone(), it.file.clone()));
    }
    written.retain(|_, at| {
        at.iter()
            .map(|(header, _)| header)
            .collect::<BTreeSet<_>>()
            .len()
            > 1
    });
    items.retain(|it| !written.contains_key(&(folded(&it.row.space), it.key.clone())));
    for ((space, key), at) in written {
        let headers: Vec<String> = at
            .iter()
            .map(|(header, file)| format!("`{header}` in {file}"))
            .collect();
        let file = at
            .iter()
            .map(|(_, file)| file)
            .min()
            .cloned()
            .unwrap_or_default();
        refusals.push(Refusal {
            file,
            reason: format!(
                "the key `{key}` of the space `{space}` is written under headers that fold alike, {}; every row of it is withheld",
                headers.join(" and ")
            ),
        });
    }
}
