//! An edit made from splices, run on every backend from one body: each file is a replace guarded by
//! the bytes its ranges were computed from, in the mode the file has.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use common::on_every_backend;
use mockspace_store::{Drift, Edit, Reapply, Splice, SpliceError, Store, StoreError};

const FILES: [(&str, &str); 3] = [
    ("a.txt", "alpha beta gamma\n"),
    ("dir/b.txt", "one two three\n"),
    ("c.txt", "red green blue\n"),
];

fn seed(store: &dyn Store) {
    let mut edit = Edit::new();
    for (path, text) in FILES {
        edit = edit.put(path, text);
    }
    store.apply(&edit, "seed", &Reapply).unwrap();
}

/// One splice per file, each putting a word in front of the second word.
fn splices() -> Vec<Splice> {
    FILES
        .iter()
        .map(|(path, text)| {
            let at = text.find(' ').unwrap() + 1;
            Splice::new(*path, *text)
                .insert(at, "[")
                .unwrap()
                .insert(at + text[at ..].find(' ').unwrap(), "]")
                .unwrap()
        })
        .collect()
}

fn edit_of(splices: Vec<Splice>) -> Edit {
    splices
        .into_iter()
        .fold(Edit::new(), |edit, splice| edit.splice(splice))
}

fn read(store: &dyn Store, path: &str) -> Option<String> {
    store
        .read(path)
        .unwrap()
        .map(|b| String::from_utf8(b).unwrap())
}

// Mutation: leave the base of a splice out of the guard, or write the files that did not move.
#[test]
fn an_edit_of_three_files_the_second_moved_writes_nothing_and_names_it() {
    on_every_backend(|name, store, _| {
        seed(store);
        let edit = edit_of(splices());
        store
            .apply(
                &Edit::new().put("dir/b.txt", "one two three\nmore\n"),
                "m",
                &Reapply,
            )
            .unwrap();
        let err = store.apply(&edit, "m", &Reapply).unwrap_err();
        match err {
            StoreError::Moved {
                files,
            } => assert_eq!(files, [("dir/b.txt".to_owned(), Drift::Changed)], "{name}"),
            other => panic!("{name}: not Moved: {other}"),
        }
        assert_eq!(read(store, "a.txt").as_deref(), Some(FILES[0].1), "{name}");
        assert_eq!(read(store, "c.txt").as_deref(), Some(FILES[2].1), "{name}");
        assert_eq!(
            read(store, "dir/b.txt").as_deref(),
            Some("one two three\nmore\n"),
            "{name}"
        );
    });
}

// Mutation: write the bytes of the base, or the ranges of one file into another.
#[test]
fn an_edit_of_three_splices_that_applies_writes_all_three_read_back_equal() {
    on_every_backend(|name, store, _| {
        seed(store);
        let splices = splices();
        let want: Vec<(String, Vec<u8>)> = splices
            .iter()
            .map(|s| (s.path().to_owned(), s.bytes()))
            .collect();
        assert!(
            store
                .apply(&edit_of(splices), "m", &Reapply)
                .unwrap()
                .changed
        );
        for (path, bytes) in want {
            assert_eq!(store.read(&path).unwrap(), Some(bytes), "{name}: {path}");
        }
        assert_eq!(
            read(store, "a.txt").as_deref(),
            Some("alpha [beta] gamma\n")
        );
    });
}

// Mutation: let two ranges that overlap through, so that the splice that exists is wrong.
#[test]
fn two_overlapping_ranges_are_refused_before_the_edit_exists() {
    on_every_backend(|name, store, _| {
        seed(store);
        let refused = Splice::new("a.txt", FILES[0].1)
            .replace(0, 8, "x")
            .unwrap()
            .replace(6, 10, "y");
        assert!(
            matches!(refused, Err(SpliceError::Overlaps { .. })),
            "{name}: {refused:?}"
        );
        // the splice that was refused cannot reach an edit, and the file is as it was
        let edit = Edit::new().splice(Splice::new("a.txt", FILES[0].1));
        assert!(edit.is_empty(), "{name}");
        assert_eq!(read(store, "a.txt").as_deref(), Some(FILES[0].1), "{name}");
    });
}

// Mutation: make the bytes of a splice depend on where it is written.
#[test]
fn the_same_splices_give_the_same_result_on_a_directory_and_on_a_ref() {
    let results = std::cell::RefCell::new(Vec::new());
    on_every_backend(|name, store, _| {
        seed(store);
        store.apply(&edit_of(splices()), "m", &Reapply).unwrap();
        results
            .borrow_mut()
            .push((name.to_owned(), store.snapshot().unwrap()));
    });
    let results = results.into_inner();
    assert_eq!(results.len(), 3);
    for (name, snapshot) in &results[1 ..] {
        assert_eq!(
            snapshot, &results[0].1,
            "{name} gives other bytes than {}",
            results[0].0
        );
    }
    assert_eq!(results[0].1["dir/b.txt"], b"one [two] three\n");
}

// Mutation: guard a splice of a file that is not there as if it were absent, or let it write.
#[test]
fn a_splice_of_a_file_over_a_missing_file_is_refused_as_gone() {
    on_every_backend(|name, store, _| {
        seed(store);
        let splice = Splice::new("a.txt", FILES[0].1).insert(0, ">").unwrap();
        store
            .apply(&Edit::new().remove("a.txt"), "m", &Reapply)
            .unwrap();
        let err = store
            .apply(&Edit::new().splice(splice), "m", &Reapply)
            .unwrap_err();
        match err {
            StoreError::Moved {
                files,
            } => assert_eq!(files, [("a.txt".to_owned(), Drift::Gone)], "{name}"),
            other => panic!("{name}: not Moved: {other}"),
        }
        assert_eq!(
            read(store, "a.txt"),
            None,
            "{name}: the file was made again"
        );
    });
}

// Mutation: let a create write over a file that has appeared.
#[test]
fn a_file_made_by_create_that_has_appeared_is_refused_as_appeared() {
    on_every_backend(|name, store, _| {
        let edit = Edit::new().create("new.txt", "mine");
        store
            .apply(&Edit::new().put("new.txt", "theirs"), "m", &Reapply)
            .unwrap();
        let err = store.apply(&edit, "m", &Reapply).unwrap_err();
        match err {
            StoreError::Moved {
                files,
            } => assert_eq!(files, [("new.txt".to_owned(), Drift::Appeared)], "{name}"),
            other => panic!("{name}: not Moved: {other}"),
        }
        assert_eq!(read(store, "new.txt").as_deref(), Some("theirs"), "{name}");
    });
}

// Mutation: drop a splice whose ranges give the bytes back, or leave its guard off.
#[test]
fn a_splice_that_gives_back_its_bytes_holds_the_file() {
    on_every_backend(|name, store, _| {
        seed(store);
        // an empty insert, and a range replaced by the bytes it spans
        let same = || {
            Edit::new().splice(
                Splice::new("a.txt", FILES[0].1)
                    .insert(3, "")
                    .unwrap()
                    .replace(6, 10, "beta")
                    .unwrap(),
            )
        };
        assert!(
            !store.apply(&same(), "m", &Reapply).unwrap().changed,
            "{name}"
        );
        store
            .apply(
                &Edit::new().put("a.txt", "alpha beta delta\n"),
                "m",
                &Reapply,
            )
            .unwrap();
        let err = store.apply(&same(), "m", &Reapply).unwrap_err();
        assert!(matches!(err, StoreError::Moved { .. }), "{name}: {err}");
    });
}

// Mutation: add a guarded entry for a splice that holds no range.
#[test]
fn a_splice_with_no_ranges_adds_no_entry() {
    on_every_backend(|name, store, _| {
        seed(store);
        let edit = Edit::new().splice(Splice::new("a.txt", FILES[0].1));
        assert!(edit.is_empty(), "{name}");
        // a file that changed since is no matter to an edit that does not hold it
        store
            .apply(&Edit::new().put("a.txt", "changed\n"), "m", &Reapply)
            .unwrap();
        assert!(
            !store.apply(&edit, "m", &Reapply).unwrap().changed,
            "{name}"
        );
        assert_eq!(read(store, "a.txt").as_deref(), Some("changed\n"), "{name}");
    });
}

// Mutation: write a splice as a plain file.
#[test]
fn a_splice_over_an_executable_file_leaves_it_executable() {
    on_every_backend(|name, store, exec_of| {
        store
            .apply(
                &Edit::new().put_exec("run.sh", "echo a\n").put("plain", "p"),
                "m",
                &Reapply,
            )
            .unwrap();
        let edit = Edit::new()
            .splice(Splice::new("run.sh", "echo a\n").insert(6, "b").unwrap())
            .splice(Splice::new("plain", "p").insert(1, "q").unwrap());
        store.apply(&edit, "m", &Reapply).unwrap();
        assert_eq!(
            read(store, "run.sh").as_deref(),
            Some("echo ab\n"),
            "{name}"
        );
        assert!(exec_of("run.sh"), "{name}: the splice made it plain");
        assert!(!exec_of("plain"), "{name}");
    });
}

// Mutation: let two splices of one file, or a splice and a put, through.
#[test]
fn two_splices_of_one_file_are_refused_before_anything_is_written() {
    on_every_backend(|name, store, _| {
        seed(store);
        let one = || Splice::new("a.txt", FILES[0].1).insert(0, "1").unwrap();
        let other = Splice::new("a.txt", FILES[0].1).insert(5, "2").unwrap();
        for (what, edit) in [
            ("two splices", Edit::new().splice(one()).splice(other)),
            (
                "a splice and a put",
                Edit::new().splice(one()).put("a.txt", "x"),
            ),
            (
                "a put and a splice",
                Edit::new().put("a.txt", "x").splice(one()),
            ),
        ] {
            let err = store.apply(&edit, "m", &Reapply).unwrap_err();
            assert!(
                matches!(&err, StoreError::InvalidPath { path, .. } if path == "a.txt"),
                "{name}, {what}: {err}"
            );
        }
        assert_eq!(read(store, "a.txt").as_deref(), Some(FILES[0].1), "{name}");
    });
}
