//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The renames of a transition, none of which can write over a file.
//!
//! A transition plans every rename and checks the plan before the first is made: no target exists,
//! no two renames share one. Each rename is then one call the system refuses where the target
//! exists. Where one fails, the ones done are moved back in reverse order, and where moving one
//! back fails as well, every file is named with where its text is. Every rename goes through
//! [`Renamer`], the one seam a test makes fail.

use std::io;

use super::*;

/// One rename of a file to a name, which is never made over a file that exists.
pub trait Renamer {
    /// Move `from` to `to`, refusing with `AlreadyExists` where `to` exists.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The system's own refusing rename.
pub struct NoReplace;

impl Renamer for NoReplace {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        rename_or_fall_back(rename_by_the_system, from, to)
    }
}

/// The rename `call` makes, or, where it answers that it is not offered, a hard link and a removal
/// in its place. Any other answer, a target in the way included, is the call's own.
pub(crate) fn rename_or_fall_back(
    call: impl FnOnce(&Path, &Path) -> io::Result<()>,
    from: &Path,
    to: &Path,
) -> io::Result<()> {
    match call(from, to) {
        Err(e) if the_call_is_not_offered(&e) => link_then_remove(from, to),
        other => other,
    }
}

/// A hard link to the new name, then the old name removed. The link refuses an existing target the
/// same way, and a process killed between the two leaves the text under both names and loses none.
pub(crate) fn link_then_remove(from: &Path, to: &Path) -> io::Result<()> {
    link_then(from, to, |old| fs::remove_file(old))
}

/// The link to the new name, then `remove` of the old one. Where the link is made and the removal
/// fails, the error says so, for the text then stands under both names.
pub(crate) fn link_then(
    from: &Path,
    to: &Path,
    remove: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    fs::hard_link(from, to)?;
    remove(from).map_err(|e| io::Error::new(e.kind(), TextUnderBothNames(e)))
}

/// The failure of a fallback rename whose link was made and whose removal of the old name was not.
#[derive(Debug)]
struct TextUnderBothNames(io::Error);

impl std::fmt::Display for TextUnderBothNames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the link was made but the old name was not removed: {}",
            self.0
        )
    }
}

impl std::error::Error for TextUnderBothNames {}

/// Whether a rename failed after its link was made, so the text stands under both names.
fn stands_under_both_names(why: &io::Error) -> bool {
    why.get_ref()
        .is_some_and(|inner| inner.is::<TextUnderBothNames>())
}

/// Whether a refusal says the filesystem or system has no such call (`ENOSYS` and `ENOTSUP` read as
/// unsupported, `EINVAL` for a flag the filesystem lacks as invalid input), as against the target
/// being in the way or any other failure.
pub(crate) fn the_call_is_not_offered(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
    )
}

/// Linux on the two C libraries whose `libc` crate numbers the call for every architecture it
/// serves: glibc and musl. The crate declares the wrapper `renameat2` for glibc only, so the call
/// is made by its number, which both declare. Any other Linux environment takes the fallback.
#[cfg(all(target_os = "linux", any(target_env = "gnu", target_env = "musl")))]
fn rename_by_the_system(from: &Path, to: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let from = CString::new(from.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a path holds a NUL"))?;
    let to = CString::new(to.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a path holds a NUL"))?;
    // SAFETY: two valid NUL-terminated paths, resolved against the working directory, and the
    // arguments `renameat2` takes, in its order.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(target_os = "macos")]
fn rename_by_the_system(from: &Path, to: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let from = CString::new(from.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a path holds a NUL"))?;
    let to = CString::new(to.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a path holds a NUL"))?;
    // SAFETY: two valid NUL-terminated paths.
    let rc = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    if rc == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(target_os = "windows")]
fn rename_by_the_system(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }
    let wide = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain(Some(0)).collect() };
    let (from, to) = (wide(from), wide(to));
    // SAFETY: two NUL-terminated wide paths; no flags, so `MOVEFILE_REPLACE_EXISTING` is not set
    // and an existing target is refused.
    let rc = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) };
    if rc != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(any(
    all(target_os = "linux", any(target_env = "gnu", target_env = "musl")),
    target_os = "macos",
    target_os = "windows"
)))]
fn rename_by_the_system(from: &Path, to: &Path) -> io::Result<()> {
    link_then_remove(from, to)
}

/// Every rename of a transition, checked: no target exists and no two renames share one. Made only
/// by [`RenamePlan::check`].
pub struct RenamePlan {
    dir:   PathBuf,
    moves: Vec<(String, String)>,
}

impl RenamePlan {
    /// The plan of renaming each `(from, to)` pair of file names in `dir`, or the file in the way.
    pub(crate) fn check(dir: &Path, moves: Vec<(String, String)>) -> Result<Self, String> {
        for (i, (from, to)) in moves.iter().enumerate() {
            if dir.join(to).symlink_metadata().is_ok() {
                return Err(format!(
                    "{to} already exists, so {from} cannot be renamed to it; nothing is moved"
                ));
            }
            if let Some((other, _)) = moves[.. i].iter().find(|(_, t)| t == to) {
                return Err(format!(
                    "{other} and {from} would both be renamed to {to}; nothing is moved"
                ));
            }
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            moves,
        })
    }

    /// Make every rename through `renamer`. On a failure the ones done are moved back in reverse
    /// order, and where moving one back fails as well the error names every file of the plan with
    /// where its text is.
    pub(crate) fn apply(&self, renamer: &dyn Renamer) -> Result<(), String> {
        for (i, (from, to)) in self.moves.iter().enumerate() {
            let Err(why) = renamer.rename(&self.dir.join(from), &self.dir.join(to)) else {
                continue;
            };
            let mut stuck = Vec::new();
            for (j, (back_from, back_to)) in self.moves[.. i].iter().enumerate().rev() {
                if let Err(e) = renamer.rename(&self.dir.join(back_to), &self.dir.join(back_from)) {
                    stuck.push((j, e));
                }
            }
            let both = stands_under_both_names(&why);
            if stuck.is_empty() && both {
                return Err(format!(
                    "rename {from} → {to}: {why}; the text now stands under both names, {from} and {to}; the {i} renames made before it are moved back"
                ));
            }
            if stuck.is_empty() {
                return Err(format!(
                    "rename {from} → {to}: {why}; the {i} renames made before it are moved back, nothing is changed"
                ));
            }
            return Err(self.where_the_texts_are(i, &why, &stuck));
        }
        Ok(())
    }

    /// The report of a rename that failed with moving back failing too: every file of the plan
    /// and where its text is.
    fn where_the_texts_are(
        &self,
        at: usize,
        why: &io::Error,
        stuck: &[(usize, io::Error)],
    ) -> String {
        let mut said = format!(
            "rename {} → {}: {why}, and moving back failed for {} of the {at} done; every text and where it is:",
            self.moves[at].0,
            self.moves[at].1,
            stuck.len()
        );
        for (j, (from, to)) in self.moves.iter().enumerate() {
            let line = match stuck.iter().find(|(k, _)| *k == j) {
                Some((_, e)) => {
                    format!("{to} holds the text of {from} (moving it back failed: {e})")
                },
                None if j == at && stands_under_both_names(why) => {
                    format!("{from} and {to} both hold its text")
                },
                None => format!("{from} holds its own text"),
            };
            said.push_str("\n  ");
            said.push_str(&line);
        }
        said
    }
}

/// The renames of one transition, collected, numbered and checked, then made together.
pub(crate) struct Transition {
    dir:   PathBuf,
    known: Vec<ParsedChangelist>,
    steps: Vec<(String, String)>,
}

impl Transition {
    /// A transition over the round in `dir`, whose changelists are read now so the numbers of the
    /// deprecated ones are taken from them.
    pub(crate) fn over(dir: &Path) -> Self {
        Self {
            dir:   dir.to_path_buf(),
            known: changelist_helpers::find_changelists(&reading_of(dir).view(), dir),
            steps: Vec::new(),
        }
    }

    /// Rename `cl` to `status`, and say which step it is.
    pub(crate) fn set(&mut self, cl: &ParsedChangelist, status: ClStatus) -> usize {
        let name = cl.name().with_status(status);
        self.steps.push((cl.name().file_name(), name.file_name()));
        self.known.push(name.into());
        self.steps.len() - 1
    }

    /// Rename `cl` to the next deprecated name of its kind, which counts every deprecated name of
    /// the kind in the round and those this transition already gave.
    pub(crate) fn deprecate(&mut self, cl: &ParsedChangelist) -> Result<usize, String> {
        let no = changelist_helpers::next_deprecation_no(&self.known, cl.name().kind())
            .ok_or_else(|| format!("no deprecated number is left for {}", cl.name()))?;
        Ok(self.set(cl, ClStatus::Deprecated(no)))
    }

    /// Check the plan and make every rename, in the order the steps were added.
    pub(crate) fn run(self) -> Result<Vec<RenameResult>, String> {
        self.run_through(&NoReplace)
    }

    /// [`Transition::run`] through `renamer`.
    pub(crate) fn run_through(self, renamer: &dyn Renamer) -> Result<Vec<RenameResult>, String> {
        let plan = RenamePlan::check(&self.dir, self.steps.clone())?;
        plan.apply(renamer)?;
        Ok(self
            .steps
            .into_iter()
            .map(|(old, new)| {
                RenameResult {
                    old_path: self.dir.join(old),
                    new_path: self.dir.join(&new),
                    new_name: new,
                }
            })
            .collect())
    }
}
