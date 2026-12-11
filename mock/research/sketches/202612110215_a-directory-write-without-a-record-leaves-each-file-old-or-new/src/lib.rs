//! A model of a directory write with no record and no undo, outside the store.
//!
//! The write is planned whole from the disk, staged whole in directories the edit leaves
//! directories, checked again, then renamed. A fault before the renames changes nothing a reader
//! sees; a fault in them leaves each path of the edit as it was or as the edit makes it, and the
//! error names the paths already changed. Nothing is left that a later call must read or finish.
//! The edit is assumed to have passed the store's `validate` and `check_against`; neither is
//! modelled here.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The prefix of every name in flight.
pub const TMP: &str = ".sketch-tmp-";
static N: AtomicU64 = AtomicU64::new(0);

fn tmp_name() -> String {
    format!(
        "{TMP}{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

/// The mode an entry asks for: plain, executable, or the mode of the file it replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Plain,
    Exec,
    Kept,
}

/// The one rule of modes: executable adds the bit where the class can read, plain clears it on
/// every class, kept changes nothing; the other bits are those of the file replaced.
pub fn bits(mode: Mode, base: u32) -> u32 {
    match mode {
        Mode::Plain => base & !0o111,
        Mode::Exec => base | ((base & 0o444) >> 2),
        Mode::Kept => base,
    }
}

#[derive(Clone, Debug)]
pub enum Entry {
    Put {
        bytes: Vec<u8>,
        mode:  Mode,
        guard: Option<Option<Vec<u8>>>,
    },
    Remove,
}

#[derive(Clone, Debug, Default)]
pub struct Edit(pub BTreeMap<String, Entry>);

impl Edit {
    pub fn new() -> Self {
        Self::default()
    }

    fn with(mut self, p: &str, e: Entry) -> Self {
        self.0.insert(p.to_owned(), e);
        self
    }

    pub fn put(self, p: &str, b: impl Into<Vec<u8>>) -> Self {
        self.with(p, Entry::Put {
            bytes: b.into(),
            mode:  Mode::Plain,
            guard: None,
        })
    }

    pub fn put_exec(self, p: &str, b: impl Into<Vec<u8>>) -> Self {
        self.with(p, Entry::Put {
            bytes: b.into(),
            mode:  Mode::Exec,
            guard: None,
        })
    }

    pub fn replace(self, p: &str, from: impl Into<Vec<u8>>, to: impl Into<Vec<u8>>) -> Self {
        self.with(p, Entry::Put {
            bytes: to.into(),
            mode:  Mode::Kept,
            guard: Some(Some(from.into())),
        })
    }

    pub fn remove(self, p: &str) -> Self {
        self.with(p, Entry::Remove)
    }
}

/// What a test makes a step do: fail it as the filesystem would, or end the call there as a
/// killed process does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Fail,
    Kill,
}

/// The seam at which a test meets every filesystem step of the write.
pub trait Seam {
    fn at(&self, _step: &'static str) -> Result<(), Fault> {
        Ok(())
    }
    fn before_second_check(&self, _root: &Path) {}
}

/// No fault anywhere.
pub struct Clean;
impl Seam for Clean {}

/// Counts the steps and faults the `n`th, counted from 1.
pub struct At {
    pub n:     usize,
    pub fault: Fault,
    count:     Cell<usize>,
}

impl At {
    pub fn only(n: usize, fault: Fault) -> Self {
        Self {
            n,
            fault,
            count: Cell::new(0),
        }
    }

    pub fn never() -> Self {
        Self::only(usize::MAX, Fault::Fail)
    }

    pub fn count(&self) -> usize {
        self.count.get()
    }
}

impl Seam for At {
    fn at(&self, _step: &'static str) -> Result<(), Fault> {
        let n = self.count.get() + 1;
        self.count.set(n);
        if n == self.n { Err(self.fault) } else { Ok(()) }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// Guarded paths whose file is not the one the edit was computed from.
    Moved(Vec<String>),
    /// A path a put makes a file is a directory holding a name the edit does not remove.
    Holds(String),
    /// A step failed. `changed` are the paths of the edit already as the edit makes them; every
    /// other path of the edit is as it was.
    Io {
        step:    &'static str,
        changed: Vec<String>,
    },
    /// The call ended at a step as a killed process would.
    Killed,
}

enum Step {
    Remove {
        path: String,
        file: PathBuf,
    },
    Rmdir(PathBuf),
    Mkdir(PathBuf),
    In {
        path:   String,
        staged: usize,
    },
}

struct Staged {
    path:   PathBuf,
    target: PathBuf,
    bytes:  Vec<u8>,
    mode:   Mode,
    base:   Option<u32>,
}

fn exists(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok()
}

fn is_real_dir(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}

fn file_of(root: &Path, path: &str) -> PathBuf {
    path.split('/')
        .fold(root.to_path_buf(), |p, part| p.join(part))
}

/// The file a write lands in: each link replaced by what it points at.
fn through_links(file: &Path) -> PathBuf {
    let mut at = file.to_path_buf();
    for _ in 0 .. 40 {
        match fs::read_link(&at) {
            Ok(to) => at = at.parent().map_or(to.clone(), |p| p.join(&to)),
            Err(_) => return at,
        }
    }
    file.to_path_buf()
}

/// Every directory under `dir`, the deepest first, then `dir`, and every other name under it;
/// links are not followed.
fn under(dir: &Path, dirs: &mut Vec<PathBuf>, names: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if is_real_dir(&e.path()) {
                under(&e.path(), dirs, names);
            } else {
                names.push(e.path());
            }
        }
    }
    dirs.push(dir.to_path_buf());
}

/// The deepest directory at or above `from` that exists and that the edit leaves a directory.
fn keeping(from: &Path, gone: &BTreeSet<PathBuf>) -> PathBuf {
    let mut at = from.to_path_buf();
    loop {
        if fs::metadata(&at).is_ok_and(|m| m.is_dir()) && !gone.contains(&at) {
            return at;
        }
        match at.parent() {
            Some(p) => at = p.to_path_buf(),
            None => return at,
        }
    }
}

struct Plan {
    steps:  Vec<Step>,
    staged: Vec<Staged>,
}

fn plan(root: &Path, edit: &Edit) -> Result<Plan, ApplyError> {
    let removed: BTreeSet<PathBuf> = edit
        .0
        .iter()
        .filter(|(_, e)| matches!(e, Entry::Remove))
        .map(|(p, _)| file_of(root, p))
        .collect();
    // directories a put makes a file, each holding nothing the edit does not remove
    let mut gone = BTreeSet::new();
    let mut rmdirs: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    for (p, e) in &edit.0 {
        if let Entry::Put {
            ..
        } = e
        {
            let land = through_links(&file_of(root, p));
            if is_real_dir(&land) {
                let (mut dirs, mut names) = (Vec::new(), Vec::new());
                under(&land, &mut dirs, &mut names);
                if !cfg!(feature = "no_directory_check")
                    && names.iter().any(|n| !removed.contains(n))
                {
                    return Err(ApplyError::Holds(p.clone()));
                }
                gone.extend(dirs.iter().cloned());
                rmdirs.insert(p, dirs);
            }
        }
    }
    let mut steps = Vec::new();
    for (p, e) in &edit.0 {
        if let Entry::Remove = e {
            let file = file_of(root, p);
            if exists(&file) && !is_real_dir(&file) {
                steps.push(Step::Remove {
                    path: p.clone(),
                    file,
                });
            }
        }
    }
    let mut staged = Vec::new();
    let mut made = BTreeSet::new();
    for (p, e) in &edit.0 {
        let Entry::Put {
            bytes,
            mode,
            ..
        } = e
        else {
            continue;
        };
        let land = through_links(&file_of(root, p));
        let now = fs::symlink_metadata(&land).ok().filter(|m| m.is_file());
        let base = now.as_ref().map(|m| m.permissions().mode() & 0o7777);
        if let Some(b) = base {
            if fs::read(&land).ok().as_deref() == Some(&bytes[..]) && bits(*mode, b) == b {
                continue;
            }
        }
        let parent = land.parent().unwrap().to_path_buf();
        let keep = if cfg!(feature = "stage_beside_target") {
            parent.clone()
        } else {
            keeping(&parent, &gone)
        };
        let mut missing = Vec::new();
        let mut at = parent.clone();
        while at != keep && at.starts_with(&keep) {
            if !made.contains(&at) {
                missing.push(at.clone());
            }
            at = at.parent().unwrap().to_path_buf();
        }
        if let Some(dirs) = rmdirs.get(p.as_str()) {
            steps.extend(dirs.iter().cloned().map(Step::Rmdir));
        }
        for d in missing.into_iter().rev() {
            made.insert(d.clone());
            steps.push(Step::Mkdir(d));
        }
        staged.push(Staged {
            path: keep.join(tmp_name()),
            target: land,
            bytes: bytes.clone(),
            mode: *mode,
            base,
        });
        steps.push(Step::In {
            path:   p.clone(),
            staged: staged.len() - 1,
        });
    }
    Ok(Plan {
        steps,
        staged,
    })
}

fn moved(root: &Path, edit: &Edit) -> Vec<String> {
    let mut out = Vec::new();
    for (p, e) in &edit.0 {
        if let Entry::Put {
            guard: Some(want),
            ..
        } = e
        {
            if fs::read(through_links(&file_of(root, p))).ok() != *want {
                out.push(p.clone());
            }
        }
    }
    out
}

/// Writes one staged file in its mode.
fn stage(s: &Staged) -> std::io::Result<()> {
    if cfg!(feature = "stage_beside_target") {
        fs::create_dir_all(s.path.parent().unwrap())?;
    }
    fs::write(&s.path, &s.bytes)?;
    let base = match s.base {
        Some(b) => b,
        None => fs::metadata(&s.path)?.permissions().mode() & 0o7777,
    };
    fs::set_permissions(&s.path, fs::Permissions::from_mode(bits(s.mode, base)))
}

/// Takes away every staged name still there, unless the feature that keeps them is on.
fn drop_staged(staged: &[Staged]) {
    if !cfg!(feature = "keep_staged_on_failure") {
        for s in staged {
            let _ = fs::remove_file(&s.path);
        }
    }
}

fn prune(root: &Path, mut dir: Option<&Path>) {
    while let Some(d) = dir {
        if d == root || fs::remove_dir(d).is_err() {
            return;
        }
        dir = d.parent();
    }
}

/// A fault at the seam: a kill ends the call at once, a failure is returned to put away.
fn gate(seam: &dyn Seam, step: &'static str) -> Result<Result<(), &'static str>, ApplyError> {
    match seam.at(step) {
        Ok(()) => Ok(Ok(())),
        Err(Fault::Fail) => Ok(Err(step)),
        Err(Fault::Kill) => Err(ApplyError::Killed),
    }
}

/// Writes `edit` under `root`. `Ok(false)` when nothing changed.
pub fn apply(root: &Path, edit: &Edit, seam: &dyn Seam) -> Result<bool, ApplyError> {
    fs::create_dir_all(root).unwrap();
    let m = moved(root, edit);
    if !m.is_empty() {
        return Err(ApplyError::Moved(m));
    }
    let plan = plan(root, edit)?;
    if plan.steps.is_empty() {
        return Ok(false);
    }
    // staging: nothing a reader sees changes, and no directory is made
    if !cfg!(feature = "write_as_it_goes") {
        for s in &plan.staged {
            let r = gate(seam, "stage")?.and_then(|()| stage(s).map_err(|_| "stage"));
            if let Err(step) = r {
                drop_staged(&plan.staged);
                return Err(ApplyError::Io {
                    step,
                    changed: Vec::new(),
                });
            }
        }
    }
    seam.before_second_check(root);
    if !cfg!(feature = "no_second_check") {
        let m = moved(root, edit);
        if !m.is_empty() {
            drop_staged(&plan.staged);
            return Err(ApplyError::Moved(m));
        }
    }
    // the renames: each path goes from as it was to as the edit makes it in one step
    let mut changed = Vec::new();
    let mut removed = Vec::new();
    for step in &plan.steps {
        let r = match step {
            Step::Remove {
                path,
                file,
            } => {
                gate(seam, "remove")?
                    .and_then(|()| fs::remove_file(file).map_err(|_| "remove"))
                    .map(|()| {
                        changed.push(path.clone());
                        removed.push(file.clone());
                    })
            },
            Step::Rmdir(d) => {
                gate(seam, "rmdir")?.and_then(|()| fs::remove_dir(d).map_err(|_| "rmdir"))
            },
            Step::Mkdir(d) => {
                gate(seam, "mkdir")?.and_then(|()| fs::create_dir(d).map_err(|_| "mkdir"))
            },
            Step::In {
                path,
                staged,
            } => {
                let s = &plan.staged[*staged];
                let mut r = Ok(());
                if cfg!(feature = "write_as_it_goes") {
                    r = gate(seam, "stage")?.and_then(|()| stage(s).map_err(|_| "stage"));
                }
                if r.is_ok() {
                    r = gate(seam, "rename-in")?
                        .and_then(|()| fs::rename(&s.path, &s.target).map_err(|_| "rename-in"));
                }
                r.map(|()| changed.push(path.clone()))
            },
        };
        if let Err(step) = r {
            drop_staged(&plan.staged);
            changed.sort();
            return Err(ApplyError::Io {
                step,
                changed,
            });
        }
    }
    for f in &removed {
        prune(root, f.parent());
    }
    Ok(true)
}
