//! The write of an edit onto a directory: planned from the disk, staged whole, then renamed.
//!
//! Every changed file is written under a name in flight in its keeping directory before any file
//! of the edit is changed, so a failure while staging changes nothing a reader sees. The guards of
//! the edit are checked again once every file is staged, and a file another writer changed since
//! the first check refuses the write. The renames come after, removals first, and each path goes
//! from as it was to as the edit makes it in one step. No record is kept and nothing is undone: a
//! failure in the renames leaves each path as it was or as the edit makes it and names the paths it
//! changed, and a kill leaves the same.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::{fs, io};

use super::seam::Seam;
use super::{DirStore, TMP_COUNTER, TMP_PREFIX, io_err, prune_empty_dirs, through_links};
use crate::edit::Edit;
use crate::error::StoreError;
use crate::mode::Asked;

/// One step of the renames, in the order they are made.
enum Step {
    /// A file or a link of the edit's removals.
    Remove {
        path: String,
        file: PathBuf,
    },
    /// A directory a put makes a file of, once empty.
    Rmdir(PathBuf),
    /// A directory a put needs.
    Mkdir(PathBuf),
    /// A staged file renamed over where its bytes land.
    In {
        path:   String,
        staged: usize,
    },
}

/// A put's bytes, written under a name in flight and renamed to the target.
struct Staged<'a> {
    name:   PathBuf,
    target: PathBuf,
    bytes:  &'a [u8],
    asked:  Asked,
    /// The bits of the file it replaces, none for a new file.
    base:   Option<u32>,
}

struct Plan<'a> {
    steps:  Vec<Step>,
    staged: Vec<Staged<'a>>,
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// Every directory under `dir`, the deepest first and `dir` last, and every other name under it,
/// a link and a name in flight among them. A link is not followed.
fn under(dir: &Path, dirs: &mut Vec<PathBuf>, names: &mut Vec<PathBuf>) -> Result<(), StoreError> {
    let entries = fs::read_dir(dir).map_err(io_err(format!("reading `{}`", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(io_err(format!("reading `{}`", dir.display())))?;
        if is_real_dir(&entry.path()) {
            under(&entry.path(), dirs, names)?;
        } else {
            names.push(entry.path());
        }
    }
    dirs.push(dir.to_path_buf());
    Ok(())
}

/// The deepest directory at or above `from` that exists and that the edit leaves a directory.
pub(super) fn keeping(from: &Path, gone: &BTreeSet<PathBuf>) -> PathBuf {
    let mut at = from.to_path_buf();
    loop {
        if fs::metadata(&at).is_ok_and(|m| m.is_dir()) && !gone.contains(&at) {
            return at;
        }
        match at.parent() {
            Some(parent) => at = parent.to_path_buf(),
            None => return at,
        }
    }
}

/// The directories the puts of an edit make files of.
struct Taken<'a> {
    /// Every one of them, and every directory under them.
    gone:  BTreeSet<PathBuf>,
    /// Per put, the directories it takes away, the deepest first.
    taken: BTreeMap<&'a str, Vec<PathBuf>>,
}

/// The refusals of the plan, made from a read of the disk alone and before the guards are
/// checked, since a path is refused as invalid before anything else is refused. Nothing is
/// changed.
fn in_the_way<'a>(store: &DirStore, edit: &'a Edit) -> Result<Taken<'a>, StoreError> {
    let removed: BTreeSet<PathBuf> = edit
        .entries()
        .filter(|entry| entry.1.is_none())
        .map(|(path, _)| store.file(path))
        .collect();
    // the directories a put makes a file of, each holding no name the edit does not remove
    let mut gone: BTreeSet<PathBuf> = BTreeSet::new();
    let mut taken: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    for (path, bytes) in edit.entries() {
        if bytes.is_none() {
            continue;
        }
        let own = store.file(path);
        let land = through_links(&own);
        if is_real_dir(&land) {
            // a directory is taken away only where the path on the store leads, so a put whose
            // path has a link on the way to the directory, the last part of it included, is refused
            if fs::canonicalize(&store.root).is_ok_and(|root| {
                lands(&own) != path.split('/').fold(root, |at, part| at.join(part))
            }) {
                return Err(StoreError::InvalidPath {
                    path: path.to_owned(),
                    why:  "is a directory reached through a link",
                });
            }
            let (mut dirs, mut names) = (Vec::new(), Vec::new());
            under(&land, &mut dirs, &mut names)?;
            if names.iter().any(|name| !removed.contains(name)) {
                return Err(StoreError::InvalidPath {
                    path: path.to_owned(),
                    why:  "is a directory holding a name the edit does not remove",
                });
            }
            gone.extend(dirs.iter().cloned());
            taken.insert(path, dirs);
        }
    }
    // bytes that land inside a directory the edit makes a file of, by way of a link in their path,
    // are refused as a put under another put is
    for (path, bytes) in edit.entries() {
        if bytes.is_none() || taken.contains_key(path) {
            continue;
        }
        let landing = lands(&store.file(path));
        if taken
            .keys()
            .any(|over| landing.starts_with(lands(&store.file(over))))
        {
            return Err(StoreError::InvalidPath {
                path: path.to_owned(),
                why:  "its bytes land inside a directory the edit makes a file of",
            });
        }
    }
    Ok(Taken {
        gone,
        taken,
    })
}

/// Where the bytes of a put at `file` land: the path with each link replaced by what it points
/// at, the directories that are not there yet taken as they stand.
fn lands(file: &Path) -> PathBuf {
    let at = through_links(file);
    let mut rest = Vec::new();
    let mut up = at.as_path();
    loop {
        if let Ok(real) = fs::canonicalize(up) {
            return rest.iter().rev().fold(real, |path, name| path.join(name));
        }
        match (up.file_name(), up.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name.to_owned());
                up = parent;
            },
            _ => return at,
        }
    }
}

/// What the write will do, from the disk alone. Nothing is changed.
fn plan<'a>(store: &DirStore, edit: &'a Edit, way: Taken<'_>) -> Result<Plan<'a>, StoreError> {
    let Taken {
        gone,
        taken,
    } = way;
    let mut steps = Vec::new();
    for (path, bytes) in edit.entries() {
        let file = store.file(path);
        if bytes.is_none() && fs::symlink_metadata(&file).is_ok() && !is_real_dir(&file) {
            steps.push(Step::Remove {
                path: path.to_owned(),
                file,
            });
        }
    }
    let mut staged = Vec::new();
    let mut made: BTreeSet<PathBuf> = BTreeSet::new();
    for (path, bytes) in edit.entries() {
        let Some(bytes) = bytes else { continue };
        let asked = edit.asked(path);
        let land = through_links(&store.file(path));
        let base = fs::symlink_metadata(&land)
            .ok()
            .filter(|m| m.is_file())
            .map(|m| m.permissions().mode() & 0o7777);
        // what the file holds, as a read of it says: a file that cannot be read, a link in a cycle
        // among them, fails the write before anything is written
        let holds = match fs::read(&land) {
            Ok(held) => Some(held),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::NotADirectory
                        | io::ErrorKind::IsADirectory
                ) =>
            {
                None
            },
            Err(e) => return Err(io_err(format!("reading `{}`", land.display()))(e)),
        };
        if let Some(bits) = base {
            if asked.bits(bits) == bits && holds.as_deref() == Some(bytes) {
                continue;
            }
        }
        let Some(parent) = land.parent().map(Path::to_path_buf) else {
            return Err(StoreError::InvalidPath {
                path: path.to_owned(),
                why:  "has no directory to be written in",
            });
        };
        // directories are made for the store's own path, never for where a link leads
        if store.file(path).parent() != Some(parent.as_path())
            && !fs::metadata(&parent).is_ok_and(|m| m.is_dir())
        {
            return Err(io_err(format!(
                "writing `{}`, a link leading into a directory that is not there",
                land.display()
            ))(io::ErrorKind::NotFound.into()));
        }
        let keep = keeping(&parent, &gone);
        let mut missing = Vec::new();
        let mut at = parent;
        while at != keep && at.starts_with(&keep) {
            if !made.contains(&at) {
                missing.push(at.clone());
            }
            match at.parent() {
                Some(up) => at = up.to_path_buf(),
                None => break,
            }
        }
        if let Some(dirs) = taken.get(path) {
            steps.extend(dirs.iter().cloned().map(Step::Rmdir));
        }
        for dir in missing.into_iter().rev() {
            made.insert(dir.clone());
            steps.push(Step::Mkdir(dir));
        }
        staged.push(Staged {
            name: keep.join(format!(
                "{TMP_PREFIX}{}-{}",
                std::process::id(),
                TMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            )),
            target: land,
            bytes,
            asked,
            base,
        });
        steps.push(Step::In {
            path:   path.to_owned(),
            staged: staged.len() - 1,
        });
    }
    Ok(Plan {
        steps,
        staged,
    })
}

/// The copy kept before a write, for each file the write changes or removes.
fn keep_copies(plan: &Plan<'_>) -> Result<(), StoreError> {
    for step in &plan.steps {
        if let Step::Remove {
            file,
            ..
        } = step
        {
            crate::kept::keep(file).map_err(io_err(format!(
                "keeping a copy of `{}` before removing it",
                file.display()
            )))?;
        }
    }
    for staged in plan.staged.iter().filter(|s| !is_real_dir(&s.target)) {
        crate::kept::keep(&staged.target).map_err(io_err(format!(
            "keeping a copy of `{}` before writing over it",
            staged.target.display()
        )))?;
    }
    Ok(())
}

/// Takes away every name in flight the write staged and a rename has not taken.
fn drop_staged(plan: &Plan<'_>) {
    for staged in &plan.staged {
        let _ = fs::remove_file(&staged.name);
    }
}

/// The error of a step of the renames: what failed, and each path of the edit already changed.
fn failed(what: &str, at: &Path, source: io::Error, mut changed: Vec<String>) -> StoreError {
    changed.sort();
    let mut context = format!("{what} `{}`", at.display());
    if !changed.is_empty() {
        let names: Vec<String> = changed.iter().map(|path| format!("`{path}`")).collect();
        context.push_str(&format!(
            "; the edit had already changed {}",
            names.join(", ")
        ));
    }
    StoreError::Io {
        context,
        source,
    }
}

/// Writes `edit` onto the directory through `seam`. Whether any file changed.
pub(super) fn apply_with(
    store: &DirStore,
    edit: &Edit,
    seam: &dyn Seam,
) -> Result<bool, StoreError> {
    edit.validate()?;
    edit.check_shape(store)?;
    let way = in_the_way(store, edit)?;
    edit.check_guards(store)?;
    let plan = plan(store, edit, way)?;
    if plan.steps.is_empty() {
        return Ok(false);
    }
    keep_copies(&plan)?;
    for staged in &plan.staged {
        if let Err(e) = seam.stage(&staged.name, staged.bytes, staged.base, staged.asked) {
            drop_staged(&plan);
            return Err(failed("staging", &staged.name, e, Vec::new()));
        }
    }
    if let Err(e) = seam.before_recheck() {
        drop_staged(&plan);
        return Err(failed(
            "before checking the guards again",
            &store.root,
            e,
            Vec::new(),
        ));
    }
    // every guard again, now that every file is staged: a file another writer changed since the
    // first check is refused, and nothing a reader sees has changed
    if let Err(e) = edit.check_guards(store) {
        drop_staged(&plan);
        return Err(e);
    }
    let mut changed: Vec<String> = Vec::new();
    let mut removed: Vec<&Path> = Vec::new();
    for step in &plan.steps {
        let done = match step {
            Step::Remove {
                path,
                file,
            } => {
                match seam.remove_file(file) {
                    Ok(()) => {
                        removed.push(file);
                        Some(path)
                    },
                    // already gone: the edit changed nothing there
                    Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                    Err(e) => return fail_at("removing", file, e, &plan, changed),
                }
            },
            Step::Rmdir(dir) => {
                if let Err(e) = seam.remove_dir(dir) {
                    return fail_at("removing the directory", dir, e, &plan, changed);
                }
                None
            },
            Step::Mkdir(dir) => {
                if let Err(e) = seam.create_dir(dir) {
                    return fail_at("making the directory", dir, e, &plan, changed);
                }
                None
            },
            Step::In {
                path,
                staged,
            } => {
                let staged = &plan.staged[*staged];
                if let Err(e) = seam.rename(&staged.name, &staged.target) {
                    return fail_at("renaming into", &staged.target, e, &plan, changed);
                }
                Some(path)
            },
        };
        changed.extend(done.cloned());
    }
    for file in removed {
        prune_empty_dirs(&store.root, file.parent());
    }
    Ok(true)
}

/// A step of the renames failed: the staged names still there are taken away and the error says
/// which paths the write had changed.
fn fail_at<T>(
    what: &str,
    at: &Path,
    source: io::Error,
    plan: &Plan<'_>,
    changed: Vec<String>,
) -> Result<T, StoreError> {
    drop_staged(plan);
    Err(failed(what, at, source, changed))
}
