//! The contract: a store reads like a directory and writes like a log.

use crate::edit::Edit;
use crate::error::StoreError;
use crate::merge::MergeHook;
use crate::reader::Reader;

/// What a refresh found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Freshness {
    /// The remote was asked and answered with this tip.
    Fetched {
        tip: String,
    },
    /// The remote was asked and has no such ref yet. The store is empty, and
    /// the answer comes from the remote, not from a missing local file.
    Empty,
    /// A backend with nothing to fetch from, such as a directory.
    Local,
}

/// What a write did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// The commit now at the tip, for a backend that keeps history. `None` for
    /// a directory, and for a ref that is still empty after an empty edit.
    pub commit:    Option<String>,
    /// False when the edit changed nothing and no commit was written.
    pub changed:   bool,
    /// Push attempts it took, 1 when nobody else was writing.
    pub attempts:  u32,
    /// False when the push was accepted but the remote could not be asked afterwards whether it
    /// holds the commit. The write stands; the next refresh settles it.
    pub confirmed: bool,
}

/// A place the data of one namespace lives: a directory, or a git ref.
///
/// Reads see the state of the last refresh (a directory has only the current
/// state). A write refreshes first, writes one commit holding the whole edit,
/// and on a ref pushes it with a lease. All of it is plain git and files.
pub trait Store: Reader {
    /// Bring the store up to date with where it is kept. For a ref this is a
    /// fetch, and a failed fetch is an error and never an empty store.
    fn refresh(&self) -> Result<Freshness, StoreError>;

    /// Write `edit` as one step with `message`. When another writer
    /// moves the tip first, `hook` says what the edit becomes on the new tip. The base
    /// is the tip the store held when the call began, which is what the caller's reads saw,
    /// so, on a backend that keeps history, a write after a stale read goes through the hook
    /// too. The directory backend keeps no history and does not call the hook: a lost update
    /// on it is possible, and a caller that needs the guarantee uses the ref backend.
    ///
    /// An edit is whole on a ref, which lands it in one commit or not at all. On a directory an
    /// edit is refused whole or written whole where nothing fails: every file is staged and the
    /// guards of the edit are checked again before the first is renamed into place, so a failure
    /// before that changes nothing a reader sees. A writer outside the store that changes a file
    /// after that second check is not seen; a caller that needs it seen uses the ref backend, which
    /// checks the guards against the tip its commit is built on and pushes with a lease on it.
    /// A failure in the renames leaves each path of the edit as it was or as the edit makes it,
    /// and the error names the paths already changed; a call that is killed there leaves the
    /// same, and returns no error to say so. Nothing is undone and no record is kept, so a
    /// caller that computes its edit from what the files hold finishes a part write by running
    /// again.
    fn apply(
        &self,
        edit: &Edit,
        message: &str,
        hook: &dyn MergeHook,
    ) -> Result<Applied, StoreError>;
}
