//! A model of a directory write as the design of the store states it, outside the store.
//!
//! The write is planned whole from the disk, recorded, staged, checked again, then renamed:
//! every staged file and every file a put replaces or a removal takes away is kept on the disk
//! in a directory the edit leaves a directory, so a failed step and a killed call are both put
//! back from what the disk holds, never from memory. The edit is assumed to have passed the
//! store's `validate` and `check_against`; neither is modelled here.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The prefix of every file in flight: staged, kept aside, or the record of a call.
pub const TMP: &str = ".sketch-tmp-";
const RECORD: &str = ".sketch-tmp-edit-";
static N: AtomicU64 = AtomicU64::new(0);

fn tmp_name(kind: &str) -> String {
    format!(
        "{TMP}{kind}-{}-{}",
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
/// killed process does, with nothing put back.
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

/// Counts the steps and faults every one from the `from`th to the `to`th, both counted from 1.
pub struct At {
    pub from:  usize,
    pub to:    usize,
    pub fault: Fault,
    count:     Cell<usize>,
}

impl At {
    pub fn only(n: usize, fault: Fault) -> Self {
        Self {
            from: n,
            to: n,
            fault,
            count: Cell::new(0),
        }
    }

    pub fn from_on(n: usize) -> Self {
        Self {
            from:  n,
            to:    usize::MAX,
            fault: Fault::Fail,
            count: Cell::new(0),
        }
    }

    pub fn never() -> Self {
        Self {
            from:  usize::MAX,
            to:    usize::MAX,
            fault: Fault::Fail,
            count: Cell::new(0),
        }
    }

    pub fn count(&self) -> usize {
        self.count.get()
    }
}

impl Seam for At {
    fn at(&self, _step: &'static str) -> Result<(), Fault> {
        let n = self.count.get() + 1;
        self.count.set(n);
        if (self.from ..= self.to).contains(&n) { Err(self.fault) } else { Ok(()) }
    }
}

#[derive(Debug)]
pub enum ApplyError {
    /// Guarded paths whose file is not the one the edit was computed from.
    Moved(Vec<String>),
    /// A step failed; everything was put back but what `not_put_back` names.
    Io {
        step:         &'static str,
        not_put_back: Vec<String>,
    },
    /// The call ended at a step as a killed process would.
    Killed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    /// A removal: the file, or the link, is renamed aside into a directory the edit keeps.
    Aside {
        from: PathBuf,
        to:   PathBuf,
    },
    /// A directory a put replaces with a file, emptied by the edit's removals.
    Rmdir(PathBuf),
    /// A directory a put needs and that is not there.
    Mkdir(PathBuf),
    /// A staged file renamed over its target; `aside` is a hard link of the file it replaces.
    In {
        staged: PathBuf,
        target: PathBuf,
        aside:  Option<PathBuf>,
    },
}

struct Staged {
    path:   PathBuf,
    target: PathBuf,
    bytes:  Vec<u8>,
    mode:   Mode,
    base:   Option<u32>,
}

#[derive(Default)]
struct Plan {
    steps:  Vec<Step>,
    staged: Vec<Staged>,
    links:  Vec<(PathBuf, PathBuf)>,
    /// Every name in flight, removed at the end whatever happened.
    names:  Vec<PathBuf>,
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

/// Every directory under `dir`, the deepest first, then `dir`; links are not followed.
fn dirs_under(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if is_real_dir(&e.path()) {
                dirs_under(&e.path(), out);
            }
        }
    }
    out.push(dir.to_path_buf());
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

fn plan(root: &Path, edit: &Edit) -> Plan {
    let mut plan = Plan::default();
    // directories that a put makes a file, each with the directories under it
    let mut gone = BTreeSet::new();
    let mut rmdirs: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    for (p, e) in &edit.0 {
        if let Entry::Put {
            ..
        } = e
        {
            let land = through_links(&file_of(root, p));
            if is_real_dir(&land) {
                let mut dirs = Vec::new();
                dirs_under(&land, &mut dirs);
                gone.extend(dirs.iter().cloned());
                rmdirs.insert(p, dirs);
            }
        }
    }
    // removals first, so a directory a put needs is empty of them
    for (p, e) in &edit.0 {
        if let Entry::Remove = e {
            let file = file_of(root, p);
            if exists(&file) && !is_real_dir(&file) {
                let to = keeping(file.parent().unwrap(), &gone).join(tmp_name("aside"));
                plan.names.push(to.clone());
                plan.steps.push(Step::Aside {
                    from: file,
                    to,
                });
            }
        }
    }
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
            plan.steps.extend(dirs.iter().cloned().map(Step::Rmdir));
        }
        for d in missing.into_iter().rev() {
            made.insert(d.clone());
            plan.steps.push(Step::Mkdir(d));
        }
        let aside = now.map(|_| {
            let a = keep.join(tmp_name("aside"));
            plan.links.push((land.clone(), a.clone()));
            plan.names.push(a.clone());
            a
        });
        let staged = keep.join(tmp_name("staged"));
        plan.names.push(staged.clone());
        plan.staged.push(Staged {
            path: staged.clone(),
            target: land.clone(),
            bytes: bytes.clone(),
            mode: *mode,
            base,
        });
        plan.steps.push(Step::In {
            staged,
            target: land,
            aside,
        });
    }
    plan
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

fn line(step: &Step) -> String {
    let s = |p: &Path| p.to_str().unwrap().to_owned();
    match step {
        Step::Aside {
            from,
            to,
        } => format!("aside\t{}\t{}\n", s(from), s(to)),
        Step::Rmdir(d) => format!("rmdir\t{}\n", s(d)),
        Step::Mkdir(d) => format!("mkdir\t{}\n", s(d)),
        Step::In {
            staged,
            target,
            aside,
        } => {
            format!(
                "in\t{}\t{}\t{}\n",
                s(staged),
                s(target),
                aside.as_deref().map(s).unwrap_or_default()
            )
        },
    }
}

struct Record {
    steps:  Vec<Step>,
    names:  Vec<PathBuf>,
    commit: bool,
    done:   bool,
}

fn parse(text: &str) -> Record {
    let mut r = Record {
        steps:  Vec::new(),
        names:  Vec::new(),
        commit: false,
        done:   false,
    };
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let p = |i: usize| PathBuf::from(f[i]);
        match f[0] {
            "aside" => {
                r.steps.push(Step::Aside {
                    from: p(1),
                    to:   p(2),
                })
            },
            "rmdir" => r.steps.push(Step::Rmdir(p(1))),
            "mkdir" => r.steps.push(Step::Mkdir(p(1))),
            "in" => {
                r.steps.push(Step::In {
                    staged: p(1),
                    target: p(2),
                    aside:  (!f[3].is_empty()).then(|| p(3)),
                })
            },
            "name" => r.names.push(p(1)),
            "commit" => r.commit = true,
            "done" => r.done = true,
            _ => {},
        }
    }
    r
}

/// Undoes, last first, every step the disk shows was made. Returns what it could not put back.
fn undo(root: &Path, steps: &[Step], seam: &dyn Seam) -> Result<Vec<String>, Fault> {
    let mut left = Vec::new();
    let rel = |p: &Path| p.strip_prefix(root).unwrap_or(p).display().to_string();
    for step in steps.iter().rev() {
        let r: io::Result<()> = match step {
            Step::Aside {
                from,
                to,
            } if exists(to) => {
                seam_io(seam.at("undo"))?
                    .and_then(|()| fs::rename(to, from))
                    .inspect_err(|e| {
                        left.push(rel(from));
                    })
            },
            Step::Rmdir(d) if !exists(d) => {
                seam_io(seam.at("undo"))?.and_then(|()| fs::create_dir(d))
            },
            Step::Mkdir(d) if is_real_dir(d) => {
                seam_io(seam.at("undo"))?.and_then(|()| fs::remove_dir(d))
            },
            Step::In {
                staged,
                target,
                aside,
            } if !exists(staged) => {
                seam_io(seam.at("undo"))?
                    .and_then(|()| {
                        match aside {
                            Some(a) => fs::rename(a, target),
                            None => fs::remove_file(target),
                        }
                    })
                    .inspect_err(|e| {
                        left.push(rel(target));
                    })
            },
            _ => Ok(()),
        };
        if r.is_err() {
            if !matches!(step, Step::Aside { .. } | Step::In { .. }) {
                left.push(rel(match step {
                    Step::Rmdir(d) | Step::Mkdir(d) => d,
                    _ => unreachable!(),
                }));
            }
        }
    }
    Ok(left)
}

/// A seam answer as an I/O result, a kill passed up as itself.
fn seam_io(r: Result<(), Fault>) -> Result<io::Result<()>, Fault> {
    match r {
        Ok(()) => Ok(Ok(())),
        Err(Fault::Fail) => Ok(Err(io::Error::other("a step failed at the seam"))),
        Err(Fault::Kill) => Err(Fault::Kill),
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

/// The end of a call that finished or was put back: names in flight go, emptied directories go.
fn finish(root: &Path, r: &Record) {
    for n in &r.names {
        let _ = fs::remove_file(n);
    }
    if r.done {
        for s in &r.steps {
            if let Step::Aside {
                from,
                ..
            } = s
            {
                prune(root, from.parent());
            }
        }
    }
}

/// Finishes the record of every call that is no longer running: one that ended before its
/// renames, or was killed in them, is put back; one that ended after them is cleared.
pub fn recover(root: &Path, seam: &dyn Seam) -> Result<(), ApplyError> {
    if cfg!(feature = "no_recovery") {
        return Ok(());
    }
    let Ok(entries) = fs::read_dir(root) else { return Ok(()) };
    for e in entries.flatten() {
        if !e.file_name().to_string_lossy().starts_with(RECORD) {
            continue;
        }
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(e.path())
            .unwrap();
        if file.try_lock().is_err() {
            continue; // its call still runs
        }
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        let r = parse(&text);
        if r.commit && !r.done {
            let left = undo(root, &r.steps, seam).map_err(|_| ApplyError::Killed)?;
            if !left.is_empty() {
                return Err(ApplyError::Io {
                    step:         "recover",
                    not_put_back: left,
                });
            }
        }
        finish(root, &r);
        let _ = fs::remove_file(e.path());
    }
    Ok(())
}

fn killed_or(
    step: &'static str,
    r: Result<(), Fault>,
) -> Result<Result<(), &'static str>, ApplyError> {
    match r {
        Ok(()) => Ok(Ok(())),
        Err(Fault::Fail) => Ok(Err(step)),
        Err(Fault::Kill) => Err(ApplyError::Killed),
    }
}

/// Writes `edit` under `root` whole, or puts back every step made. `Ok(false)` when nothing
/// changed.
pub fn apply(root: &Path, edit: &Edit, seam: &dyn Seam) -> Result<bool, ApplyError> {
    fs::create_dir_all(root).unwrap();
    recover(root, &Clean)?;
    let m = moved(root, edit);
    if !m.is_empty() {
        return Err(ApplyError::Moved(m));
    }
    let plan = plan(root, edit);
    if plan.steps.is_empty() {
        return Ok(false);
    }
    // the record is written before anything else, and held locked while the call runs
    let at = root.join(format!(
        "{RECORD}{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let mut rec = File::options()
        .create_new(true)
        .write(true)
        .open(&at)
        .unwrap();
    rec.lock().unwrap();
    let mut text: String = plan.steps.iter().map(line).collect();
    for n in &plan.names {
        text.push_str(&format!("name\t{}\n", n.to_str().unwrap()));
    }
    let r = Record {
        steps:  plan.steps.clone(),
        names:  plan.names.clone(),
        commit: false,
        done:   false,
    };
    let drop_record = |r: &Record| {
        finish(root, r);
        let _ = fs::remove_file(&at);
    };
    if let Err(step) = killed_or("record", seam.at("record"))? {
        drop_record(&r);
        return Err(ApplyError::Io {
            step,
            not_put_back: Vec::new(),
        });
    }
    rec.write_all(text.as_bytes()).unwrap();
    // staging: nothing a reader sees changes, and no directory is made
    for s in &plan.staged {
        let mut r2 = killed_or("stage", seam.at("stage"))?;
        if r2.is_ok() && cfg!(feature = "stage_beside_target") {
            r2 = fs::create_dir_all(s.path.parent().unwrap()).map_err(|_| "stage");
        }
        if r2.is_ok() {
            r2 = fs::write(&s.path, &s.bytes).map_err(|_| "stage");
        }
        if r2.is_ok() {
            let base = s
                .base
                .unwrap_or_else(|| fs::metadata(&s.path).unwrap().permissions().mode() & 0o7777);
            r2 = fs::set_permissions(&s.path, fs::Permissions::from_mode(bits(s.mode, base)))
                .map_err(|_| "stage");
        }
        let _ = &s.target;
        if let Err(step) = r2 {
            drop_record(&r);
            return Err(ApplyError::Io {
                step,
                not_put_back: Vec::new(),
            });
        }
    }
    for (from, to) in &plan.links {
        let mut r2 = killed_or("link-aside", seam.at("link-aside"))?;
        if r2.is_ok() {
            r2 = fs::hard_link(from, to).map_err(|_| "link-aside");
        }
        if let Err(step) = r2 {
            drop_record(&r);
            return Err(ApplyError::Io {
                step,
                not_put_back: Vec::new(),
            });
        }
    }
    seam.before_second_check(root);
    if !cfg!(feature = "no_second_check") {
        let m = moved(root, edit);
        if !m.is_empty() {
            drop_record(&r);
            return Err(ApplyError::Moved(m));
        }
    }
    if let Err(step) = killed_or("commit", seam.at("commit"))? {
        drop_record(&r);
        return Err(ApplyError::Io {
            step,
            not_put_back: Vec::new(),
        });
    }
    rec.write_all(b"commit\n").unwrap();
    let mut failed = None;
    for step in &plan.steps {
        let label = match step {
            Step::Aside {
                ..
            } => "aside",
            Step::Rmdir(_) => "rmdir",
            Step::Mkdir(_) => "mkdir",
            Step::In {
                ..
            } => "rename-in",
        };
        let mut r2 = killed_or(label, seam.at(label))?;
        if r2.is_ok() {
            r2 = match step {
                Step::Aside {
                    from,
                    to,
                } => fs::rename(from, to),
                Step::Rmdir(d) => fs::remove_dir(d),
                Step::Mkdir(d) => fs::create_dir(d),
                Step::In {
                    staged,
                    target,
                    ..
                } => fs::rename(staged, target),
            }
            .map_err(|_| label);
        }
        if let Err(step) = r2 {
            failed = Some(step);
            break;
        }
    }
    if failed.is_none() {
        if let Err(step) = killed_or("done", seam.at("done"))? {
            failed = Some(step);
        }
    }
    if let Some(step) = failed {
        if cfg!(feature = "no_rollback") {
            return Err(ApplyError::Io {
                step,
                not_put_back: Vec::new(),
            });
        }
        let left = undo(root, &plan.steps, seam).map_err(|_| ApplyError::Killed)?;
        if left.is_empty() {
            drop_record(&r);
        }
        // else the record stays, and the next call or recovery puts back the rest
        return Err(ApplyError::Io {
            step,
            not_put_back: left,
        });
    }
    rec.write_all(b"done\n").unwrap();
    killed_or("cleanup", seam.at("cleanup"))?.ok();
    drop_record(&Record {
        done: true,
        ..r
    });
    Ok(true)
}
