use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use sketch_a_directory_write_without_a_record_leaves_each_file_old_or_new::{
    ApplyError,
    At,
    Clean,
    Edit,
    Fault,
    Mode,
    Seam,
    TMP,
    apply,
    bits,
};

/// A directory of its own for each call: the tests run side by side in one process.
fn scratch(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("sketch-norecord-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[derive(Clone, PartialEq, Eq)]
enum Node {
    File(Vec<u8>, u32),
    Link(PathBuf),
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::File(b, m) => write!(f, "{:?} {m:o}", String::from_utf8_lossy(b)),
            Node::Link(to) => write!(f, "-> {}", to.display()),
        }
    }
}

type View = BTreeMap<String, Node>;

/// What a reader of the store sees: every file and link, no directory, no name in flight.
fn view(root: &Path) -> View {
    fn walk(root: &Path, dir: &Path, out: &mut View) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap().to_str().unwrap().starts_with(TMP) {
                continue;
            }
            let rel = p.strip_prefix(root).unwrap().to_str().unwrap().to_owned();
            let m = fs::symlink_metadata(&p).unwrap();
            if m.is_symlink() {
                out.insert(rel, Node::Link(fs::read_link(&p).unwrap()));
            } else if m.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(
                    rel,
                    Node::File(fs::read(&p).unwrap(), m.permissions().mode() & 0o7777),
                );
            }
        }
    }
    let mut out = View::new();
    walk(root, root, &mut out);
    out
}

/// Every name in flight under `root`.
fn in_flight(root: &Path) -> usize {
    fn walk(dir: &Path, n: &mut usize) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap().to_str().unwrap().starts_with(TMP) {
                *n += 1;
            } else if fs::symlink_metadata(&p).unwrap().is_dir() {
                walk(&p, n);
            }
        }
    }
    let mut n = 0;
    walk(root, &mut n);
    n
}

/// The law of every path: as it was, or as the edit makes it, and nothing else. Returns the
/// paths that are as the edit makes it and were not so before.
fn each_old_or_new(before: &View, after: &View, now: &View, what: &str) -> Vec<String> {
    let mut changed = Vec::new();
    for k in before.keys().chain(after.keys()).chain(now.keys()) {
        let (b, a, n) = (before.get(k), after.get(k), now.get(k));
        assert!(
            n == b || n == a,
            "{what}: {k} is {n:?}, neither {b:?} nor {a:?}"
        );
        if n == a && n != b && !changed.contains(k) {
            changed.push(k.clone());
        }
    }
    changed.sort();
    changed
}

fn read(root: &Path, p: &str) -> Option<Vec<u8>> {
    fs::read(root.join(p)).ok()
}

/// A file replaced in its mode, a new file in a new directory, a file and a link removed, a
/// directory that becomes a file, a file that becomes a directory, and a write through a link.
fn world(root: &Path) {
    fs::write(root.join("a"), "a0").unwrap();
    fs::set_permissions(root.join("a"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(root.join("d"), "d0").unwrap();
    symlink("d", root.join("e")).unwrap();
    fs::create_dir_all(root.join("s/dir")).unwrap();
    fs::write(root.join("s/dir/x"), "x").unwrap();
    fs::create_dir_all(root.join("t")).unwrap();
    fs::write(root.join("t/f"), "f0").unwrap();
    fs::write(root.join("z"), "z0").unwrap();
    symlink("z", root.join("l")).unwrap();
}

/// The edit, as a user computes it from the tree as it stands: the replace only where the file
/// still holds what it replaces, the rest as written, which a second write leaves as it is.
fn the_edit_from(root: &Path) -> Edit {
    let e = if read(root, "a").as_deref() == Some(b"a0") {
        Edit::new().replace("a", "a0", "a1")
    } else {
        Edit::new()
    };
    e.put("b/c", "bc")
        .remove("d")
        .remove("e")
        .remove("s/dir/x")
        .put("s/dir", "now a file")
        .remove("t/f")
        .put("t/f/y", "y")
        .put("l", "z1")
}

/// Where each path of the edit is seen: the write through the link lands in what it points at.
fn seen_at(p: &str) -> Vec<String> {
    match p {
        "l" => vec!["z".into()],
        p => vec![p.into()],
    }
}

fn fresh(name: &str) -> (PathBuf, View) {
    let root = scratch(name);
    world(&root);
    let before = view(&root);
    (root, before)
}

/// The steps a clean write of the edit makes, and what a reader sees after it.
fn clean_run() -> (usize, View) {
    let (root, _) = fresh("count");
    let seam = At::never();
    assert!(apply(&root, &the_edit_from(&root), &seam).unwrap());
    let after = view(&root);
    assert_eq!(in_flight(&root), 0);
    let _ = fs::remove_dir_all(&root);
    (seam.count(), after)
}

/// A clean call on another path succeeds, and the user's write computed again reaches the edit.
fn later_calls_succeed(root: &Path, after: &View, what: &str) {
    assert!(
        apply(root, &Edit::new().put("other", "o"), &Clean).unwrap(),
        "{what}: a later call"
    );
    apply(root, &the_edit_from(root), &Clean)
        .unwrap_or_else(|e| panic!("{what}: the write again: {e:?}"));
    let mut now = view(root);
    now.remove("other");
    assert_eq!(
        &now, after,
        "{what}: the write again does not reach the edit"
    );
}

#[test]
fn the_edit_lands_whole_and_leaves_nothing_in_flight() {
    let (_, after) = clean_run();
    assert_eq!(
        after.get("a"),
        Some(&Node::File(b"a1".to_vec(), 0o755)),
        "a replace keeps the mode"
    );
    assert!(matches!(after.get("b/c"), Some(Node::File(b, _)) if b == b"bc"));
    assert_eq!(after.get("d"), None);
    assert_eq!(after.get("e"), None);
    assert!(matches!(after.get("s/dir"), Some(Node::File(b, _)) if b == b"now a file"));
    assert!(matches!(after.get("t/f/y"), Some(Node::File(b, _)) if b == b"y"));
    assert_eq!(
        after.get("l"),
        Some(&Node::Link("z".into())),
        "a write through a link keeps the link"
    );
    assert!(matches!(after.get("z"), Some(Node::File(b, _)) if b == b"z1"));
}

#[test]
fn a_fault_at_any_step_leaves_each_path_old_or_new_and_nothing_a_later_call_must_finish() {
    let (n, after) = clean_run();
    let mut paths = 0;
    for k in 1 ..= n {
        for fault in [Fault::Fail, Fault::Kill] {
            let what = format!("{fault:?} at step {k} of {n}");
            let (root, before) = fresh("one");
            let r = apply(&root, &the_edit_from(&root), &At::only(k, fault));
            let now = view(&root);
            let changed = each_old_or_new(&before, &after, &now, &what);
            match (fault, r) {
                (
                    Fault::Fail,
                    Err(ApplyError::Io {
                        changed: named,
                        step,
                    }),
                ) => {
                    if step == "stage" {
                        assert_eq!(
                            now, before,
                            "{what}: a failure while staging changed what a reader sees"
                        );
                    }
                    let mut seen: Vec<String> = named
                        .iter()
                        .flat_map(|p| seen_at(p))
                        .filter(|p| before.get(p) != after.get(p))
                        .collect();
                    seen.sort();
                    assert_eq!(
                        seen, changed,
                        "{what}: the error names other paths than changed"
                    );
                    assert_eq!(
                        in_flight(&root),
                        0,
                        "{what}: a failed write left names in flight"
                    );
                },
                (Fault::Kill, Err(ApplyError::Killed)) => {},
                (_, r) => panic!("{what}: {r:?}"),
            }
            later_calls_succeed(&root, &after, &what);
            paths += 1;
            let _ = fs::remove_dir_all(&root);
        }
    }
    assert_eq!(paths, 2 * n);
    println!(
        "single faults: {n} steps, {paths} paths, each followed by a later call and the write again"
    );
}

#[test]
fn a_fault_in_the_write_again_after_a_fault_at_any_step() {
    let (n, after) = clean_run();
    let mut paths = 0;
    for k in 1 ..= n {
        for first in [Fault::Fail, Fault::Kill] {
            for j in 1 ..= n {
                for second in [Fault::Fail, Fault::Kill] {
                    let what =
                        format!("{first:?} at {k}, then {second:?} at {j} of the write again");
                    let (root, before) = fresh("two");
                    let _ = apply(&root, &the_edit_from(&root), &At::only(k, first));
                    let _ = apply(&root, &the_edit_from(&root), &At::only(j, second));
                    each_old_or_new(&before, &after, &view(&root), &what);
                    later_calls_succeed(&root, &after, &what);
                    paths += 1;
                    let _ = fs::remove_dir_all(&root);
                }
            }
        }
    }
    assert_eq!(paths, 4 * n * n);
    println!(
        "a fault, then a fault in the write again: {paths} paths, each followed by a clean call"
    );
}

#[test]
fn a_failed_rename_after_two_replaces_leaves_nothing_that_refuses_a_later_call() {
    let root = scratch("two-replaces");
    fs::write(root.join("a"), "a0").unwrap();
    fs::write(root.join("b"), "b0").unwrap();
    let edit = || {
        Edit::new()
            .replace("a", "a0", "a1")
            .replace("b", "b0", "b1")
            .put("c", "c1")
    };
    // three files staged, then the renames of a, b and c: the sixth step is the rename of c
    let r = apply(&root, &edit(), &At::only(6, Fault::Fail));
    assert_eq!(
        r,
        Err(ApplyError::Io {
            step:    "rename-in",
            changed: vec!["a".into(), "b".into()],
        })
    );
    assert_eq!(
        (read(&root, "a"), read(&root, "b"), read(&root, "c")),
        (Some(b"a1".to_vec()), Some(b"b1".to_vec()), None)
    );
    assert_eq!(in_flight(&root), 0);
    assert!(apply(&root, &Edit::new().put("other", "o"), &Clean).unwrap());
    assert!(
        apply(&root, &Edit::new().put("c", "c1"), &Clean).unwrap(),
        "the rest of the write is written"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_swap_case_of_the_store_suite_passes() {
    let root = scratch("suite");
    let ok = |e: Edit| apply(&root, &e, &Clean).unwrap();
    assert!(ok(Edit::new()
        .put("a/b.toml", "x = 1")
        .put("a/c/d.toml", "y = 2")
        .put("top.txt", "t")));
    assert_eq!(read(&root, "a/c/d.toml").as_deref(), Some(&b"y = 2"[..]));
    assert!(
        !ok(Edit::new().put("a/b.toml", "x = 1")),
        "the same bytes again change nothing"
    );
    assert!(!ok(Edit::new()), "an empty edit changes nothing");
    ok(Edit::new().put("rm/file", "f"));
    for gone in ["rm/file/under", "rm", "nothing/at/all"] {
        assert!(!ok(Edit::new().remove(gone)), "{gone}");
    }
    assert_eq!(read(&root, "rm/file").as_deref(), Some(&b"f"[..]));
    ok(Edit::new().put("swap/dir/x", "x"));
    ok(Edit::new()
        .remove("swap/dir/x")
        .put("swap/dir", "now a file"));
    assert_eq!(
        read(&root, "swap/dir").as_deref(),
        Some(&b"now a file"[..]),
        "a directory becomes a file"
    );
    ok(Edit::new().remove("swap/dir").put("swap/dir/y", "y"));
    assert_eq!(
        read(&root, "swap/dir/y").as_deref(),
        Some(&b"y"[..]),
        "a file becomes a directory"
    );
    ok(Edit::new().put("clash/file", "f").put("clash/deep/x", "x"));
    ok(Edit::new()
        .remove("clash/file")
        .put("clash/file/under", "u"));
    assert_eq!(read(&root, "clash/file/under").as_deref(), Some(&b"u"[..]));
    ok(Edit::new()
        .remove("clash/file/under")
        .remove("clash/deep/x"));
    assert!(
        !root.join("clash").exists(),
        "directories a removal empties are taken away"
    );
    assert_eq!(in_flight(&root), 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_put_over_a_directory_holding_a_name_the_edit_does_not_remove_is_refused_before_anything() {
    let root = scratch("holds");
    fs::write(root.join("a"), "a0").unwrap();
    fs::create_dir_all(root.join("c")).unwrap();
    fs::write(root.join("c/.mockspace-store-tmp-9-9"), "left by a crash").unwrap();
    let before = view(&root);
    let r = apply(&root, &Edit::new().put("a", "a1").put("c", "c"), &Clean);
    assert_eq!(r, Err(ApplyError::Holds("c".into())));
    assert_eq!(view(&root), before, "a put before the refusal was written");
    let _ = fs::remove_dir_all(&root);
}

struct ChangesA;
impl Seam for ChangesA {
    fn before_second_check(&self, root: &Path) {
        fs::write(root.join("a"), "changed meanwhile").unwrap();
    }
}

#[test]
fn a_file_changed_between_the_stage_and_the_rename_is_refused() {
    let (root, mut before) = fresh("second");
    let r = apply(&root, &the_edit_from(&root), &ChangesA);
    assert_eq!(r, Err(ApplyError::Moved(vec!["a".into()])));
    before.insert("a".into(), Node::File(b"changed meanwhile".to_vec(), 0o755));
    assert_eq!(view(&root), before);
    assert_eq!(in_flight(&root), 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn nested_roots_share_no_state_and_a_guard_sees_the_other_root_s_write() {
    let outer = scratch("nested");
    let inner = outer.join("reg");
    fs::create_dir_all(&inner).unwrap();
    fs::write(inner.join("x"), "x0").unwrap();
    // the inner write is killed after its first rename: staged x, staged y, x renamed, then y
    let r = apply(
        &inner,
        &Edit::new().put("x", "inner").put("y", "y"),
        &At::only(4, Fault::Kill),
    );
    assert_eq!(r, Err(ApplyError::Killed));
    // the outer write computed from x0 is refused where the inner one changed it
    let r = apply(&outer, &Edit::new().replace("reg/x", "x0", "outer"), &Clean);
    assert_eq!(r, Err(ApplyError::Moved(vec!["reg/x".into()])));
    // and nothing of the killed inner write stops the outer root or the inner one
    assert!(apply(&outer, &Edit::new().put("top", "t"), &Clean).unwrap());
    assert!(apply(&inner, &Edit::new().put("y", "y"), &Clean).unwrap());
    let _ = fs::remove_dir_all(&outer);
}

#[test]
fn modes_follow_one_rule() {
    let root = scratch("modes");
    fs::write(root.join("probe"), "").unwrap();
    let new = fs::metadata(root.join("probe"))
        .unwrap()
        .permissions()
        .mode()
        & 0o7777;
    for (p, m) in [("p", 0o750), ("q", 0o755), ("r", 0o755)] {
        fs::write(root.join(p), "0").unwrap();
        fs::set_permissions(root.join(p), fs::Permissions::from_mode(m)).unwrap();
    }
    apply(
        &root,
        &Edit::new()
            .put("p", "1")
            .replace("q", "0", "1")
            .put("r", "0")
            .put_exec("n", "n"),
        &Clean,
    )
    .unwrap();
    let mode = |p: &str| fs::metadata(root.join(p)).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode("p"), 0o640, "a plain put clears x and keeps the rest");
    assert_eq!(mode("q"), 0o755, "a replace keeps the mode");
    assert_eq!(
        mode("r"),
        0o644,
        "a plain put of the same bytes still clears x"
    );
    assert_eq!(
        mode("n"),
        bits(Mode::Exec, new),
        "an executable put adds x where r"
    );
    let _ = fs::remove_dir_all(&root);
}
