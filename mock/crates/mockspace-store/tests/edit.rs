//! What an `Edit` says of its own entries, apart from any store.

use mockspace_store::Edit;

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
