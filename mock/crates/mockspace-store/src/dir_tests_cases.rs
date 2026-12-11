//! Single cases of the directory write through its seam, beside the matrices of `dir_tests.rs`: the
//! second check, the copies a write keeps, the paths a failure names and what it leaves.

use super::*;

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

// Mutation: leave the copies a write kept where they are when the run ends. A test that runs a
// write over files under a scratch root takes the copies of those files away with the run.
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

// Mutation: leave out the directories the edit takes away from what a keeping directory may be.
#[test]
fn a_directory_the_edit_takes_away_is_no_keeping_directory() {
    let keep = mockspace_manifest::scratch::tempdir().unwrap();
    let root = keep.path().join("data");
    std::fs::create_dir_all(root.join("d/inner")).unwrap();
    let from = root.join("d/inner/new");
    let keeping = super::super::write::keeping;
    assert_eq!(keeping(&from, &BTreeSet::new()), root.join("d/inner"));
    let gone: BTreeSet<PathBuf> = [root.join("d/inner"), root.join("d")].into();
    assert_eq!(
        keeping(&from, &gone),
        root,
        "the nearest directory above that stands"
    );
    assert_eq!(
        keeping(&root.join("d/x/y"), &BTreeSet::new()),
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
