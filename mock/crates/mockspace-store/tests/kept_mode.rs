//! The third mode of an entry: the mode the file has on the state written on. A replace keeps it, a
//! create makes a plain file, and a mode another writer changed since the edit was computed is kept,
//! since the guard is of bytes only.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use std::os::unix::fs::PermissionsExt;

use common::World;
use mockspace_store::{DirStore, Edit, Reapply, RefPair, RefStore, RetryPolicy, Store};

fn mode_of(path: &std::path::Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

/// Runs `body` on a directory, on a ref and on a branch, each empty. `exec_of` says whether the
/// file at a path is executable there, and `body` is told which backend it runs on.
fn on_every_backend(body: impl Fn(&str, &dyn Store, &dyn Fn(&str) -> bool)) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    body("directory", &DirStore::new(&root), &|p| {
        mode_of(&root.join(p)) & 0o111 != 0
    });
    for (name, pair, reference) in [
        (
            "ref",
            RefPair::ref_form("registry/probe").unwrap(),
            "refs/mock/registry/probe",
        ),
        (
            "branch",
            RefPair::branch_form("registry/probe").unwrap(),
            "refs/heads/mock/registry/probe",
        ),
    ] {
        let w = World::new();
        let store =
            RefStore::new(w.clone_dir("a"), w.remote(), pair).with_retry(RetryPolicy::immediate(3));
        body(name, &store, &|p| {
            common::git(&w.bare, &["ls-tree", "-r", reference])
                .lines()
                .find(|l| l.ends_with(&format!("\t{p}")))
                .is_some_and(|l| l.starts_with("100755 "))
        });
    }
}

// Mutation: write a replace as a plain file, as a put does.
#[test]
fn a_replace_over_an_executable_file_leaves_it_executable() {
    on_every_backend(|name, store, exec_of| {
        store
            .apply(
                &Edit::new().put_exec("run.sh", "#!/bin/sh\n"),
                "seed",
                &Reapply,
            )
            .unwrap();
        assert!(exec_of("run.sh"), "{name}: the seed is executable");
        let applied = store
            .apply(
                &Edit::new().replace("run.sh", "#!/bin/sh\n", "#!/bin/sh\necho\n"),
                "m",
                &Reapply,
            )
            .unwrap();
        assert!(applied.changed, "{name}");
        assert!(exec_of("run.sh"), "{name}: the replace made it plain");
        assert_eq!(
            store.read("run.sh").unwrap().as_deref(),
            Some(&b"#!/bin/sh\necho\n"[..]),
            "{name}"
        );
    });
}

// Mutation: write a replace as an executable file, or give a new file the executable bits.
#[test]
fn a_replace_over_a_plain_file_leaves_it_plain() {
    on_every_backend(|name, store, exec_of| {
        store
            .apply(&Edit::new().put("a", "0"), "seed", &Reapply)
            .unwrap();
        store
            .apply(
                &Edit::new().replace("a", "0", "1").create("made", "new"),
                "m",
                &Reapply,
            )
            .unwrap();
        assert!(!exec_of("a"), "{name}");
        assert!(!exec_of("made"), "{name}: a created file is plain");
    });
}

// Mutation: take the mode from the edit's own idea of the file and not from the state it is written
// on, or let a mode that changed count as a file that moved.
#[test]
fn a_mode_changed_meanwhile_is_not_a_moved_file_and_is_kept() {
    on_every_backend(|name, store, exec_of| {
        store
            .apply(&Edit::new().put("a", "0").put("b", "0"), "seed", &Reapply)
            .unwrap();
        let edit = Edit::new().replace("a", "0", "1").replace("b", "0", "1");
        // another writer makes `a` executable and leaves its bytes
        store
            .apply(&Edit::new().put_exec("a", "0"), "meanwhile", &Reapply)
            .unwrap();
        store.apply(&edit, "m", &Reapply).unwrap();
        assert!(exec_of("a"), "{name}: the mode the state had is kept");
        assert!(!exec_of("b"), "{name}");
        assert_eq!(
            store.read("a").unwrap().as_deref(),
            Some(&b"1"[..]),
            "{name}"
        );
    });
}

// Mutation: a replace of the bytes the file holds writes the file again in its mode.
#[test]
fn a_replace_of_the_same_bytes_changes_no_mode() {
    on_every_backend(|name, store, exec_of| {
        store
            .apply(&Edit::new().put_exec("run.sh", "x"), "seed", &Reapply)
            .unwrap();
        let applied = store
            .apply(&Edit::new().replace("run.sh", "x", "x"), "m", &Reapply)
            .unwrap();
        assert!(!applied.changed, "{name}");
        assert!(exec_of("run.sh"), "{name}");
    });
}

// Mutation: start the staged file from the bits of a new file, and the bits the replaced file had
// are lost.
#[test]
fn a_replace_keeps_every_bit_of_the_file_it_replaces_on_a_directory() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    let store = DirStore::new(&root);
    store
        .apply(
            &Edit::new().put("a", "0").put("b", "0").put("c", "0"),
            "seed",
            &Reapply,
        )
        .unwrap();
    let modes = [("a", 0o755), ("b", 0o750), ("c", 0o640)];
    for (path, mode) in modes {
        std::fs::set_permissions(root.join(path), std::fs::Permissions::from_mode(mode)).unwrap();
    }
    store
        .apply(
            &Edit::new()
                .replace("a", "0", "1")
                .replace("b", "0", "1")
                .replace("c", "0", "1"),
            "m",
            &Reapply,
        )
        .unwrap();
    for (path, mode) in modes {
        assert_eq!(mode_of(&root.join(path)), mode, "{path}");
    }
}
