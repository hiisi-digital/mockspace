//! What the earlier model, with a record that a later call finishes, does in two cases its own
//! tests did not run: an undo that stops part way, and a file written between a kill and the next
//! call. Both are why this sketch's write keeps no record.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use recorded::{ApplyError, At, Clean, Edit, Fault, Seam, apply, recover};

fn scratch(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("sketch-recorded-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn read(root: &std::path::Path, p: &str) -> Option<String> {
    fs::read_to_string(root.join(p)).ok()
}

/// Fails the steps whose numbers it holds, counted from 1.
struct FailsAt(&'static [usize], Cell<usize>);
impl Seam for FailsAt {
    fn at(&self, _step: &'static str) -> Result<(), Fault> {
        let n = self.1.get() + 1;
        self.1.set(n);
        if self.0.contains(&n) { Err(Fault::Fail) } else { Ok(()) }
    }
}

#[test]
fn an_undo_that_stops_part_way_leaves_a_record_that_refuses_every_later_call() {
    let root = scratch("wedge");
    fs::write(root.join("a"), "a0").unwrap();
    fs::write(root.join("b"), "b0").unwrap();
    let edit = Edit::new()
        .replace("a", "a0", "a1")
        .replace("b", "b0", "b1")
        .put("c", "c1");
    // the record, three files staged, two linked aside, the commit mark, then the renames of a, b
    // and c: the tenth step is the rename of c, and the twelfth the undo of a
    let r = apply(&root, &edit, &FailsAt(&[10, 12], Cell::new(0)));
    assert!(
        matches!(&r, Err(ApplyError::Io { not_put_back, .. }) if not_put_back == &["a"]),
        "{r:?}"
    );
    let r = recover(&root, &Clean);
    assert!(
        matches!(&r, Err(ApplyError::Io { not_put_back, .. }) if not_put_back == &["b"]),
        "{r:?}"
    );
    assert_eq!(
        (read(&root, "a"), read(&root, "b")),
        (Some("a0".into()), Some("b0".into())),
        "the tree is as it was"
    );
    for _ in 0 .. 3 {
        let r = apply(&root, &Edit::new().put("other", "o"), &Clean);
        assert!(
            matches!(
                r,
                Err(ApplyError::Io {
                    step: "recover",
                    ..
                })
            ),
            "a later call went through: {r:?}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_later_call_puts_back_over_a_file_written_after_the_kill() {
    let root = scratch("clobber");
    fs::write(root.join("a"), "a0").unwrap();
    let edit = Edit::new().replace("a", "a0", "a1").put("c", "c1");
    // the record, two files staged, a linked aside, the commit mark, the rename of a, then of c
    let r = apply(&root, &edit, &At::only(7, Fault::Kill));
    assert!(matches!(r, Err(ApplyError::Killed)), "{r:?}");
    assert_eq!(read(&root, "a"), Some("a1".into()));
    // an editor, or any tool that is not the store, writes the file before the store is written again
    fs::write(root.join("a"), "edited by hand").unwrap();
    apply(&root, &Edit::new().put("other", "o"), &Clean).unwrap();
    assert_eq!(
        read(&root, "a"),
        Some("a0".into()),
        "the later call kept what was written after the kill"
    );
    let _ = fs::remove_dir_all(&root);
}
