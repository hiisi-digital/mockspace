//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The renames of a transition: the plan and its check, the call that refuses an existing target,
//! the move back where one fails part way, and the report where moving back fails as well.

use std::collections::BTreeMap;
use std::path::Path;
use std::{fs, io};

use super::harness::{Scratch, Verb};
use crate::design_round::{
    NoReplace,
    RenamePlan,
    Renamer,
    link_then,
    link_then_remove,
    rename_or_fall_back,
    the_call_is_not_offered,
};

const DOC: &str = "202612120900_changelist.doc.md";
const DOC_LOCK: &str = "202612120900_changelist.doc.lock.md";

/// A directory holding each `(name, text)`.
fn dir_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

/// Every file of `dir` with its text.
fn texts(dir: &Path) -> BTreeMap<String, String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                fs::read_to_string(entry.path()).unwrap(),
            )
        })
        .collect()
}

fn of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect()
}

fn moves(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// The system's own rename, except onto the named files, which it refuses: the seam made to fail.
struct Failing(&'static [&'static str]);

impl Renamer for Failing {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let name = to.file_name().unwrap().to_string_lossy().into_owned();
        if self.0.contains(&name.as_str()) {
            return Err(io::Error::other("refused by the seam"));
        }
        NoReplace.rename(from, to)
    }
}

/// No plan is made over a target that exists or one two renames share, and the plan that would
/// make one is refused with the file in the way named. An unlock over a doc changelist beside the
/// lock keeps both texts, each under a name that does not exist.
#[test]
fn no_transition_renames_onto_a_file_that_exists_and_nothing_moves_when_one_would() {
    let dir = dir_with(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n")]);
    let before = texts(dir.path());

    let refused = RenamePlan::check(dir.path(), moves(&[("a", "b")]))
        .err()
        .unwrap();
    assert!(refused.contains("b already exists"), "{refused}");
    let refused = RenamePlan::check(dir.path(), moves(&[("a", "x"), ("c", "x")]))
        .err()
        .unwrap();
    assert!(
        refused.contains("a and c would both be renamed to x"),
        "{refused}"
    );
    // A plan that is whole is checked and moves nothing by itself.
    assert!(RenamePlan::check(dir.path(), moves(&[("a", "x"), ("c", "y")])).is_ok());
    assert_eq!(texts(dir.path()), before);

    // The verb: an unlock over a doc changelist beside the lock deprecates that changelist first
    // and the lock after it, each under a name that does not exist, so nothing is in the way and
    // both texts stay.
    let scratch = Scratch::new(&[(DOC_LOCK, "L\n"), (DOC, "T\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(
        scratch.files(),
        of(&[
            ("202612120900_changelist.doc.deprecated.md", "T\n"),
            ("202612120900_changelist.doc.deprecated.2.md", "L\n"),
        ])
    );
}

/// The call that makes each rename refuses a target made after the plan was checked, and both
/// texts stay.
#[test]
fn a_rename_refuses_a_target_made_after_the_plan_was_checked() {
    let dir = dir_with(&[("a", "A\n")]);
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "b")])).unwrap();
    fs::write(dir.path().join("b"), "made after the check\n").unwrap();

    let refused = plan.apply(&NoReplace).err().unwrap();
    assert!(refused.contains("rename a → b"), "{refused}");
    assert_eq!(
        texts(dir.path()),
        of(&[("a", "A\n"), ("b", "made after the check\n")])
    );
}

/// The control of the test above: with no file in the way the same plan is made.
#[test]
fn a_plan_with_nothing_in_the_way_is_made_whole() {
    let dir = dir_with(&[("a", "A\n"), ("c", "C\n")]);
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "b"), ("c", "d")])).unwrap();
    plan.apply(&NoReplace).unwrap();
    assert_eq!(texts(dir.path()), of(&[("b", "A\n"), ("d", "C\n")]));
}

/// A rename that fails after two were made moves the two back, and nothing is changed.
#[test]
fn a_rename_failing_part_way_moves_the_done_ones_back() {
    let dir = dir_with(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n")]);
    let before = texts(dir.path());
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "x"), ("b", "y"), ("c", "z")])).unwrap();

    let refused = plan.apply(&Failing(&["z"])).err().unwrap();
    assert!(refused.contains("rename c → z"), "{refused}");
    assert!(refused.contains("moved back"), "{refused}");
    assert_eq!(texts(dir.path()), before);
}

/// Where moving back fails as well, the report names every file of the plan with where its text
/// is, and the texts are where it says.
#[test]
fn a_move_back_that_fails_names_every_file_and_where_its_text_is() {
    let dir = dir_with(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n")]);
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "x"), ("b", "y"), ("c", "z")])).unwrap();

    // The third rename fails, and so does moving the first back onto its old name.
    let said = plan.apply(&Failing(&["z", "a"])).err().unwrap();
    assert!(said.contains("rename c → z"), "{said}");
    assert!(said.contains("x holds the text of a"), "{said}");
    assert!(said.contains("b holds its own text"), "{said}");
    assert!(said.contains("c holds its own text"), "{said}");
    assert!(
        !said.contains("y holds"),
        "the second was moved back: {said}"
    );
    // And the texts are where it says.
    assert_eq!(
        texts(dir.path()),
        of(&[("x", "A\n"), ("b", "B\n"), ("c", "C\n")])
    );
}

/// The fallback's rename onto `linked`, whose link is made and whose removal of the old name fails,
/// and the system's own rename elsewhere, except onto the files named in `refuses`.
struct LinkedNotRemoved {
    linked:  &'static str,
    refuses: &'static [&'static str],
}

impl Renamer for LinkedNotRemoved {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let name = to.file_name().unwrap().to_string_lossy().into_owned();
        if self.refuses.contains(&name.as_str()) {
            return Err(io::Error::other("refused by the seam"));
        }
        if name == self.linked {
            return link_then(from, to, |_| Err(io::Error::other("busy")));
        }
        NoReplace.rename(from, to)
    }
}

/// A rename that links and then fails to remove the old name leaves the text under both names, and
/// says so, naming them, where it used to say that nothing is changed.
#[test]
fn a_fallback_rename_that_links_and_cannot_remove_says_the_text_stands_under_both_names() {
    let dir = dir_with(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n")]);
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "x"), ("b", "y"), ("c", "z")])).unwrap();
    let said = plan
        .apply(&LinkedNotRemoved {
            linked:  "z",
            refuses: &[],
        })
        .err()
        .unwrap();
    assert!(
        said.contains("the text now stands under both names, c and z"),
        "{said}"
    );
    assert!(said.contains("moved back"), "{said}");
    assert!(!said.contains("nothing is changed"), "{said}");
    assert_eq!(
        texts(dir.path()),
        of(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n"), ("z", "C\n")])
    );

    // With moving the first back failing as well, the report puts the two names of the text in
    // the line of the rename that failed.
    let dir = dir_with(&[("a", "A\n"), ("b", "B\n"), ("c", "C\n")]);
    let plan = RenamePlan::check(dir.path(), moves(&[("a", "x"), ("b", "y"), ("c", "z")])).unwrap();
    let said = plan
        .apply(&LinkedNotRemoved {
            linked:  "z",
            refuses: &["a"],
        })
        .err()
        .unwrap();
    assert!(said.contains("c and z both hold its text"), "{said}");
    assert!(said.contains("x holds the text of a"), "{said}");
    assert!(!said.contains("c holds its own text"), "{said}");
}

/// The fallback by itself: a hard link to the new name and the old one removed moves the text, and
/// a target in the way is refused with both texts left.
#[test]
fn the_fallback_moves_by_a_link_and_a_removal_and_refuses_a_target_in_the_way() {
    let dir = dir_with(&[("a", "A\n")]);
    link_then_remove(&dir.path().join("a"), &dir.path().join("b")).unwrap();
    assert_eq!(texts(dir.path()), of(&[("b", "A\n")]));

    let dir = dir_with(&[("a", "A\n"), ("b", "B\n")]);
    let refused = link_then_remove(&dir.path().join("a"), &dir.path().join("b")).unwrap_err();
    assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(texts(dir.path()), of(&[("a", "A\n"), ("b", "B\n")]));
}

/// What counts as the call not being offered: the kinds a system without the call or a filesystem
/// without the flag answers with, and nothing else.
#[test]
fn only_an_answer_that_says_the_call_is_not_offered_is_read_so() {
    for kind in [io::ErrorKind::Unsupported, io::ErrorKind::InvalidInput] {
        assert!(the_call_is_not_offered(&io::Error::from(kind)), "{kind:?}");
    }
    for kind in [
        io::ErrorKind::AlreadyExists,
        io::ErrorKind::NotFound,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::Interrupted,
        io::ErrorKind::Other,
    ] {
        assert!(!the_call_is_not_offered(&io::Error::from(kind)), "{kind:?}");
    }
    // The errors the system itself gives: no such call, no such operation, a flag the filesystem
    // lacks, against a target in the way, a missing source and a refused permission.
    #[cfg(target_os = "linux")]
    {
        for errno in [libc::ENOSYS, libc::EOPNOTSUPP, libc::EINVAL] {
            let e = io::Error::from_raw_os_error(errno);
            assert!(the_call_is_not_offered(&e), "errno {errno}: {e}");
        }
        for errno in [libc::EEXIST, libc::ENOENT, libc::EACCES, libc::ENOTEMPTY] {
            let e = io::Error::from_raw_os_error(errno);
            assert!(!the_call_is_not_offered(&e), "errno {errno}: {e}");
        }
    }
}

/// The rename falls back to the link and the removal where its call is not offered, and only there:
/// a target in the way, or any other failure, is the call's answer and moves nothing; a call that
/// succeeds leaves the fallback unused.
#[test]
fn the_rename_falls_back_where_the_call_is_not_offered_and_only_there() {
    for kind in [io::ErrorKind::Unsupported, io::ErrorKind::InvalidInput] {
        let dir = dir_with(&[("a", "A\n")]);
        rename_or_fall_back(
            |_, _| Err(io::Error::from(kind)),
            &dir.path().join("a"),
            &dir.path().join("b"),
        )
        .unwrap();
        assert_eq!(texts(dir.path()), of(&[("b", "A\n")]), "{kind:?}");

        // Not offered, and a target in the way: the link refuses it as the call would have.
        let dir = dir_with(&[("a", "A\n"), ("b", "B\n")]);
        let refused = rename_or_fall_back(
            |_, _| Err(io::Error::from(kind)),
            &dir.path().join("a"),
            &dir.path().join("b"),
        )
        .unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists, "{kind:?}");
        assert_eq!(texts(dir.path()), of(&[("a", "A\n"), ("b", "B\n")]));
    }

    for kind in [io::ErrorKind::AlreadyExists, io::ErrorKind::PermissionDenied] {
        let dir = dir_with(&[("a", "A\n")]);
        let refused = rename_or_fall_back(
            |_, _| Err(io::Error::from(kind)),
            &dir.path().join("a"),
            &dir.path().join("b"),
        )
        .unwrap_err();
        assert_eq!(refused.kind(), kind);
        assert_eq!(
            texts(dir.path()),
            of(&[("a", "A\n")]),
            "{kind:?} is the call's answer: the fallback made no link"
        );
    }

    let dir = dir_with(&[("a", "A\n")]);
    let used = std::cell::Cell::new(false);
    rename_or_fall_back(
        |_, _| {
            used.set(true);
            Ok(())
        },
        &dir.path().join("a"),
        &dir.path().join("b"),
    )
    .unwrap();
    assert!(used.get());
    assert_eq!(
        texts(dir.path()),
        of(&[("a", "A\n")]),
        "a call that succeeded is the whole of the rename; the fallback did not run"
    );
}
