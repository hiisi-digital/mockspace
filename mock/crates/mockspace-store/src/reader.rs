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

    /// Every tracked file at or under `prefix`, with the blob id of its content, given without the
    /// caller reading any of them; `None` where the store tracks nothing, which is the default.
    /// A store that tracks lists no untracked file here, and the id of a file changes whenever its
    /// content does.
    fn tracked(&self, _prefix: &str) -> Result<Option<BTreeMap<String, Oid>>, StoreError> {
        Ok(None)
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
