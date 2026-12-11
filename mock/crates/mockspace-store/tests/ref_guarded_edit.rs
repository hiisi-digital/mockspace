//! The guard on the ref backend: it is checked against the tip the commit is built on, after the
//! hook has had its say on a tip that moved, and again where a lost lease sends the write round.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

mod common;

use common::{MOCK_REF, World, git_shim, store};
use mockspace_store::{Drift, Edit, MergeRefusal, Reader, Reapply, Store, StoreError};

/// A clone `a` that has written `f` and `g`, and the tip it was at then.
fn seeded(w: &World) -> (mockspace_store::RefStore, String) {
    let a = store(w, "a");
    a.apply(&Edit::new().put("f", "f0").put("g", "g0"), "seed", &Reapply)
        .unwrap();
    let old = a.local_tip().unwrap().unwrap();
    (a, old)
}

// Mutation: check the guard against the tip the edit was built on and not the one the commit is
// built on, or refuse an edit because the tip moved at all.
#[test]
fn a_tip_that_moved_over_another_file_lets_a_guarded_edit_through() {
    let w = World::new();
    let (a, old) = seeded(&w);
    a.apply(&Edit::new().put("g", "g1"), "other file", &Reapply)
        .unwrap();
    let b = store(&w, "b");
    b.refresh().unwrap();
    let applied = b
        .apply_from(
            Some(&old),
            &Edit::new().replace("f", "f0", "f1"),
            "guarded",
            &Reapply,
        )
        .unwrap();
    assert!(applied.changed);
    assert_eq!(w.file(MOCK_REF, "f").as_deref(), Some("f1"));
    assert_eq!(w.file(MOCK_REF, "g").as_deref(), Some("g1"));
}

// Mutation: leave the guard out of the check that runs after the hook.
#[test]
fn a_tip_that_moved_over_a_guarded_file_refuses_it() {
    let w = World::new();
    let (a, old) = seeded(&w);
    a.apply(&Edit::new().put("f", "f-won"), "the winner", &Reapply)
        .unwrap();
    let b = store(&w, "b");
    b.refresh().unwrap();
    let tip = w.tip(MOCK_REF);
    let err = b
        .apply_from(
            Some(&old),
            &Edit::new().replace("f", "f0", "f1"),
            "guarded",
            &Reapply,
        )
        .unwrap_err();
    match err {
        StoreError::Moved {
            files,
        } => assert_eq!(files, [("f".to_owned(), Drift::Changed)]),
        other => panic!("not Moved: {other}"),
    }
    assert_eq!(w.tip(MOCK_REF), tip, "nothing was pushed");
    assert_eq!(w.file(MOCK_REF, "f").as_deref(), Some("f-won"));
}

// Mutation: carry the guards of the edit over to the edit a hook returns.
#[test]
fn a_hook_that_returns_a_fresh_edit_drops_the_guards() {
    let w = World::new();
    let (a, old) = seeded(&w);
    a.apply(&Edit::new().put("f", "f-won"), "the winner", &Reapply)
        .unwrap();
    let b = store(&w, "b");
    b.refresh().unwrap();
    let fresh = |_tip: &dyn Reader, ours: &Edit| -> Result<Edit, MergeRefusal> {
        assert!(ours.guard("f").is_some(), "the hook is given the guard");
        let fresh = Edit::new().put("f", "fresh");
        assert_eq!(fresh.guard("f"), None, "a fresh edit has no guard");
        Ok(fresh)
    };
    let applied = b
        .apply_from(
            Some(&old),
            &Edit::new().replace("f", "f0", "f1"),
            "guarded",
            &fresh,
        )
        .unwrap();
    assert!(applied.changed);
    assert_eq!(
        w.file(MOCK_REF, "f").as_deref(),
        Some("fresh"),
        "the hook took over from the guard"
    );
}

// Mutation: skip the check of the edit a hook returns against the tip it is built on.
#[test]
fn a_hook_s_edit_that_clashes_with_the_tip_is_refused() {
    let w = World::new();
    let (a, old) = seeded(&w);
    a.apply(&Edit::new().put("d", "now a file"), "the winner", &Reapply)
        .unwrap();
    let b = store(&w, "b");
    b.refresh().unwrap();
    let tip = w.tip(MOCK_REF);
    let under_a_file = |_tip: &dyn Reader, _ours: &Edit| -> Result<Edit, MergeRefusal> {
        Ok(Edit::new().put("d/under", "x"))
    };
    let err = b
        .apply_from(Some(&old), &Edit::new().put("h", "1"), "m", &under_a_file)
        .unwrap_err();
    assert!(matches!(err, StoreError::InvalidPath { .. }), "{err}");
    assert_eq!(w.tip(MOCK_REF), tip, "nothing was pushed");
}

// Mutation: check the guards on the first attempt only.
#[test]
fn a_guard_is_checked_again_when_the_lease_is_lost() {
    let w = World::new();
    let (a, _) = seeded(&w);
    let tip = a.local_tip().unwrap().unwrap();
    let rival = w.competing_commit(&tip, "f", "f-rival");
    let mark = w.dir.path().join("rival-pushed");
    let shim = git_shim(
        &w,
        &format!(
            "    [ -e '{m}' ] || {{ touch '{m}'; git -C '{bare}' update-ref {MOCK_REF} {rival}; }}",
            m = mark.display(),
            bare = w.bare.display(),
        ),
        "",
    );
    let b = store(&w, "b").with_git_program(&shim);
    b.refresh().unwrap();
    let err = b
        .apply(&Edit::new().replace("f", "f0", "f1"), "guarded", &Reapply)
        .unwrap_err();
    match err {
        StoreError::Moved {
            files,
        } => assert_eq!(files, [("f".to_owned(), Drift::Changed)]),
        other => panic!("not Moved: {other}"),
    }
    assert_eq!(
        w.file(MOCK_REF, "f").as_deref(),
        Some("f-rival"),
        "the rival's file stands"
    );
}
