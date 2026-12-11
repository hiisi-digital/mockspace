//! A removal that finds its path already gone, through the seam of the directory write.

use super::*;

// Mutation: name the path of a removal that found nothing to remove among the paths the edit
// changed.
#[test]
fn a_removal_that_finds_its_path_gone_is_not_named_as_changed() {
    let run = fresh(&[]);
    write(&run.root, "a", "a0", 0o644);
    write(&run.root, "g", "g0", 0o644);
    let edit = Edit::new().put("a", "a1").remove("g").put("z", "z1");
    let root = run.root.clone();
    // another writer takes `g` away after the plan sees it. Two names staged, the step before the
    // second check, the removal of `g`, then the renames of `a` and `z`: the sixth step is `z`
    let seam = At::only(6, Fault::Fail).changing(move || {
        std::fs::remove_file(root.join("g")).unwrap();
    });
    let Outcome::Failed(err) = self::run(&run.store, &edit, &seam) else {
        panic!("the sixth step did not fail");
    };
    assert_eq!(seam.log.borrow()[3], "remove");
    assert_eq!(seam.log.borrow()[5], "rename");
    assert_eq!(named(&err), ["a"], "{err}");
    assert_eq!(read(&run.root, "g"), None);
    assert_eq!(in_flight(&run.root), 0);
}
