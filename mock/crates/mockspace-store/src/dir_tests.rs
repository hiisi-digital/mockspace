//! The write of the directory backend, met through its seam: a failure and a kill at every step,
//! over edits made from every kind of step an edit holds, alone, in pairs and all together.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};

use super::seam::{Fs, Seam};
use super::write::apply_with;
use super::{DirStore, TMP_PREFIX};
use crate::edit::Edit;
use crate::error::StoreError;

// What a test makes a step do.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// The step fails as the filesystem would.
    Fail,
    /// The call ends at the step as a killed process does.
    Kill,
}

/// The payload that ends a call at a step.
struct Killed;

/// The seam that counts its steps, and faults the `n`th, counted from 1.
struct At {
    n:     usize,
    fault: Fault,
    log:   RefCell<Vec<&'static str>>,
    count: Cell<usize>,
}

impl At {
    fn only(n: usize, fault: Fault) -> Self {
        Self {
            n,
            fault,
            log: RefCell::new(Vec::new()),
            count: Cell::new(0),
        }
    }

    fn never() -> Self {
        Self::only(usize::MAX, Fault::Fail)
    }

    fn step(&self, name: &'static str) -> io::Result<()> {
        self.log.borrow_mut().push(name);
        let n = self.count.get() + 1;
        self.count.set(n);
        if n != self.n {
            return Ok(());
        }
        match self.fault {
            Fault::Fail => Err(io::Error::other("injected")),
            Fault::Kill => resume_unwind(Box::new(Killed)),
        }
    }
}

impl Seam for At {
    fn stage(&self, at: &Path, bytes: &[u8], base: Option<u32>, exec: bool) -> io::Result<()> {
        self.step("stage")?;
        Fs.stage(at, bytes, base, exec)
    }

    fn remove_file(&self, at: &Path) -> io::Result<()> {
        self.step("remove")?;
        Fs.remove_file(at)
    }

    fn remove_dir(&self, at: &Path) -> io::Result<()> {
        self.step("rmdir")?;
        Fs.remove_dir(at)
    }

    fn create_dir(&self, at: &Path) -> io::Result<()> {
        self.step("mkdir")?;
        Fs.create_dir(at)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.step("rename")?;
        Fs.rename(from, to)
    }
}

#[derive(Debug)]
enum Outcome {
    Wrote(bool),
    Failed(StoreError),
    Killed,
}

fn run(store: &DirStore, edit: &Edit, seam: &dyn Seam) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| apply_with(store, edit, seam))) {
        Ok(Ok(changed)) => Outcome::Wrote(changed),
        Ok(Err(e)) => Outcome::Failed(e),
        Err(payload) if payload.is::<Killed>() => Outcome::Killed,
        Err(payload) => resume_unwind(payload),
    }
}

fn clean(store: &DirStore, edit: &Edit) -> bool {
    match run(store, edit, &Fs) {
        Outcome::Wrote(changed) => changed,
        other => panic!("a clean call did not write: {other:?}"),
    }
}

// What a reader of the store sees.

#[derive(Clone, PartialEq, Eq)]
enum Node {
    File(Vec<u8>, u32),
    Link(PathBuf),
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::File(bytes, mode) => write!(f, "{:?} {mode:o}", String::from_utf8_lossy(bytes)),
            Node::Link(to) => write!(f, "-> {}", to.display()),
        }
    }
}

type View = BTreeMap<String, Node>;

/// Every file and link under `root`, no directory and no name in flight.
fn view(root: &Path) -> View {
    fn walk(root: &Path, dir: &Path, out: &mut View) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with(TMP_PREFIX)
            {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            let meta = std::fs::symlink_metadata(&path).unwrap();
            if meta.is_symlink() {
                out.insert(rel, Node::Link(std::fs::read_link(&path).unwrap()));
            } else if meta.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    rel,
                    Node::File(
                        std::fs::read(&path).unwrap(),
                        meta.permissions().mode() & 0o7777,
                    ),
                );
            }
        }
    }
    let mut out = View::new();
    walk(root, root, &mut out);
    out
}

/// Every directory under `root`.
fn dirs(root: &Path) -> BTreeSet<String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if std::fs::symlink_metadata(&path).unwrap().is_dir() {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_owned(),
                );
                walk(root, &path, out);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

/// Every name in flight under `root`.
fn in_flight(root: &Path) -> usize {
    fn walk(dir: &Path, n: &mut usize) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with(TMP_PREFIX)
            {
                *n += 1;
            } else if std::fs::symlink_metadata(&path).unwrap().is_dir() {
                walk(&path, n);
            }
        }
    }
    let mut n = 0;
    walk(root, &mut n);
    n
}

// The kinds of step an edit holds, and the edits made from them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A put over a file, which loses its executable bits.
    Put,
    /// Files in directories that are not there.
    NewDir,
    /// The removal of a file.
    RemoveFile,
    /// The removal of a link, which leaves what it points at.
    RemoveLink,
    /// A directory that becomes a file.
    DirToFile,
    /// A file that becomes a directory.
    FileToDir,
    /// A put at a link, which lands in what it points at.
    ThroughLink,
    /// A put in the executable mode over a plain file.
    Exec,
    /// A put over directories holding nothing.
    OverEmptyDirs,
}

const KINDS: [Kind; 9] = [
    Kind::Put,
    Kind::NewDir,
    Kind::RemoveFile,
    Kind::RemoveLink,
    Kind::DirToFile,
    Kind::FileToDir,
    Kind::ThroughLink,
    Kind::Exec,
    Kind::OverEmptyDirs,
];

fn write(root: &Path, path: &str, bytes: &str, mode: u32) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, bytes).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// What the tree holds before each of `kinds` is written.
fn world(root: &Path, kinds: &[Kind]) {
    std::fs::create_dir_all(root).unwrap();
    for kind in kinds {
        match kind {
            Kind::Put => write(root, "a", "a0", 0o755),
            Kind::NewDir => {},
            Kind::RemoveFile => write(root, "d", "d0", 0o644),
            Kind::RemoveLink => {
                write(root, "k", "k0", 0o644);
                symlink("k", root.join("e")).unwrap();
            },
            Kind::DirToFile => write(root, "s/dir/x", "x", 0o644),
            Kind::FileToDir => write(root, "t/f", "f0", 0o644),
            Kind::ThroughLink => {
                write(root, "z", "z0", 0o644);
                symlink("z", root.join("l")).unwrap();
            },
            Kind::Exec => write(root, "x", "x0", 0o644),
            Kind::OverEmptyDirs => std::fs::create_dir_all(root.join("emptyd/inner")).unwrap(),
        }
    }
}

/// The edit of `kinds`, which a second write of it leaves as it is.
fn edit_of(kinds: &[Kind]) -> Edit {
    let mut edit = Edit::new();
    for kind in kinds {
        edit = match kind {
            Kind::Put => edit.put("a", "a1"),
            Kind::NewDir => edit.put("n/e/w/f", "nf").put("n/e/g", "ng"),
            Kind::RemoveFile => edit.remove("d"),
            Kind::RemoveLink => edit.remove("e"),
            Kind::DirToFile => edit.remove("s/dir/x").put("s/dir", "now a file"),
            Kind::FileToDir => edit.remove("t/f").put("t/f/y", "y"),
            Kind::ThroughLink => edit.put("l", "z1"),
            Kind::Exec => edit.put_exec("x", "x1"),
            Kind::OverEmptyDirs => edit.put("emptyd", "now a file"),
        };
    }
    edit
}

/// Where a path of an edit is seen: a put at a link lands in what it points at.
fn seen_at(path: &str) -> &str {
    if path == "l" { "z" } else { path }
}

/// The sets of kinds the matrices run: each alone, each pair, and all of them.
fn sets() -> Vec<Vec<Kind>> {
    let mut sets: Vec<Vec<Kind>> = KINDS.iter().map(|k| vec![*k]).collect();
    for (i, a) in KINDS.iter().enumerate() {
        for b in &KINDS[i + 1 ..] {
            sets.push(vec![*a, *b]);
        }
    }
    sets.push(KINDS.to_vec());
    sets
}

struct Run {
    _keep: tempfile::TempDir,
    root:  PathBuf,
    store: DirStore,
}

fn fresh(kinds: &[Kind]) -> Run {
    let keep = mockspace_manifest::scratch::tempdir().unwrap();
    let root = keep.path().join("data");
    world(&root, kinds);
    Run {
        store: DirStore::new(&root),
        root,
        _keep: keep,
    }
}

/// What a clean write of the edit of `kinds` leaves, the steps it takes and what each is.
fn clean_run(kinds: &[Kind]) -> (Vec<&'static str>, View) {
    let run = fresh(kinds);
    let seam = At::never();
    assert!(matches!(
        self::run(&run.store, &edit_of(kinds), &seam),
        Outcome::Wrote(true)
    ));
    assert_eq!(
        in_flight(&run.root),
        0,
        "{kinds:?}: a clean write left names in flight"
    );
    let log = seam.log.borrow().clone();
    (log, view(&run.root))
}

/// The law of every path: as it was, or as the edit makes it, and nothing else.
fn each_old_or_new(before: &View, after: &View, now: &View, what: &str) {
    for key in before.keys().chain(after.keys()).chain(now.keys()) {
        let (b, a, n) = (before.get(key), after.get(key), now.get(key));
        assert!(
            n == b || n == a,
            "{what}: {key} is {n:?}, neither {b:?} nor {a:?}"
        );
    }
}

/// A clean call on another path succeeds, and the edit written again reaches what the edit makes.
fn later_calls_succeed(run: &Run, kinds: &[Kind], after: &View, what: &str) {
    assert!(
        clean(&run.store, &Edit::new().put("other", "o")),
        "{what}: a later call"
    );
    clean(&run.store, &edit_of(kinds));
    let mut now = view(&run.root);
    now.remove("other");
    assert_eq!(
        &now, after,
        "{what}: the write again does not reach the edit"
    );
}

/// The paths a failure names as changed, from its error.
fn named(err: &StoreError) -> Vec<String> {
    let text = err.to_string();
    let Some((_, tail)) = text.split_once("the edit had already changed ") else {
        return Vec::new();
    };
    // `a`, `b`: what the filesystem said
    let mut names = Vec::new();
    let mut parts = tail.split('`');
    parts.next();
    while let Some(name) = parts.next() {
        names.push(name.to_owned());
        if parts.next() != Some(", ") {
            break;
        }
    }
    names
}

#[test]
fn the_edit_lands_whole_and_leaves_nothing_in_flight() {
    let (log, after) = clean_run(&KINDS);
    assert!(log.len() > 20, "the whole edit takes its steps: {log:?}");
    assert_eq!(
        after.get("a"),
        Some(&Node::File(b"a1".to_vec(), 0o644)),
        "a plain put clears the bits"
    );
    assert!(matches!(after.get("n/e/w/f"), Some(Node::File(b, _)) if b == b"nf"));
    assert!(matches!(after.get("n/e/g"), Some(Node::File(b, _)) if b == b"ng"));
    assert_eq!(after.get("d"), None);
    assert_eq!(after.get("e"), None);
    assert!(
        after.contains_key("k"),
        "what a removed link points at is left"
    );
    assert!(matches!(after.get("s/dir"), Some(Node::File(b, _)) if b == b"now a file"));
    assert!(matches!(after.get("t/f/y"), Some(Node::File(b, _)) if b == b"y"));
    assert_eq!(
        after.get("l"),
        Some(&Node::Link("z".into())),
        "a write through a link keeps the link"
    );
    assert!(matches!(after.get("z"), Some(Node::File(b, _)) if b == b"z1"));
    assert_eq!(after.get("x"), Some(&Node::File(b"x1".to_vec(), 0o755)));
    assert!(matches!(after.get("emptyd"), Some(Node::File(b, _)) if b == b"now a file"));
}

// Mutation: write each file as its step comes, in place of staging every file first; or stage each
// file beside its target, where a directory it needs is not there yet.
#[test]
fn a_fault_at_any_step_leaves_each_path_old_or_new_and_nothing_a_later_call_must_finish() {
    let mut runs = 0;
    for kinds in sets() {
        let (log, after) = clean_run(&kinds);
        let staging = log.iter().take_while(|s| **s == "stage").count();
        for k in 1 ..= log.len() {
            for fault in [Fault::Fail, Fault::Kill] {
                let what = format!(
                    "{kinds:?}: {fault:?} at step {k} ({}) of {}",
                    log[k - 1],
                    log.len()
                );
                let run = fresh(&kinds);
                let (before, before_dirs) = (view(&run.root), dirs(&run.root));
                let seam = At::only(k, fault);
                let outcome = self::run(&run.store, &edit_of(&kinds), &seam);
                let now = view(&run.root);
                each_old_or_new(&before, &after, &now, &what);
                if k <= staging {
                    assert_eq!(
                        now, before,
                        "{what}: a fault while staging changed what a reader sees"
                    );
                    assert_eq!(
                        dirs(&run.root),
                        before_dirs,
                        "{what}: a fault while staging made or took a directory"
                    );
                }
                match (fault, outcome) {
                    (Fault::Fail, Outcome::Failed(err)) => {
                        let seen: BTreeSet<String> =
                            named(&err).iter().map(|p| seen_at(p).to_owned()).collect();
                        let differ: BTreeSet<String> = before
                            .keys()
                            .chain(now.keys())
                            .filter(|key| before.get(*key) != now.get(*key))
                            .cloned()
                            .collect();
                        assert_eq!(
                            seen, differ,
                            "{what}: the error names other paths than the write changed: {err}"
                        );
                        assert_eq!(
                            in_flight(&run.root),
                            0,
                            "{what}: a failed write left names in flight"
                        );
                    },
                    (Fault::Kill, Outcome::Killed) => {},
                    (_, other) => panic!("{what}: {other:?}"),
                }
                later_calls_succeed(&run, &kinds, &after, &what);
                runs += 1;
            }
        }
    }
    println!("single faults: {runs} paths, each followed by a later call and the write again");
}

// Mutation: leave the names in flight a failed write staged where they are.
#[test]
fn a_fault_in_the_write_again_after_a_fault_at_any_step() {
    let mut runs = 0;
    for kinds in sets() {
        let (log, after) = clean_run(&kinds);
        let n = log.len();
        for k in 1 ..= n {
            for first in [Fault::Fail, Fault::Kill] {
                for j in 1 ..= n {
                    for second in [Fault::Fail, Fault::Kill] {
                        let what = format!(
                            "{kinds:?}: {first:?} at {k}, then {second:?} at {j} of the write again"
                        );
                        let run = fresh(&kinds);
                        let before = view(&run.root);
                        let _ = self::run(&run.store, &edit_of(&kinds), &At::only(k, first));
                        let _ = self::run(&run.store, &edit_of(&kinds), &At::only(j, second));
                        each_old_or_new(&before, &after, &view(&run.root), &what);
                        later_calls_succeed(&run, &kinds, &after, &what);
                        runs += 1;
                    }
                }
            }
        }
    }
    println!(
        "a fault, then a fault in the write again: {runs} paths, each followed by a clean call"
    );
}

// Mutation: name the paths of the whole edit, or none.
#[test]
fn a_failure_in_the_renames_names_each_path_it_changed() {
    let run = fresh(&[Kind::Put, Kind::RemoveFile]);
    write(&run.root, "b", "b0", 0o644);
    let edit = Edit::new()
        .put("a", "a1")
        .put("b", "b1")
        .put("c", "c1")
        .remove("d");
    // three names staged, the removal of d, then the renames of a, b and c: the seventh step is c
    let seam = At::only(7, Fault::Fail);
    let Outcome::Failed(err) = self::run(&run.store, &edit, &seam) else {
        panic!("the seventh step did not fail");
    };
    assert_eq!(seam.log.borrow()[6], "rename");
    assert_eq!(named(&err), ["a", "b", "d"], "{err}");
    assert_eq!(in_flight(&run.root), 0);
}

// Mutation: write each file as its step comes; a failure while staging then leaves the earlier
// files written.
#[test]
fn a_failure_while_staging_changes_nothing_a_reader_sees() {
    let (log, _) = clean_run(&KINDS);
    let stages = log.iter().take_while(|s| **s == "stage").count();
    assert!(stages > 1, "{log:?}");
    let edit = edit_of(&KINDS);
    let before_run = fresh(&KINDS);
    let (before, before_dirs) = (view(&before_run.root), dirs(&before_run.root));
    for k in 1 ..= stages {
        let run = fresh(&KINDS);
        let outcome = self::run(&run.store, &edit, &At::only(k, Fault::Fail));
        assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
        assert_eq!(
            view(&run.root),
            before,
            "staging step {k} changed what a reader sees"
        );
        assert_eq!(
            dirs(&run.root),
            before_dirs,
            "staging step {k} changed the directories"
        );
        assert_eq!(
            in_flight(&run.root),
            0,
            "staging step {k} left names in flight"
        );
    }
}

// Mutation: stage in the directory a file will be made in, which makes it first.
#[test]
fn a_failed_staging_makes_no_directory() {
    let run = fresh(&[Kind::NewDir, Kind::Put]);
    let before = dirs(&run.root);
    let edit = edit_of(&[Kind::NewDir, Kind::Put]);
    for k in 1 ..= 3 {
        let outcome = self::run(&run.store, &edit, &At::only(k, Fault::Fail));
        assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
        assert_eq!(dirs(&run.root), before, "staging step {k} made a directory");
    }
}

// Mutation: leave out the directories the edit takes away from what a keeping directory may be.
#[test]
fn a_directory_the_edit_takes_away_is_no_keeping_directory() {
    let keep = mockspace_manifest::scratch::tempdir().unwrap();
    let root = keep.path().join("data");
    std::fs::create_dir_all(root.join("d/inner")).unwrap();
    let from = root.join("d/inner/new");
    assert_eq!(
        super::write::keeping(&from, &BTreeSet::new()),
        root.join("d/inner")
    );
    let gone: BTreeSet<PathBuf> = [root.join("d/inner"), root.join("d")].into();
    assert_eq!(
        super::write::keeping(&from, &gone),
        root,
        "the nearest directory above that stands"
    );
    assert_eq!(
        super::write::keeping(&root.join("d/x/y"), &BTreeSet::new()),
        root.join("d")
    );
}

// A later call must be refused by nothing the failed one left behind.
#[test]
fn a_failed_rename_after_two_replaces_leaves_nothing_that_refuses_a_later_call() {
    let run = fresh(&[]);
    write(&run.root, "a", "a0", 0o644);
    write(&run.root, "b", "b0", 0o644);
    let edit = || Edit::new().put("a", "a1").put("b", "b1").put("c", "c1");
    // three names staged, then the renames of a, b and c: the sixth step is the rename of c
    let seam = At::only(6, Fault::Fail);
    let Outcome::Failed(err) = self::run(&run.store, &edit(), &seam) else {
        panic!("the sixth step did not fail");
    };
    assert_eq!(seam.log.borrow()[5], "rename");
    assert_eq!(named(&err), ["a", "b"], "{err}");
    assert_eq!(
        (
            read(&run.root, "a"),
            read(&run.root, "b"),
            read(&run.root, "c")
        ),
        (Some(b"a1".to_vec()), Some(b"b1".to_vec()), None)
    );
    assert_eq!(in_flight(&run.root), 0);
    assert!(clean(&run.store, &Edit::new().put("other", "o")));
    assert!(
        clean(&run.store, &Edit::new().put("c", "c1")),
        "the rest of the write is written"
    );
}

fn read(root: &Path, path: &str) -> Option<Vec<u8>> {
    std::fs::read(root.join(path)).ok()
}
