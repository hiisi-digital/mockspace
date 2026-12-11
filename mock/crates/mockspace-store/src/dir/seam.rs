//! The filesystem steps of the directory write, each made through one seam.
//!
//! The write never touches the filesystem but through a [`Seam`], so a test can fail a named
//! step, or end the call at one as a kill would, and see what the write leaves. The one
//! implementation outside the tests, [`Fs`], does the step.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::{fs, io};

use crate::mode::with_exec_bit;

/// The steps of the write, each one call.
pub(super) trait Seam {
    /// Writes `bytes` at `at`, a name in flight, in the mode the one rule gives from `base`, the
    /// bits of the file it will replace, or from the bits a new file gets where there is none.
    fn stage(&self, at: &Path, bytes: &[u8], base: Option<u32>, exec: bool) -> io::Result<()>;

    /// Removes a file or a link.
    fn remove_file(&self, at: &Path) -> io::Result<()>;

    /// Removes an empty directory.
    fn remove_dir(&self, at: &Path) -> io::Result<()>;

    /// Makes one directory, whose parent is there.
    fn create_dir(&self, at: &Path) -> io::Result<()>;

    /// Renames `from` over `to`, which a file may stand at.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The filesystem.
pub(super) struct Fs;

impl Seam for Fs {
    fn stage(&self, at: &Path, bytes: &[u8], base: Option<u32>, exec: bool) -> io::Result<()> {
        fs::write(at, bytes)?;
        let base = match base {
            Some(bits) => bits,
            None => fs::metadata(at)?.permissions().mode() & 0o7777,
        };
        fs::set_permissions(at, fs::Permissions::from_mode(with_exec_bit(base, exec)))
    }

    fn remove_file(&self, at: &Path) -> io::Result<()> {
        fs::remove_file(at)
    }

    fn remove_dir(&self, at: &Path) -> io::Result<()> {
        fs::remove_dir(at)
    }

    fn create_dir(&self, at: &Path) -> io::Result<()> {
        fs::create_dir(at)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}
