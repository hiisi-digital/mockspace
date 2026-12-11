use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use mockspace_store::{DirStore, Edit, Reapply, Store};
use sketch_a_directory_write_staged_leaves_nothing_when_a_later_file_fails::staged_apply;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sketch-staged-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Two files that exist, then a third that is a link into a directory that is not there: a write
/// to it fails after the two before it were written.
fn failing_in_the_third(root: &Path) {
    fs::write(root.join("a"), "a0").unwrap();
    fs::write(root.join("b"), "b0").unwrap();
    symlink(root.join("missing/deeper/f"), root.join("c")).unwrap();
}

/// Two files that exist, then a third that is a link to a directory holding a file: the write of
/// it is made and its rename over the directory fails.
fn failing_in_the_rename(root: &Path) {
    fs::write(root.join("a"), "a0").unwrap();
    fs::write(root.join("b"), "b0").unwrap();
    fs::create_dir_all(root.join("dir")).unwrap();
    fs::write(root.join("dir/x"), "x").unwrap();
    symlink(root.join("dir"), root.join("c")).unwrap();
}

fn leftovers(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for e in fs::read_dir(root).unwrap() {
        let name = e.unwrap().file_name().to_string_lossy().into_owned();
        if name.starts_with(".sketch-tmp-") || name.starts_with(".mockspace-store-tmp-") {
            out.push(name);
        }
    }
    out
}

#[test]
fn the_store_today_leaves_the_earlier_files_written_when_a_later_one_fails() {
    let root = scratch("today");
    failing_in_the_third(&root);
    let err = DirStore::new(&root)
        .apply(
            &Edit::new().put("a", "a1").put("b", "b1").put("c", "c1"),
            "m",
            &Reapply,
        )
        .unwrap_err();
    println!("{err}");
    assert_eq!(fs::read_to_string(root.join("a")).unwrap(), "a1");
    assert_eq!(fs::read_to_string(root.join("b")).unwrap(), "b1");
}

#[test]
fn a_staged_write_leaves_every_file_as_it_was_when_a_later_one_cannot_be_written() {
    let root = scratch("staging");
    failing_in_the_third(&root);
    let err = staged_apply(&root, &[("a", b"a1"), ("b", b"b1"), ("c", b"c1")]).unwrap_err();
    println!("{err}");
    assert_eq!(fs::read_to_string(root.join("a")).unwrap(), "a0");
    assert_eq!(fs::read_to_string(root.join("b")).unwrap(), "b0");
    assert_eq!(leftovers(&root), Vec::<String>::new());
}

#[test]
fn a_staged_write_puts_back_what_the_renames_before_a_failed_one_had_changed() {
    let root = scratch("rollback");
    failing_in_the_rename(&root);
    let err = staged_apply(&root, &[("a", b"a1"), ("b", b"b1"), ("c", b"c1")]).unwrap_err();
    println!("{err}");
    assert_eq!(fs::read_to_string(root.join("a")).unwrap(), "a0");
    assert_eq!(fs::read_to_string(root.join("b")).unwrap(), "b0");
    assert_eq!(fs::read_to_string(root.join("dir/x")).unwrap(), "x");
    assert_eq!(leftovers(&root), Vec::<String>::new());
}

#[test]
fn a_staged_write_that_can_be_made_writes_every_file_and_leaves_nothing_beside_them() {
    let root = scratch("whole");
    fs::write(root.join("a"), "a0").unwrap();
    staged_apply(&root, &[("a", b"a1"), ("b", b"b1")]).unwrap();
    assert_eq!(fs::read_to_string(root.join("a")).unwrap(), "a1");
    assert_eq!(fs::read_to_string(root.join("b")).unwrap(), "b1");
    assert_eq!(leftovers(&root), Vec::<String>::new());
}
