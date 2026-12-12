//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the tests of the registry index's law share: a keeper in memory, a generator, git, and the
//! comparison of the ways a registry is loaded against a registry rebuilt from nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use mockspace_registry::resolver::Target;
use mockspace_registry::{
    Closed,
    IndexKeeper,
    Kinds,
    Origin,
    Registry,
    RegistryStores,
    Resolver,
    TextView,
    load_registry_kept,
};

/// A keeper in memory. Its digest is the parts as written, or, planted, every part but the one
/// that is the content a key is made of, so an entry is found by its path whatever its file now
/// holds.
pub struct Keeper {
    by_path_alone: bool,
    saved:         Mutex<BTreeMap<String, Vec<u8>>>,
}

impl Keeper {
    pub fn new(by_path_alone: bool) -> Self {
        Keeper {
            by_path_alone,
            saved: Mutex::default(),
        }
    }
}

impl IndexKeeper for Keeper {
    fn digest(&self, parts: &[&[u8]]) -> String {
        // the key is a tag, its kind, the form, the path and then the content: bytes or an id
        let content = (parts.len() == 5 && matches!(parts[1], b"bytes" | b"tree")).then_some(4);
        parts
            .iter()
            .enumerate()
            .filter(|(i, _)| !(self.by_path_alone && Some(*i) == content))
            .map(|(_, p)| format!("{}:{}", p.len(), String::from_utf8_lossy(p)))
            .collect::<Vec<_>>()
            .join("|")
    }

    fn replay(&self, key: &str) -> Option<Vec<u8>> {
        self.saved.lock().unwrap().get(key).cloned()
    }

    fn keep(&self, key: &str, record: &[u8]) {
        self.saved
            .lock()
            .unwrap()
            .insert(key.to_string(), record.to_vec());
    }
}

/// A small generator, so a seed names one world and the law runs over many.
pub struct Draw(pub u64);

impl Draw {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    pub fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len() as u64) as usize]
    }
}

/// Everything a reader can see of a closed registry, as text that compares, in one order.
fn seen(reg: &Registry<Closed>, project: &str) -> Vec<String> {
    let view = TextView::of(reg);
    let mut out: Vec<String> = view
        .rows()
        .map(|r| {
            format!(
                "row {} {}:{} {:?}",
                r.qualified(),
                r.source.display(),
                r.line,
                r.fields
            )
        })
        .collect();
    out.extend(reg.withheld().map(|id| format!("withheld {id:?}")));
    out.extend(
        reg.refusals()
            .iter()
            .map(|r| format!("refused {} {r}", r.kind())),
    );
    let resolver = Resolver::new(reg, Some(project), &[]);
    for id in view.ids() {
        if let Ok(Target::Citing(c)) = resolver.resolve(&Origin::Own, &format!("refsto({id})")) {
            let mut by: Vec<String> = c
                .iter()
                .map(|c| format!("{:?} {}", c.row.id(), c.field))
                .collect();
            by.sort();
            out.push(format!("cited {id} by {by:?}"));
        }
    }
    out.sort();
    out
}

/// The rows of the kinds in `wanted`, with their fields and places.
fn rows_of(reg: &Registry<Closed>, wanted: &BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = TextView::of(reg)
        .rows()
        .filter(|r| wanted.contains(&r.kind))
        .map(|r| {
            format!(
                "{} {}:{} {:?}",
                r.qualified(),
                r.source.display(),
                r.line,
                r.fields
            )
        })
        .collect();
    out.sort();
    out
}

pub fn kept(keeper: Option<&Keeper>) -> Option<&dyn IndexKeeper> {
    keeper.map(|k| k as &dyn IndexKeeper)
}

/// The three ways a registry is loaded that must give one registry: through the keeper that saw
/// every earlier step, through a fresh one, and with none.
fn ways<'a>(keeper: &'a Keeper, fresh: &'a Keeper) -> [(&'static str, Option<&'a Keeper>); 3] {
    [
        ("the kept index", Some(keeper)),
        ("a fresh keeper", Some(fresh)),
        ("no keeper", None),
    ]
}

/// What each way gives against the registry `truth`, a full load and a partial one of `wanted`.
pub fn agree(
    stores: &RegistryStores,
    kinds: &Kinds,
    truth: &Registry<Closed>,
    wanted: &BTreeSet<String>,
    keeper: &Keeper,
    project: &str,
    at: &str,
) -> Result<(), String> {
    let want = seen(truth, project);
    let fresh = Keeper::new(false);
    for (name, through) in ways(keeper, &fresh) {
        let (reg, _) =
            load_registry_kept(stores, kinds, None, kept(through)).expect("the registry loads");
        let got = seen(&reg, project);
        if got != want {
            return Err(format!(
                "{at}, through {name}:\n got: {got:#?}\n from nothing: {want:#?}"
            ));
        }
    }
    let truth_rows = rows_of(truth, wanted);
    let fresh = Keeper::new(false);
    for (name, through) in ways(keeper, &fresh) {
        let (reg, _) = load_registry_kept(stores, kinds, Some(wanted), kept(through))
            .expect("the registry loads");
        let got = rows_of(&reg, wanted);
        if got != truth_rows {
            return Err(format!(
                "{at}, partial {wanted:?} through {name}:\n got: {got:#?}\n from nothing: {truth_rows:#?}"
            ));
        }
    }
    Ok(())
}
