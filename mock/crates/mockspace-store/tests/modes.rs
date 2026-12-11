//! What a write leaves of a file's mode: one rule on every backend. Executable adds the bit to each
//! class that can read, plain clears it on every class, and the other bits stay as the file had them.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::World;
use mockspace_store::{DirStore, Edit, Reapply, RefPair, RefStore, RetryPolicy, Store};

fn mode_of(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn directory() -> (tempfile::TempDir, DirStore, std::path::PathBuf) {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let root = d.path().join("data");
    (d, DirStore::new(&root), root)
}

// Mutation: write a file with the process's default permissions whatever the entry asks for, as
// the directory backend did before it took the rule.
#[test]
fn put_exec_makes_an_executable_file_on_a_directory() {
    let (_keep, store, root) = directory();
    store
        .apply(
            &Edit::new()
                .put_exec("run.sh", "#!/bin/sh\n")
                .put("plain", "p"),
            "m",
            &Reapply,
        )
        .unwrap();
    let new = mode_of(&root.join("plain"));
    assert_eq!(new & 0o111, 0, "a plain file has no executable bit");
    let run = mode_of(&root.join("run.sh"));
    assert_ne!(
        run & 0o100,
        0,
        "the owner of an executable file can execute it"
    );
    // executable adds the bit to each class that can read, over files of known bits
    for (n, (before, want)) in
        [(0o644, 0o755), (0o640, 0o750), (0o600, 0o700), (0o444, 0o555), (0o664, 0o775)]
            .into_iter()
            .enumerate()
    {
        set_mode(&root.join("plain"), before);
        store
            .apply(
                &Edit::new().put_exec("plain", format!("run {n}")),
                "m",
                &Reapply,
            )
            .unwrap();
        assert_eq!(
            mode_of(&root.join("plain")),
            want,
            "an executable put over {before:o}"
        );
    }
}

// Mutation: write the staged file with the bits of a new file instead of those of the file it
// replaces; 0750 then comes back as the default and the group bits are lost.
#[test]
fn a_plain_put_clears_the_executable_bits_and_keeps_the_rest() {
    let (_keep, store, root) = directory();
    store
        .apply(
            &Edit::new().put("a", "0").put("b", "0").put("c", "0"),
            "m",
            &Reapply,
        )
        .unwrap();
    for (path, mode) in [("a", 0o755), ("b", 0o750), ("c", 0o640)] {
        set_mode(&root.join(path), mode);
    }
    store
        .apply(
            &Edit::new().put("a", "1").put("b", "1").put("c", "1"),
            "m",
            &Reapply,
        )
        .unwrap();
    assert_eq!(mode_of(&root.join("a")), 0o644, "0755 gives 0644");
    assert_eq!(mode_of(&root.join("b")), 0o640, "0750 gives 0640");
    assert_eq!(
        mode_of(&root.join("c")),
        0o640,
        "no executable bit to clear leaves the file as it was"
    );
}

/// A put of the same bytes in the other mode changes the file, and in the same mode changes nothing.
fn same_bytes_other_mode(store: &dyn Store, exec_of: &dyn Fn(&str) -> bool) {
    store
        .apply(&Edit::new().put("script", "same\n"), "plain", &Reapply)
        .unwrap();
    assert!(!exec_of("script"));
    let r = store
        .apply(&Edit::new().put_exec("script", "same\n"), "exec", &Reapply)
        .unwrap();
    assert!(
        r.changed,
        "the same bytes in the executable mode are a change"
    );
    assert!(exec_of("script"), "and the file is executable");
    let r = store
        .apply(
            &Edit::new().put_exec("script", "same\n"),
            "exec again",
            &Reapply,
        )
        .unwrap();
    assert!(!r.changed, "the same bytes in the same mode are none");
    let r = store
        .apply(
            &Edit::new().put("script", "same\n"),
            "plain again",
            &Reapply,
        )
        .unwrap();
    assert!(r.changed, "the same bytes in the plain mode are a change");
    assert!(!exec_of("script"), "and the file is plain");
}

// Mutation: skip a put whose bytes are the file's, whatever its mode.
#[test]
fn a_put_of_the_same_bytes_in_another_mode_changes_the_mode() {
    let (_keep, store, root) = directory();
    same_bytes_other_mode(&store, &|p| mode_of(&root.join(p)) & 0o111 != 0);

    let w = World::new();
    let store = RefStore::new(
        w.clone_dir("a"),
        w.remote(),
        RefPair::ref_form("registry/probe").unwrap(),
    )
    .with_retry(RetryPolicy::immediate(3));
    same_bytes_other_mode(&store, &|p| exec_on(&w, "refs/mock/registry/probe", p));

    let w = World::new();
    let store = RefStore::new(
        w.clone_dir("a"),
        w.remote(),
        RefPair::branch_form("registry/probe").unwrap(),
    )
    .with_retry(RetryPolicy::immediate(3));
    same_bytes_other_mode(&store, &|p| {
        exec_on(&w, "refs/heads/mock/registry/probe", p)
    });
}

fn exec_on(w: &World, reference: &str, path: &str) -> bool {
    let tree = common::git(&w.bare, &["ls-tree", "-r", reference]);
    tree.lines()
        .find(|l| l.ends_with(&format!("\t{path}")))
        .is_some_and(|l| l.starts_with("100755 "))
}
