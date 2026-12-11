use std::os::unix::fs::PermissionsExt;

use mockspace_store::test_support::{Remote, git};
use mockspace_store::{DirStore, Edit, Reapply, RefPair, RefStore, RetryPolicy, Store};

#[test]
fn a_put_over_an_executable_file_on_the_directory_backend() {
    let root = std::env::temp_dir().join(format!("sketch-modes-dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let script = root.join("run.sh");
    std::fs::write(&script, "#!/bin/sh\necho 1\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let store = DirStore::new(&root);
    store
        .apply(
            &Edit::new().put("run.sh", "#!/bin/sh\necho 2\n"),
            "m",
            &Reapply,
        )
        .unwrap();
    let mode = std::fs::metadata(&script).unwrap().permissions().mode() & 0o777;
    println!("directory backend, `put` over a 0755 file, mode after: {mode:o}");
    assert_eq!(mode, 0o755, "the file lost its executable bits");
}

#[test]
fn a_put_marked_executable_on_the_directory_backend() {
    let root = std::env::temp_dir().join(format!("sketch-modes-dirx-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let store = DirStore::new(&root);
    store
        .apply(
            &Edit::new().put_exec("run.sh", "#!/bin/sh\n"),
            "m",
            &Reapply,
        )
        .unwrap();
    let mode = std::fs::metadata(root.join("run.sh"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    println!("directory backend, `put_exec` of a new file, mode after: {mode:o}");
    assert_eq!(
        mode & 0o111,
        0o111,
        "put_exec wrote a file that is not executable"
    );
}

#[test]
fn a_put_over_an_executable_file_on_the_ref_backend() {
    let remote = Remote::new();
    let dir = remote.clone_dir("a");
    let store = RefStore::new(
        &dir,
        remote.bare.to_str().unwrap(),
        RefPair::ref_form("probe/modes").unwrap(),
    )
    .with_retry(RetryPolicy::immediate(3));
    store.refresh().unwrap();
    store
        .apply(
            &Edit::new().put_exec("run.sh", "#!/bin/sh\necho 1\n"),
            "one",
            &Reapply,
        )
        .unwrap();
    store
        .apply(
            &Edit::new().put("run.sh", "#!/bin/sh\necho 2\n"),
            "two",
            &Reapply,
        )
        .unwrap();
    let listing = git(&remote.bare, &["ls-tree", "refs/mock/probe/modes"]);
    println!("ref backend, `put` over a 100755 file, entry after: {listing}");
    assert!(
        listing.starts_with("100755 "),
        "the file lost its executable mode: {listing}"
    );
}
