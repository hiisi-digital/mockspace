//! Reading: the part of a store that a merge hook is also handed.

use std::collections::BTreeMap;

use crate::error::StoreError;
use crate::ids::Oid;

/// Read access to one state of a store.
pub trait Reader {
    /// The bytes at `path`, or `None` when there is no file there.
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError>;

    /// Every file path at or under `prefix` (the empty prefix is all of them),
    /// sorted. A prefix names whole components: `a` matches `a/b`, never `ab`. A directory store
    /// also lists an entry that is not a directory but cannot be read, a symlink to nothing, and
    /// `read` gives `None` for it; `snapshot` leaves it out.
    fn list(&self, prefix: &str) -> Result<Vec<String>, StoreError>;

    /// The files at or under `prefix` the store vouches for by the id of their content, each with
    /// that id, given without the caller reading them; `None` where it vouches for none, which is
    /// the default. A file listed and not here is a file like any other, with no id to say it has
    /// not changed.
    fn vouched(&self, _prefix: &str) -> Result<Option<BTreeMap<String, Oid>>, StoreError> {
        Ok(None)
    }

    /// For each of `claims`, whether its bytes are the content of its id. A store that cannot
    /// tell answers no to every claim, which is the default.
    fn confirm(&self, claims: &[(&Oid, &[u8])]) -> Result<Vec<bool>, StoreError> {
        Ok(vec![false; claims.len()])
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
