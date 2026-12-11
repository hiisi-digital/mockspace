//! The write of the directory backend, met through its seam: a failure and a kill at every step,
//! over edits made from every kind of step an edit holds, alone, in pairs and all together.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use super::tests_seam::{At, Fault, Outcome, clean, run};
use super::{DirStore, TMP_PREFIX};
use crate::edit::{Drift, Edit};
use crate::error::StoreError;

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
    /// A guarded put over an executable file, which keeps its mode.
    Replace,
    /// A guarded put of a file that is not there, in a directory that is not there.
    Create,
    /// A guarded removal.
    RemoveHolding,
}

const KINDS: [Kind; 12] = [
    Kind::Put,
    Kind::NewDir,
    Kind::RemoveFile,
    Kind::RemoveLink,
    Kind::DirToFile,
    Kind::FileToDir,
    Kind::ThroughLink,
    Kind::Exec,
    Kind::OverEmptyDirs,
    Kind::Replace,
    Kind::Create,
    Kind::RemoveHolding,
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
            Kind::Replace => write(root, "r", "r0", 0o755),
            Kind::Create => {},
            Kind::RemoveHolding => write(root, "h", "h0", 0o644),
        }
    }
}

/// The edit of `kinds`, computed from what the tree at `root` holds, as a writer that guards what
/// it replaces computes it: written again after a part write it holds what the tree holds now, and
/// a second write of it leaves the tree as it is.
fn edit_of(kinds: &[Kind], root: &Path) -> Edit {
    let held = |path: &str| std::fs::read(root.join(path)).ok();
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
            Kind::Replace => edit.replace("r", held("r").unwrap(), "r1"),
            Kind::Create => {
                match held("c/new") {
                    Some(there) => edit.replace("c/new", there, "n1"),
                    None => edit.create("c/new", "n1"),
                }
            },
            Kind::RemoveHolding => {
                match held("h") {
                    Some(there) => edit.remove_holding("h", there),
                    None => edit,
                }
            },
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

/// The copies the writes kept of the files under the root are of no use once the test ends, and the
/// matrices make thousands of runs: they are taken out with the run.
impl Drop for Run {
    fn drop(&mut self) {
        let _ = crate::kept::forget_below(&self.root);
    }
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
        self::run(&run.store, &edit_of(kinds, &run.root), &seam),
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

/// How many of the steps of a clean write come before its first rename: each file staged, then the
/// step before the guards are checked again.
fn before_the_renames(log: &[&str]) -> usize {
    let staged = log.iter().take_while(|s| **s == "stage").count();
    assert_eq!(
        log.get(staged),
        Some(&"recheck"),
        "the guards are checked again once every file is staged: {log:?}"
    );
    staged + 1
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
    clean(&run.store, &edit_of(kinds, &run.root));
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
    assert_eq!(
        after.get("r"),
        Some(&Node::File(b"r1".to_vec(), 0o755)),
        "a replace keeps the mode of the file"
    );
    assert!(matches!(after.get("c/new"), Some(Node::File(b, _)) if b == b"n1"));
    assert_eq!(after.get("h"), None, "a guarded removal removes");
}

// Mutation: leave the second check out, or make it before the files are staged.
#[test]
fn a_file_changed_between_the_stage_and_the_rename_is_refused() {
    let kinds = [Kind::Put, Kind::Replace, Kind::RemoveHolding, Kind::Create];
    let run = fresh(&kinds);
    let edit = edit_of(&kinds, &run.root);
    let before = view(&run.root);
    let root = run.root.clone();
    // another writer changes what the edit replaces, takes away what it removes and makes what it
    // creates, in the span the second check closes
    let seam = At::never().changing(move || {
        write(&root, "r", "written by another", 0o755);
        std::fs::remove_file(root.join("h")).unwrap();
        write(&root, "c/new", "made by another", 0o644);
    });
    let Outcome::Failed(StoreError::Moved {
        files,
    }) = self::run(&run.store, &edit, &seam)
    else {
        panic!("the write was not refused as moved");
    };
    assert_eq!(files, [
        ("c/new".to_owned(), Drift::Appeared),
        ("h".to_owned(), Drift::Gone),
        ("r".to_owned(), Drift::Changed),
    ]);
    let now = view(&run.root);
    assert_eq!(
        now.get("a"),
        before.get("a"),
        "a put before the refusal was written"
    );
    assert_eq!(
        now.get("r"),
        Some(&Node::File(b"written by another".to_vec(), 0o755)),
        "the other writer's file stands"
    );
    assert_eq!(
        now.get("c/new"),
        Some(&Node::File(b"made by another".to_vec(), 0o644))
    );
    assert_eq!(in_flight(&run.root), 0, "the staged names were taken away");
    assert_eq!(
        seam.log.borrow().last(),
        Some(&"recheck"),
        "no rename was made"
    );
    // the write computed again from what the tree holds reaches the edit
    clean(&run.store, &edit_of(&kinds, &run.root));
    let after = view(&run.root);
    assert_eq!(after.get("a"), Some(&Node::File(b"a1".to_vec(), 0o644)));
    assert_eq!(after.get("r"), Some(&Node::File(b"r1".to_vec(), 0o755)));
    assert_eq!(after.get("c/new"), Some(&Node::File(b"n1".to_vec(), 0o644)));
}

// Mutation: leave the copies a write kept where they are when the run ends, as the matrices did,
// which filled the disk of the machine with copies nobody reads.
#[test]
fn a_run_leaves_no_copy_behind_once_it_ends() {
    let root = {
        let run = fresh(&[Kind::Put, Kind::RemoveFile]);
        clean(
            &run.store,
            &edit_of(&[Kind::Put, Kind::RemoveFile], &run.root),
        );
        assert_eq!(
            crate::kept::copies_below(&run.root).unwrap().len(),
            2,
            "the control: the write kept a copy of the file it wrote over and of the one it removed"
        );
        run.root.clone()
    };
    assert_eq!(
        crate::kept::copies_below(&root).unwrap(),
        Vec::<PathBuf>::new(),
        "copies were left behind"
    );
}

// Mutation: write each file as its step comes, in place of staging every file first; or stage each
// file beside its target, where a directory it needs is not there yet.
#[test]
fn a_fault_at_any_step_leaves_each_path_old_or_new_and_nothing_a_later_call_must_finish() {
    let mut runs = 0;
    for kinds in sets() {
        let (log, after) = clean_run(&kinds);
        let staging = before_the_renames(&log);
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
                let outcome = self::run(&run.store, &edit_of(&kinds, &run.root), &seam);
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
                        let edit = || edit_of(&kinds, &run.root);
                        let _ = self::run(&run.store, &edit(), &At::only(k, first));
                        let _ = self::run(&run.store, &edit(), &At::only(j, second));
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
    // three names staged, the second check, the removal of d, then the renames of a, b and c: the
    // eighth step is c
    let seam = At::only(8, Fault::Fail);
    let Outcome::Failed(err) = self::run(&run.store, &edit, &seam) else {
        panic!("the eighth step did not fail");
    };
    assert_eq!(seam.log.borrow()[7], "rename");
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
    let before_run = fresh(&KINDS);
    let (before, before_dirs) = (view(&before_run.root), dirs(&before_run.root));
    // the staging, and the step before the guards are checked again
    for k in 1 ..= before_the_renames(&log) {
        let run = fresh(&KINDS);
        let edit = edit_of(&KINDS, &run.root);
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
    let edit = edit_of(&[Kind::NewDir, Kind::Put], &run.root);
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
    // three names staged, the second check, then the renames of a, b and c: the seventh step is the
    // rename of c
    let seam = At::only(7, Fault::Fail);
    let Outcome::Failed(err) = self::run(&run.store, &edit(), &seam) else {
        panic!("the seventh step did not fail");
    };
    assert_eq!(seam.log.borrow()[6], "rename");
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
