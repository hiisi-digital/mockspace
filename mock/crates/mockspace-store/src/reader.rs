//! Reading: the part of a store that a merge hook is also handed.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::StoreError;
use crate::ids::Oid;

/// The members of `all` that are one of `paths`, a parent of one, or under one.
fn about(all: &BTreeSet<String>, paths: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for path in paths {
        for (i, _) in path.match_indices('/') {
            if all.contains(&path[.. i]) {
                out.insert(path[.. i].to_owned());
            }
        }
        if all.contains(*path) {
            out.insert((*path).to_owned());
        }
        let dir = format!("{path}/");
        out.extend(
            all.range(dir.clone() ..)
                .take_while(|e| e.starts_with(&dir))
                .cloned(),
        );
    }
    out
}

/// Read access to one state of a store.
pub trait Reader {
    /// The bytes at `path`, or `None` when there is no file there.
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError>;

    /// Every file path at or under `prefix` (the empty prefix is all of them),
    /// sorted. A prefix names whole components: `a` matches `a/b`, never `ab`. A directory store
    /// also lists an entry that is not a directory but cannot be read, a symlink to nothing, and
    /// `read` gives `None` for it; `snapshot` leaves it out.
    fn list(&self, prefix: &str) -> Result<Vec<String>, StoreError>;

    /// The files at or under `prefix` the store names by the id of their content, each with that
    /// id, given without the caller reading them: the blob ids a commit's tree names. `None` where
    /// the store names none, which is the default, and holds for a directory.
    fn vouched(&self, _prefix: &str) -> Result<Option<BTreeMap<String, Oid>>, StoreError> {
        Ok(None)
    }

    /// A reader of the state the store is in now, which goes on reading that state whatever the
    /// store does after: what a caller that lists and then reads reads through, so its reads are
    /// of the state it listed. `None` where the store has no such state to hold, which is the
    /// default and holds for a directory; a ref gives its fetched tip.
    fn pinned(&self) -> Result<Option<Box<dyn Reader>>, StoreError> {
        Ok(None)
    }

    /// The files at one of `paths`, at a parent of one, or under one: what the check of an edit
    /// asks of the state it is written on, and nothing of the rest of the store. The default is
    /// the listing of the whole store, cut to that; a backend that can look at the paths alone
    /// answers the same set without listing the rest.
    fn files_about(&self, paths: &[&str]) -> Result<BTreeSet<String>, StoreError> {
        let all: BTreeSet<String> = self.list("")?.into_iter().collect();
        Ok(about(&all, paths))
    }

    /// Every file and its bytes, in path order.
    fn snapshot(&self) -> Result<BTreeMap<String, Vec<u8>>, StoreError> {
        let mut out = BTreeMap::new();
        for path in self.list("")? {
            if let Some(bytes) = self.read(&path)? {
                out.insert(path, bytes);
            }
        }
        Ok(out)
    }
}
