//! An edit: the set of files one write puts or removes.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::StoreError;
use crate::mode::Asked;
use crate::path::validate_path;
use crate::splice::Splice;

/// What a guarded entry says of the file at its path: it holds exactly these bytes, or it is
/// absent. The whole bytes are compared, since the edit was computed from the whole file and the
/// store does not merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Guard {
    Holds(Vec<u8>),
    Absent,
}

/// How a guarded file is not as its guard says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drift {
    /// The file is there and holds other bytes.
    Changed,
    /// The guard says the file holds bytes and it is not there.
    Gone,
    /// The guard says the file is absent and it is there.
    Appeared,
}

/// One path of an edit: the bytes to put or `None` to remove, the mode a put asks for, and the
/// guard where the entry has one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    bytes: Option<Vec<u8>>,
    asked: Asked,
    guard: Option<Guard>,
}

/// Files to put or remove, keyed by store path. A later unguarded call on a path replaces an
/// earlier unguarded one; a guarded entry is the only entry of its path, and a path given twice
/// where one of the two is guarded makes the edit invalid.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Edit {
    files: BTreeMap<String, Entry>,
    /// The paths given twice where one of the entries is guarded.
    twice: BTreeSet<String>,
}

impl Edit {
    pub fn new() -> Self {
        Self::default()
    }

    fn entry(mut self, path: String, entry: Entry) -> Self {
        let guarded = |e: &Entry| e.guard.is_some();
        if self
            .files
            .get(&path)
            .is_some_and(|old| guarded(old) || guarded(&entry))
        {
            self.twice.insert(path.clone());
        }
        self.files.insert(path, entry);
        self
    }

    /// Put `bytes` at `path`.
    pub fn put(self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        self.entry(path.into(), Entry {
            bytes: Some(bytes.into()),
            asked: Asked::Plain,
            guard: None,
        })
    }

    /// Put `bytes` at `path` as an executable file.
    pub fn put_exec(self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        self.entry(path.into(), Entry {
            bytes: Some(bytes.into()),
            asked: Asked::Executable,
            guard: None,
        })
    }

    /// Put `to` at `path`, where the file holds exactly `from`: the write is refused, naming the
    /// path, where it holds other bytes or is gone. The file keeps the mode it has on the state
    /// the edit is written on.
    pub fn replace(
        self,
        path: impl Into<String>,
        from: impl Into<Vec<u8>>,
        to: impl Into<Vec<u8>>,
    ) -> Self {
        self.entry(path.into(), Entry {
            bytes: Some(to.into()),
            asked: Asked::Kept,
            guard: Some(Guard::Holds(from.into())),
        })
    }

    /// Put `bytes` at `path`, where there is no file: the write is refused, naming the path, where
    /// one has appeared. The file is plain.
    pub fn create(self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        self.entry(path.into(), Entry {
            bytes: Some(bytes.into()),
            asked: Asked::Plain,
            guard: Some(Guard::Absent),
        })
    }

    /// Remove the file at `path`, where it holds exactly `from`.
    pub fn remove_holding(self, path: impl Into<String>, from: impl Into<Vec<u8>>) -> Self {
        self.entry(path.into(), Entry {
            bytes: None,
            asked: Asked::Plain,
            guard: Some(Guard::Holds(from.into())),
        })
    }

    /// The ranges of a splice, as a replace of the whole file guarded by the bytes the splice was
    /// computed from. A splice with no range adds no entry. Two splices of one file in one edit,
    /// or a splice and any other entry on its path, make the edit invalid: the ranges of one file
    /// found twice are added to one splice.
    pub fn splice(self, splice: Splice) -> Self {
        if splice.is_empty() {
            return self;
        }
        let (path, base, bytes) = splice.into_parts();
        self.replace(path, base, bytes)
    }

    /// The guard of the entry at `path`, none for an entry with no guard and for no entry.
    pub fn guard(&self, path: &str) -> Option<&Guard> {
        self.files.get(path).and_then(|e| e.guard.as_ref())
    }

    /// Whether the put at `path` is executable.
    pub fn is_exec(&self, path: &str) -> bool {
        self.asked(path) == Asked::Executable
    }

    /// The mode the entry at `path` asks for, plain for a path that is no entry.
    pub(crate) fn asked(&self, path: &str) -> Asked {
        self.files.get(path).map_or(Asked::Plain, |e| e.asked)
    }

    /// Remove the file at `path`. Removing a file that is not there is not an error.
    pub fn remove(self, path: impl Into<String>) -> Self {
        self.entry(path.into(), Entry {
            bytes: None,
            asked: Asked::Plain,
            guard: None,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The entries in path order.
    pub fn entries(&self) -> impl Iterator<Item = (&str, Option<&[u8]>)> {
        self.files
            .iter()
            .map(|(p, e)| (p.as_str(), e.bytes.as_deref()))
    }

    /// Every path must be a valid store path, no path may be given twice where one of the entries
    /// is guarded, and no put may lie under another put (a file and a directory of one name).
    pub fn validate(&self) -> Result<(), StoreError> {
        for path in self.files.keys() {
            validate_path(path)?;
        }
        if let Some(path) = self.twice.iter().next() {
            return Err(StoreError::InvalidPath {
                path: path.clone(),
                why:  "is given twice in one edit, and one of the entries is guarded",
            });
        }
        let put = |path: &str| {
            matches!(
                self.files.get(path),
                Some(Entry {
                    bytes: Some(_),
                    ..
                })
            )
        };
        let paths: Vec<&String> = self.files.keys().collect();
        for (i, a) in paths.iter().enumerate() {
            for b in &paths[i + 1 ..] {
                if put(a) && put(b) && b.starts_with(a.as_str()) && b[a.len() ..].starts_with('/') {
                    return Err(StoreError::InvalidPath {
                        path: (*b).clone(),
                        why:  "lies under another path of the same edit",
                    });
                }
            }
        }
        Ok(())
    }
}

impl Edit {
    /// The edit against the state it is to be written on: a file may not be put where a
    /// directory of files stands, nor below a path that is a file, unless the same edit
    /// removes what is in the way. Both backends refuse the same edits, a path beginning with a
    /// double quote included. The state is asked once, about the paths of the puts only, so what
    /// it costs follows the edit. Then each guard is compared with the state, and every guarded
    /// path that does not hold is named.
    pub fn check_against(&self, base: &dyn crate::reader::Reader) -> Result<(), StoreError> {
        self.check_shape(base)?;
        self.check_guards(base)
    }

    /// The refusals of `check_against` that are about where the entries lie, before the guards.
    pub(crate) fn check_shape(&self, base: &dyn crate::reader::Reader) -> Result<(), StoreError> {
        let puts: Vec<&str> = self
            .files
            .iter()
            .filter(|(_, e)| e.bytes.is_some())
            .map(|(path, _)| path.as_str())
            .collect();
        let existing = base.files_about(&puts)?;
        let removed = |p: &str| {
            matches!(
                self.files.get(p),
                Some(Entry {
                    bytes: None,
                    ..
                })
            )
        };
        let clash = |path: &str, why| {
            Err(StoreError::InvalidPath {
                path: path.to_owned(),
                why,
            })
        };
        for (path, entry) in &self.files {
            if entry.bytes.is_none() {
                continue;
            }
            for (i, _) in path.match_indices('/') {
                let ancestor = &path[.. i];
                if existing.contains(ancestor) && !removed(ancestor) {
                    return clash(path, "a parent of it is a file");
                }
            }
            let dir = format!("{path}/");
            if existing
                .range(dir.clone() ..)
                .take_while(|e| e.starts_with(&dir))
                .any(|e| !removed(e))
            {
                return clash(path, "it is a directory holding files");
            }
        }
        Ok(())
    }

    /// Each guard against the state the edit is written on, by the whole bytes the file holds
    /// there. Every guarded path that does not hold is named, in path order, as changed, gone or
    /// appeared.
    pub(crate) fn check_guards(&self, base: &dyn crate::reader::Reader) -> Result<(), StoreError> {
        let mut files = Vec::new();
        for (path, entry) in &self.files {
            let Some(guard) = &entry.guard else { continue };
            let drift = match (guard, base.read(path)?) {
                (Guard::Holds(want), Some(held)) if *want == held => None,
                (Guard::Holds(_), Some(_)) => Some(Drift::Changed),
                (Guard::Holds(_), None) => Some(Drift::Gone),
                (Guard::Absent, None) => None,
                (Guard::Absent, Some(_)) => Some(Drift::Appeared),
            };
            if let Some(drift) = drift {
                files.push((path.clone(), drift));
            }
        }
        if files.is_empty() {
            Ok(())
        } else {
            Err(StoreError::Moved {
                files,
            })
        }
    }
}
