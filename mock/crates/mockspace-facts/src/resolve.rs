//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a reference or a citation points at: the rows of the run, and the files under its root.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// A name folded as a reference writes it, or as given where no folding makes a name of it.
#[must_use]
pub fn folded(name: &str) -> String {
    mockspace_refnames::fold(name).map_or_else(|| name.to_string(), |f| f.to_string())
}

/// The rows a run read, by space and id, for a reference to land on. Spaces are held folded, so
/// what a reference says of a space does not depend on how a file spelled it or which was read
/// first.
#[derive(Default)]
pub struct Index {
    rows:   BTreeSet<(String, String)>,
    by_id:  BTreeMap<String, BTreeSet<String>>,
    spaces: BTreeSet<String>,
}

/// What a plain id lands on across the spaces of the run.
#[derive(Debug, PartialEq, Eq)]
pub enum Plain {
    /// No row has the id.
    None,
    /// Exactly one space has a row with the id, folded.
    One(String),
    /// Several spaces do; the first by folded name.
    Many(String),
}

impl Index {
    /// Take in one row.
    pub fn add(&mut self, space: &str, id: &str) {
        let f = folded(space);
        self.spaces.insert(f.clone());
        self.rows.insert((f.clone(), id.to_string()));
        self.by_id.entry(id.to_string()).or_default().insert(f);
    }

    /// `name` folded, where it names a space of the run.
    #[must_use]
    pub fn space(&self, name: &str) -> Option<String> {
        let f = folded(name);
        self.spaces.contains(&f).then_some(f)
    }

    /// Whether a row `id` lies in the space `space`.
    #[must_use]
    pub fn has(&self, space: &str, id: &str) -> bool {
        self.rows.contains(&(folded(space), id.to_string()))
    }

    /// What `id` lands on, in whichever space.
    #[must_use]
    pub fn plain(&self, id: &str) -> Plain {
        let Some(spaces) = self.by_id.get(id) else { return Plain::None };
        let first = spaces.iter().next().cloned().unwrap_or_default();
        if spaces.len() == 1 { Plain::One(first) } else { Plain::Many(first) }
    }
}

/// Where a reference lands and whether a row is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    /// The row it names as `<space>::<key>`.
    pub to:    String,
    /// `resolved`, `dead` or `ambiguous`.
    pub state: &'static str,
}

/// What a run asks of the rows it holds: where a written reference lands. Each shape answers it
/// from the rows it read, the first from an index of its own and the other from the registry's
/// resolver.
pub trait Targets {
    /// Where a string of two names or more lands, where its first name is a space of the run;
    /// `None` where it is not, and the string is a rooted citation or names what the run does not
    /// read.
    fn landed(&self, segs: &[&str]) -> Option<Landed>;
}

/// Where a plain name that stands for the id of a row lands. Only a shape whose config lists the
/// fields and markers a plain name is a reference by has any; the other never asks.
pub trait Names {
    /// Where the plain name `id` lands.
    fn named(&self, id: &str) -> Landed;
}

impl Targets for Index {
    fn landed(&self, segs: &[&str]) -> Option<Landed> {
        let space = self.space(segs[0])?;
        let id = segs[1 ..].join("::");
        let state = if self.has(&space, &id) { "resolved" } else { "dead" };
        Some(Landed {
            to: format!("{space}::{id}"),
            state,
        })
    }
}

impl Names for Index {
    fn named(&self, id: &str) -> Landed {
        let (to, state) = match Index::plain(self, id) {
            Plain::None => ("-".to_string(), "dead"),
            Plain::One(space) => (format!("{space}::{id}"), "resolved"),
            Plain::Many(space) => (format!("{space}::{id}"), "ambiguous"),
        };
        Landed {
            to,
            state,
        }
    }
}

struct Entry {
    folded: String,
    dir:    bool,
}

/// The files under the root of a run, read and never written.
pub struct Tree {
    root:  PathBuf,
    cache: RefCell<HashMap<PathBuf, Vec<Entry>>>,
}

/// What a rooted reference reaches.
#[derive(Debug, PartialEq, Eq)]
pub struct Reached {
    /// `exists`, `missing` or `ambiguous`.
    pub state:  &'static str,
    /// The names after the file the reference reached, which are not checked.
    pub anchor: Option<String>,
}

impl Tree {
    /// A tree under `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root:  root.to_path_buf(),
            cache: RefCell::new(HashMap::new()),
        }
    }

    /// Whether `path`, from the root, is there: `exists`, `missing`, or `outside` where it is
    /// absolute or steps up out of the root.
    #[must_use]
    pub fn path_state(&self, path: &str) -> &'static str {
        if path.starts_with('/') || path.split('/').any(|s| s == "..") {
            return "outside";
        }
        if fs::metadata(self.root.join(path)).is_ok() { "exists" } else { "missing" }
    }

    /// Follow `segs` down from the directory `under`, a name at a time, by the fold. A directory
    /// is named by the whole of its name and a file by its name up to the first dot. A file ends
    /// the walk and what follows it is the anchor.
    #[must_use]
    pub fn reach(&self, under: &str, segs: &[&str]) -> Reached {
        let mut dir = self.root.join(under);
        for (i, seg) in segs.iter().enumerate() {
            let last = i + 1 == segs.len();
            let want = folded(seg);
            let mut hits: Vec<(bool, String)> = self.entries(&dir, |e| {
                (e.folded == want).then(|| (e.dir, e.folded.clone()))
            });
            if !last && hits.iter().any(|h| h.0) {
                hits.retain(|h| h.0);
            }
            match hits.len() {
                0 => {
                    return Reached {
                        state:  "missing",
                        anchor: None,
                    };
                },
                1 => {},
                _ => {
                    return Reached {
                        state:  "ambiguous",
                        anchor: None,
                    };
                },
            }
            if !hits[0].0 {
                let anchor = (!last).then(|| segs[i + 1 ..].join("::"));
                return Reached {
                    state: "exists",
                    anchor,
                };
            }
            dir = dir.join(self.real_name(&dir, &want, true));
        }
        Reached {
            state:  "exists",
            anchor: None,
        }
    }

    fn entries<T>(&self, dir: &Path, pick: impl Fn(&Entry) -> Option<T>) -> Vec<T> {
        self.load(dir);
        self.cache
            .borrow()
            .get(dir)
            .map_or_else(Vec::new, |v| v.iter().filter_map(pick).collect())
    }

    /// The name on disk of the directory entry that folds to `want`.
    fn real_name(&self, dir: &Path, want: &str, is_dir: bool) -> String {
        let Ok(read) = fs::read_dir(dir) else { return want.to_string() };
        let mut names: Vec<String> = read
            .filter_map(Result::ok)
            .filter(|e| e.path().is_dir() == is_dir)
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| folded(n) == want)
            .collect();
        names.sort();
        names.into_iter().next().unwrap_or_else(|| want.to_string())
    }

    fn load(&self, dir: &Path) {
        if self.cache.borrow().contains_key(dir) {
            return;
        }
        let mut list = Vec::new();
        if let Ok(read) = fs::read_dir(dir) {
            for e in read.filter_map(Result::ok) {
                let Ok(name) = e.file_name().into_string() else { continue };
                let is_dir = e.path().is_dir();
                let base =
                    if is_dir { name.as_str() } else { name.split('.').next().unwrap_or("") };
                if base.is_empty() {
                    continue;
                }
                list.push(Entry {
                    folded: folded(base),
                    dir:    is_dir,
                });
            }
        }
        self.cache.borrow_mut().insert(dir.to_path_buf(), list);
    }
}
