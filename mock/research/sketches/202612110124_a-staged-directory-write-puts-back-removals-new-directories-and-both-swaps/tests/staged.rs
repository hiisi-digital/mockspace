use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use sketch_a_staged_directory_write_puts_back_removals_new_directories_and_both_swaps::{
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
    recover,
};

/// A directory of its own for each call: the tests run side by side in one process.
fn scratch(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("sketch-staged2-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[derive(Clone, PartialEq, Eq)]
enum Node {
    File(Vec<u8>, u32),
    Link(PathBuf),
    Dir,
    /// A name in flight; its bytes name the machine's paths and are not shown.
    InFlight,
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::File(b, m) => write!(f, "{:?} {m:o}", String::from_utf8_lossy(b)),
            Node::Link(to) => write!(f, "-> {}", to.display()),
            Node::Dir => write!(f, "dir"),
            Node::InFlight => write!(f, "in flight"),
        }
    }
}

/// Every name under `root`, the names in flight included, as the disk holds it.
fn snap(root: &Path) -> BTreeMap<String, Node> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Node>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let rel = p.strip_prefix(root).unwrap().to_str().unwrap().to_owned();
            let m = fs::symlink_metadata(&p).unwrap();
            if p.file_name().unwrap().to_str().unwrap().starts_with(TMP) {
                out.insert(rel, Node::InFlight);
            } else if m.is_symlink() {
                out.insert(rel, Node::Link(fs::read_link(&p).unwrap()));
            } else if m.is_dir() {
                out.insert(rel, Node::Dir);
                walk(root, &p, out);
            } else {
                out.insert(
                    rel,
                    Node::File(fs::read(&p).unwrap(), m.permissions().mode() & 0o7777),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn in_flight(s: &BTreeMap<String, Node>) -> Vec<String> {
    s.keys()
        .filter(|k| k.rsplit('/').next().unwrap().starts_with(TMP))
        .cloned()
        .collect()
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

fn the_edit() -> Edit {
    Edit::new()
        .replace("a", "a0", "a1")
        .put("b/c", "bc")
        .remove("d")
        .remove("e")
        .remove("s/dir/x")
        .put("s/dir", "now a file")
        .remove("t/f")
        .put("t/f/y", "y")
        .put("l", "z1")
}

fn fresh(name: &str) -> (PathBuf, BTreeMap<String, Node>) {
    let root = scratch(name);
    world(&root);
    let before = snap(&root);
    (root, before)
}

/// The steps a clean run of the edit makes, and the tree it leaves.
fn clean_run() -> (usize, BTreeMap<String, Node>) {
    let (root, _) = fresh("count");
    let seam = At::never();
    assert!(apply(&root, &the_edit(), &seam).unwrap());
    let after = snap(&root);
    let _ = fs::remove_dir_all(&root);
    (seam.count(), after)
}

#[test]
fn the_edit_lands_whole_and_leaves_nothing_in_flight() {
    let (_, after) = clean_run();
    assert_eq!(
        after.get("a"),
        Some(&Node::File(b"a1".to_vec(), 0o755)),
        "a replace keeps the mode"
    );
    assert_eq!(
        after
            .get("b/c")
            .map(|n| matches!(n, Node::File(b, _) if b == b"bc")),
        Some(true)
    );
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
    assert_eq!(in_flight(&after), Vec::<String>::new());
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
    assert_eq!(in_flight(&snap(&root)), Vec::<String>::new());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_failure_at_any_step_leaves_the_tree_as_it_was() {
    let (n, after) = clean_run();
    let mut failed = 0;
    for k in 1 ..= n {
        let (root, before) = fresh("fail");
        let r = apply(&root, &the_edit(), &At::only(k, Fault::Fail));
        let now = snap(&root);
        match r {
            Ok(_) => assert_eq!(now, after, "step {k} of {n}: a fault after the renames"),
            Err(ApplyError::Io {
                not_put_back,
                ..
            }) => {
                assert_eq!(not_put_back, Vec::<String>::new(), "step {k} of {n}");
                assert_eq!(
                    now, before,
                    "step {k} of {n} failed and the tree is not as it was"
                );
                failed += 1;
            },
            Err(e) => panic!("step {k} of {n}: {e:?}"),
        }
        let _ = fs::remove_dir_all(&root);
    }
    assert!(failed + 1 >= n, "{failed} of {n} steps failed the call");
}

#[test]
fn a_kill_at_any_step_is_finished_by_the_next_call_one_way_or_the_other() {
    let (n, after) = clean_run();
    let (mut back, mut on) = (0, 0);
    for k in 1 ..= n {
        let (root, before) = fresh("kill");
        assert!(
            matches!(
                apply(&root, &the_edit(), &At::only(k, Fault::Kill)),
                Err(ApplyError::Killed)
            ),
            "step {k}"
        );
        // the next call on the store finds the record first
        apply(&root, &Edit::new().put("other", "o"), &Clean).unwrap();
        let mut now = snap(&root);
        now.remove("other");
        if now == before {
            back += 1;
        } else {
            assert_eq!(
                now, after,
                "step {k} of {n}: the tree is neither as it was nor as the edit makes it"
            );
            on += 1;
        }
        let _ = fs::remove_dir_all(&root);
    }
    assert!(back > 0 && on > 0, "{back} put back, {on} finished");
}

#[test]
fn an_undo_that_also_fails_names_what_it_left_and_a_later_call_puts_it_back() {
    let (n, _) = clean_run();
    let mut named = 0;
    for k in 1 ..= n {
        let (root, before) = fresh("double");
        if let Err(ApplyError::Io {
            not_put_back,
            ..
        }) = apply(&root, &the_edit(), &At::from_on(k))
        {
            if !not_put_back.is_empty() {
                named += 1;
                recover(&root, &Clean).unwrap();
                assert_eq!(
                    snap(&root),
                    before,
                    "step {k} of {n}: named {not_put_back:?}"
                );
            }
        }
        let _ = fs::remove_dir_all(&root);
    }
    assert!(named > 0);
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
    let r = apply(&root, &the_edit(), &ChangesA);
    assert!(
        matches!(&r, Err(ApplyError::Moved(m)) if m == &["a"]),
        "{r:?}"
    );
    before.insert("a".into(), Node::File(b"changed meanwhile".to_vec(), 0o755));
    assert_eq!(snap(&root), before);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_running_call_s_record_is_left_alone_and_a_dead_one_s_is_cleared() {
    let root = scratch("live");
    let staged = root.join(format!("{TMP}staged-live"));
    fs::write(&staged, "s").unwrap();
    let at = root.join(format!("{TMP}edit-live"));
    let mut rec = fs::File::create(&at).unwrap();
    writeln!(rec, "name\t{}", staged.to_str().unwrap()).unwrap();
    rec.lock().unwrap();
    recover(&root, &Clean).unwrap();
    assert!(
        staged.exists() && at.exists(),
        "a running call's files were taken"
    );
    drop(rec);
    recover(&root, &Clean).unwrap();
    assert!(
        !staged.exists() && !at.exists(),
        "a dead call's files were left"
    );
    let _ = fs::remove_dir_all(&root);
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
