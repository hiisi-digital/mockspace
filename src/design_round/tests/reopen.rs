//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the verbs do to a round whose design is withdrawn: the phases they land in today, and the
//! faults of a second withdrawal, each as the outcome the design gives and not the one the engine
//! has. A fault is landed ignored, with the part that turns it green in its reason.

use std::collections::BTreeMap;

use mockspace_lint_rules::changelist_helpers::Phase;

use super::harness::{SOURCE, Scratch, Verb};

const DOC: &str = "202612120900_changelist.doc.md";
const DOC_LOCK: &str = "202612120900_changelist.doc.lock.md";
const DOC_DEP: &str = "202612120900_changelist.doc.deprecated.md";
const DOC_DEP2: &str = "202612120900_changelist.doc.deprecated.2.md";
const SRC: &str = "202612120900_changelist.src.md";
const SRC_LOCK: &str = "202612120900_changelist.src.lock.md";
const SRC_DEP: &str = "202612120900_changelist.src.deprecated.md";
const SRC_DEP2: &str = "202612120900_changelist.src.deprecated.2.md";

fn expected(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files
        .iter()
        .map(|(n, t)| ((*n).to_string(), (*t).to_string()))
        .collect()
}

fn text_of<'a>(files: &'a BTreeMap<String, String>, name: &str) -> Option<&'a str> {
    files.get(name).map(String::as_str)
}

// --- the harness, over a verb that succeeds and one that refuses ------------------------------

#[test]
fn a_verb_is_driven_over_a_committed_repository_and_what_it_said_is_read() {
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    assert_eq!(scratch.status(), "", "the repository starts committed");

    let locked = scratch.drive(Verb::Lock);
    assert!(locked.ok, "{}", locked.said);
    assert!(
        locked.said.contains("phase transition: DOC → DRAFT"),
        "{}",
        locked.said
    );
    assert_eq!(scratch.phase(), Phase::SrcPlan);

    let refused = scratch.drive(Verb::Lock);
    assert!(!refused.ok, "a second lock has no changelist to lock");
    assert!(
        refused.said.contains("doc CL already locked"),
        "{}",
        refused.said
    );
    assert_eq!(scratch.phase(), Phase::SrcPlan, "a refusal moves nothing");
}

// --- the phases the verbs land in today -------------------------------------------------------

#[test]
fn unlock_from_draft_impl_and_closed_lands_in_the_phase_it_lands_in_today() {
    let cases: [(&str, Vec<(&str, &str)>, Vec<(&str, &str)>); 3] = [
        ("DRAFT", vec![(DOC_LOCK, "D\n")], vec![(DOC, "D\n")]),
        ("IMPL", vec![(DOC_LOCK, "D\n"), (SRC, "S\n")], vec![
            (DOC, "D\n"),
            (SRC_DEP, "S\n"),
        ]),
        ("CLOSED", vec![(DOC_LOCK, "D\n"), (SRC_LOCK, "S\n")], vec![
            (DOC, "D\n"),
            (SRC_DEP, "S\n"),
        ]),
    ];
    for (phase, round, after) in cases {
        let scratch = Scratch::new(&round);
        let texts = scratch.texts();
        let run = scratch.drive(Verb::Unlock);
        assert!(run.ok, "{phase}: {}", run.said);
        assert_eq!(
            scratch.phase(),
            Phase::Doc,
            "{phase}: the round reads DOC after an unlock"
        );
        assert_eq!(scratch.files(), expected(&after), "{phase}");
        assert_eq!(scratch.texts(), texts, "{phase}: no text is lost");
    }
}

#[test]
fn deprecate_in_doc_and_in_impl_lands_in_the_phase_it_lands_in_today() {
    let cases: [(&str, Vec<(&str, &str)>, Phase, Vec<(&str, &str)>); 2] = [
        ("DOC", vec![(DOC, "D\n")], Phase::Topic, vec![(
            DOC_DEP, "D\n",
        )]),
        (
            "IMPL",
            vec![(DOC_LOCK, "D\n"), (SRC, "S\n")],
            Phase::Doc,
            vec![(DOC, "D\n"), (SRC_DEP, "S\n")],
        ),
    ];
    for (from, round, lands, after) in cases {
        let scratch = Scratch::new(&round);
        let texts = scratch.texts();
        let run = scratch.drive(Verb::Deprecate);
        assert!(run.ok, "{from}: {}", run.said);
        assert_eq!(scratch.phase(), lands, "{from}");
        assert_eq!(scratch.files(), expected(&after), "{from}");
        assert_eq!(scratch.texts(), texts, "{from}: no text is lost");
    }
}

// --- the faults, as the outcome the design gives ----------------------------------------------

#[test]
#[ignore = "red until part 2: a second deprecate in DOC renames the doc changelist onto the first deprecated one and loses its text"]
fn a_second_deprecate_in_doc_keeps_the_first_deprecated_text() {
    let scratch = Scratch::new(&[(DOC_DEP, "A\n"), (DOC, "B\n")]);
    let run = scratch.drive(Verb::Deprecate);
    assert!(run.ok, "{}", run.said);
    assert_eq!(
        scratch.files(),
        expected(&[(DOC_DEP, "A\n"), (DOC_DEP2, "B\n")])
    );
}

#[test]
#[ignore = "red until part 2: a second unlock from CLOSED renames the src lock onto the first deprecated src changelist and loses its text"]
fn a_second_unlock_keeps_the_first_deprecated_src_text() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC_DEP, "S1\n"), (SRC_LOCK, "S2\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, SRC_DEP), Some("S1\n"), "{files:?}");
    assert_eq!(text_of(&files, SRC_DEP2), Some("S2\n"), "{files:?}");
}

#[test]
#[ignore = "red until part 2: an unlock deprecates the src changelist beside the src lock and then the lock onto the same name"]
fn an_unlock_with_a_src_stray_beside_the_src_lock_keeps_both_texts() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC_LOCK, "L\n"), (SRC, "T\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, SRC_DEP), Some("T\n"), "{files:?}");
    assert_eq!(text_of(&files, SRC_DEP2), Some("L\n"), "{files:?}");
}

#[test]
#[ignore = "red until part 4: an unlock renames the doc lock onto the doc changelist beside it and loses its text"]
fn an_unlock_with_a_doc_stray_beside_the_doc_lock_keeps_both_texts() {
    let scratch = Scratch::new(&[(DOC_LOCK, "L\n"), (DOC, "T\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, DOC_DEP), Some("T\n"), "{files:?}");
    assert_eq!(text_of(&files, DOC_DEP2), Some("L\n"), "{files:?}");
}

#[test]
#[ignore = "red until part 5: an unlock over source not committed goes on and strands the source"]
fn an_unlock_over_uncommitted_source_moves_nothing_and_names_the_files() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    scratch.put(SOURCE, "pub struct X;\npub struct Y;\n");
    scratch.put("crates/x/src/second.rs", "pub struct Z;\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Unlock);
    assert!(!run.ok, "{}", run.said);
    assert_eq!(scratch.files(), before, "nothing moved");
    for file in [SOURCE, "crates/x/src/second.rs"] {
        assert!(
            run.said.contains(file),
            "the refusal names {file}: {}",
            run.said
        );
    }
}

#[test]
#[ignore = "red until part 5: an unlock over an untracked source file goes on and strands it"]
fn an_unlock_over_an_untracked_source_file_moves_nothing() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    scratch.put("crates/x/src/untracked.rs", "pub struct U;\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Unlock);
    assert!(!run.ok, "{}", run.said);
    assert_eq!(scratch.files(), before, "nothing moved");
}

#[test]
#[ignore = "red until part 5: a transition renames a changelist with an edit in it, which the next commit refuses"]
fn a_transition_over_an_uncommitted_changelist_edit_moves_nothing() {
    for verb in [Verb::Lock, Verb::Deprecate] {
        let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
        scratch.put(
            &format!("design_rounds/{DOC}"),
            "# doc changelist: x\n\nan edit\n",
        );
        let before = scratch.files();
        let run = scratch.drive(verb);
        assert!(!run.ok, "{verb:?}: {}", run.said);
        assert_eq!(scratch.files(), before, "{verb:?}: nothing moved");
        assert!(
            run.said.contains(DOC),
            "{verb:?}: the refusal names the changelist: {}",
            run.said
        );
    }
}

#[test]
#[ignore = "red until part 4: an unlock in IMPL deprecates the src changelist, which was active and editable"]
fn an_unlock_in_impl_keeps_the_src_changelist_active() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.files(), expected(&[(DOC_DEP, "D\n"), (SRC, "S\n")]));
    assert_eq!(scratch.phase(), Phase::Topic);
}
