//! What an `Edit` says of its own entries, apart from any store.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use mockspace_store::{Edit, Guard, Splice, StoreError};

// Mutation: leave the mark in place when a plain put or a removal replaces an executable put.
#[test]
fn put_and_remove_clear_the_executable_mark() {
    let edit = Edit::new().put_exec("a", "x").put("a", "y");
    assert!(
        !edit.is_exec("a"),
        "a plain put over an executable one is plain"
    );
    let edit = Edit::new().put_exec("b", "x").remove("b");
    assert!(
        !edit.is_exec("b"),
        "a removal over an executable put leaves no mark"
    );
    assert_eq!(edit.entries().collect::<Vec<_>>(), [("b", None)]);
    let edit = Edit::new().put("c", "x").put_exec("c", "y");
    assert!(
        edit.is_exec("c"),
        "an executable put after a plain one is executable"
    );
}

// Mutation: keep the first entry of a path and drop the later ones.
#[test]
fn a_later_call_on_one_path_replaces_an_earlier_one() {
    let edit = Edit::new().put("p", "one").put("p", "two");
    assert_eq!(edit.entries().collect::<Vec<_>>(), [(
        "p",
        Some(&b"two"[..])
    )]);
    let edit = Edit::new().put("p", "one").remove("p");
    assert_eq!(edit.entries().collect::<Vec<_>>(), [("p", None)]);
    let edit = Edit::new().remove("p").put("p", "back");
    assert_eq!(edit.entries().collect::<Vec<_>>(), [(
        "p",
        Some(&b"back"[..])
    )]);
}

// Mutation: give the entries in the order they were added.
#[test]
fn entries_are_in_path_order() {
    let edit = Edit::new()
        .put("b/z", "1")
        .remove("a")
        .put("b/a", "2")
        .put("a/b", "3");
    let paths: Vec<&str> = edit.entries().map(|(p, _)| p).collect();
    assert_eq!(paths, ["a", "a/b", "b/a", "b/z"]);
}

type Call = fn(Edit, &str) -> Edit;

const UNGUARDED: [(&str, Call); 3] = [
    ("put", |e, p| e.put(p, "p")),
    ("put_exec", |e, p| e.put_exec(p, "x")),
    ("remove", |e, p| e.remove(p)),
];

const GUARDED: [(&str, Call); 3] = [
    ("replace", |e, p| e.replace(p, "from", "to")),
    ("create", |e, p| e.create(p, "new")),
    ("remove_holding", |e, p| e.remove_holding(p, "from")),
];

// Mutation: the guard is dropped from the entry a guarded call makes, or put on one that has none.
#[test]
fn an_entry_carries_the_guard_its_call_gives() {
    let edit = Edit::new()
        .put("a", "1")
        .put_exec("b", "1")
        .remove("c")
        .replace("d", "from", "to")
        .create("e", "new")
        .remove_holding("f", "gone");
    for unguarded in ["a", "b", "c", "nothing"] {
        assert_eq!(edit.guard(unguarded), None, "{unguarded}");
    }
    assert_eq!(edit.guard("d"), Some(&Guard::Holds(b"from".to_vec())));
    assert_eq!(edit.guard("e"), Some(&Guard::Absent));
    assert_eq!(edit.guard("f"), Some(&Guard::Holds(b"gone".to_vec())));
    assert_eq!(
        edit.entries().collect::<Vec<_>>(),
        [
            ("a", Some(&b"1"[..])),
            ("b", Some(&b"1"[..])),
            ("c", None),
            ("d", Some(&b"to"[..])),
            ("e", Some(&b"new"[..])),
            ("f", None),
        ],
        "a guarded entry puts or removes as an unguarded one does"
    );
    assert!(
        edit.validate().is_ok(),
        "each of them is the only entry of its path"
    );
}

// Mutation: refuse a path given twice only where both entries are guarded, or only where the guarded
// one comes first.
#[test]
fn a_guarded_entry_and_another_on_one_path_are_refused() {
    let every: Vec<(&str, Call)> = UNGUARDED.iter().chain(&GUARDED).copied().collect();
    let mut pairs = 0;
    for (first_name, first) in &every {
        for (second_name, second) in &every {
            let guarded = |name: &str| GUARDED.iter().any(|(g, _)| g == &name);
            if !guarded(first_name) && !guarded(second_name) {
                continue;
            }
            let edit = second(first(Edit::new().put("ok", "1"), "p"), "p");
            match edit.validate() {
                Err(StoreError::InvalidPath {
                    path,
                    ..
                }) => {
                    assert_eq!(path, "p", "{first_name} then {second_name}");
                },
                other => panic!("{first_name} then {second_name}: {other:?}"),
            }
            pairs += 1;
        }
    }
    assert_eq!(pairs, 27, "every pair with a guarded entry in it");
}

// Mutation: let a path given twice stay refused after a later unguarded call, or refuse two
// unguarded ones.
#[test]
fn two_unguarded_entries_on_one_path_keep_the_later() {
    for (first_name, first) in UNGUARDED {
        for (second_name, second) in UNGUARDED {
            let edit = second(first(Edit::new(), "p"), "p");
            let alone = second(Edit::new(), "p");
            let what = format!("{first_name} then {second_name}");
            assert!(edit.validate().is_ok(), "{what}");
            assert_eq!(
                edit.entries().collect::<Vec<_>>(),
                alone.entries().collect::<Vec<_>>(),
                "{what}"
            );
            assert_eq!(edit.is_exec("p"), alone.is_exec("p"), "{what}");
            assert_eq!(edit.guard("p"), None, "{what}");
            assert_eq!(edit, alone, "{what}: the edit is the later one alone");
        }
    }
}

// Mutation: guard the splice by its new bytes, or add the entry of a splice with no range.
#[test]
fn a_splice_is_a_replace_of_the_whole_file_guarded_by_its_base() {
    let splice = Splice::new("f", "abcdef")
        .replace(1, 3, "XY")
        .unwrap()
        .insert(6, "!")
        .unwrap();
    let edit = Edit::new().splice(splice);
    assert_eq!(edit, Edit::new().replace("f", "abcdef", "aXYdef!"));
    assert_eq!(edit.guard("f"), Some(&Guard::Holds(b"abcdef".to_vec())));
    let none = Edit::new().splice(Splice::new("g", "abc"));
    assert!(none.is_empty(), "a splice with no range adds no entry");
}

// Mutation: let a second splice of one file replace the first.
#[test]
fn two_splices_of_one_file_make_the_edit_invalid() {
    let one = Splice::new("f", "abc").insert(0, "1").unwrap();
    let two = Splice::new("f", "abc").insert(3, "2").unwrap();
    let edit = Edit::new().splice(one).splice(two);
    assert!(matches!(
        edit.validate(),
        Err(StoreError::InvalidPath { path, .. }) if path == "f"
    ));
}
