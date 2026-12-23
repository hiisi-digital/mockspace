//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the verbs do to a round whose design is withdrawn: the phases they land in, and the faults
//! of a second withdrawal, each as the outcome the design gives. A fault whose part has not landed
//! is ignored, with the part that turns it green in its reason.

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

// --- the phases the verbs land in ---------------------------------------------------------------

/// An unlock of a round in `from`, made over `round` and giving `after`: the round reads TOPIC,
/// no text is lost, and the verb says where it lands.
fn an_unlock_lands_in_topic(from: &str, round: &[(&str, &str)], after: &[(&str, &str)]) {
    let scratch = Scratch::new(round);
    let texts = scratch.texts();
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{from}: {}", run.said);
    assert_eq!(
        scratch.phase(),
        Phase::Topic,
        "{from}: the round reads TOPIC after an unlock"
    );
    assert_eq!(scratch.files(), expected(after), "{from}");
    assert_eq!(scratch.texts(), texts, "{from}: no text is lost");
    assert!(
        run.said.contains(&format!("{from} → TOPIC")),
        "{from}: the verb says where it lands: {}",
        run.said
    );
}

type Files = &'static [(&'static str, &'static str)];

const DRAFT_ROUND: Files = &[(DOC_LOCK, "D\n")];
const DRAFT_AFTER: Files = &[(DOC_DEP, "D\n")];
const IMPL_ROUND: Files = &[(DOC_LOCK, "D\n"), (SRC, "S\n")];
const IMPL_AFTER: Files = &[(DOC_DEP, "D\n"), (SRC, "S\n")];
const CLOSED_ROUND: Files = &[(DOC_LOCK, "D\n"), (SRC_LOCK, "S\n")];
const CLOSED_AFTER: Files = &[(DOC_DEP, "D\n"), (SRC_DEP, "S\n")];

/// The doc lock is withdrawn, and the round is in TOPIC.
#[test]
fn an_unlock_in_draft_deprecates_the_doc_lock_and_goes_to_topic() {
    an_unlock_lands_in_topic("DRAFT", DRAFT_ROUND, DRAFT_AFTER);
}

/// An open src changelist is no part of the withdrawal: it stays active, beside the doc lock now
/// deprecated, and the round reads TOPIC with the plan kept.
#[test]
fn an_unlock_in_impl_keeps_the_src_changelist_active() {
    an_unlock_lands_in_topic("IMPL", IMPL_ROUND, IMPL_AFTER);
}

/// Both locks are withdrawn, since the src lock says the source matches the design withdrawn.
#[test]
fn an_unlock_from_closed_deprecates_both_locks() {
    an_unlock_lands_in_topic("CLOSED", CLOSED_ROUND, CLOSED_AFTER);
}

/// An unlock from each of DRAFT, IMPL and CLOSED lands in the phase it lands in today: TOPIC. It is
/// the same claim the three tests above hold per phase, run over the helper they share, with no
/// assertion of its own beyond the phase each lands in.
#[test]
fn unlock_from_draft_impl_and_closed_lands_in_the_phase_it_lands_in_today() {
    for (from, round, after) in [
        ("DRAFT", DRAFT_ROUND, DRAFT_AFTER),
        ("IMPL", IMPL_ROUND, IMPL_AFTER),
        ("CLOSED", CLOSED_ROUND, CLOSED_AFTER),
    ] {
        an_unlock_lands_in_topic(from, round, after);
    }
}

/// The files of a round made for one case, each with its text.
type Written = Vec<(&'static str, &'static str)>;

/// A deprecate in DOC lands in TOPIC and one in IMPL lands in DRAFT, no text lost.
#[test]
fn deprecate_in_doc_and_in_impl_lands_in_the_phase_it_lands_in_today() {
    let cases: [(&str, Written, Phase, Written); 2] = [
        ("DOC", vec![(DOC, "D\n")], Phase::Topic, vec![(
            DOC_DEP, "D\n",
        )]),
        (
            "IMPL",
            vec![(DOC_LOCK, "D\n"), (SRC, "S\n")],
            Phase::SrcPlan,
            vec![(DOC_LOCK, "D\n"), (SRC_DEP, "S\n")],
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
fn a_second_unlock_keeps_the_first_deprecated_src_text() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC_DEP, "S1\n"), (SRC_LOCK, "S2\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, SRC_DEP), Some("S1\n"), "{files:?}");
    assert_eq!(text_of(&files, SRC_DEP2), Some("S2\n"), "{files:?}");
}

#[test]
fn an_unlock_with_a_src_stray_beside_the_src_lock_keeps_both_texts() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC_LOCK, "L\n"), (SRC, "T\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, SRC_DEP), Some("T\n"), "{files:?}");
    assert_eq!(text_of(&files, SRC_DEP2), Some("L\n"), "{files:?}");
}

#[test]
fn an_unlock_with_a_doc_stray_beside_the_doc_lock_keeps_both_texts() {
    let scratch = Scratch::new(&[(DOC_LOCK, "L\n"), (DOC, "T\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    let files = scratch.files();
    assert_eq!(text_of(&files, DOC_DEP), Some("T\n"), "{files:?}");
    assert_eq!(text_of(&files, DOC_DEP2), Some("L\n"), "{files:?}");
}

#[test]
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
fn an_unlock_over_an_untracked_source_file_moves_nothing() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    scratch.put("crates/x/src/untracked.rs", "pub struct U;\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Unlock);
    assert!(!run.ok, "{}", run.said);
    assert_eq!(scratch.files(), before, "nothing moved");
}

#[test]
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

// --- the verbs per phase ----------------------------------------------------------------------

/// An open src changelist stays, so what the unlock says of deprecated texts is the doc lock's
/// alone, and the kept plan is named in no deprecation or note of what a replacement owes. The
/// round is in IMPL before and in TOPIC after, with the plan beside it, as the table of phases
/// above holds; what is held here is what is said.
#[test]
fn an_unlock_in_impl_keeps_the_src_changelist_active_and_owes_nothing_for_it() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    assert!(run.said.contains(DOC_LOCK), "{}", run.said);
    assert!(
        !run.said.contains(SRC),
        "the kept src changelist is no part of what was deprecated: {}",
        run.said
    );
    assert!(
        !run.said.contains("deprecated src CL"),
        "no deprecated src text exists for a replacement to answer: {}",
        run.said
    );
}

/// The lock is renamed and its text is not touched, which is what git reads as a rename.
#[test]
fn an_unlock_leaves_the_lock_renamed_whole() {
    use super::harness::{git, git_text};

    let scratch = Scratch::new(&[(DOC_LOCK, "a design\n\nwith more than a title\n")]);
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    git(scratch.root(), &["add", "-A"]);
    let diff = git_text(scratch.root(), &["diff", "--cached", "--name-status", "-M"]);
    assert!(
        diff.lines().any(|line| {
            line.starts_with("R100") && line.contains(DOC_LOCK) && line.contains(DOC_DEP)
        }),
        "{diff}"
    );
}

/// The src changelist is withdrawn and the doc changelist stays locked: a new src changelist
/// opens IMPL again.
#[test]
fn a_deprecate_in_impl_returns_to_draft_with_the_doc_still_locked() {
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")]);
    let run = scratch.drive(Verb::Deprecate);
    assert!(run.ok, "{}", run.said);
    assert_eq!(
        scratch.files(),
        expected(&[(DOC_LOCK, "D\n"), (SRC_DEP, "S\n")])
    );
    assert_eq!(scratch.phase(), Phase::SrcPlan);
    assert!(run.said.contains("IMPL → DRAFT"), "{}", run.said);
}

/// A plan kept beside the doc changelist rests on the design being withdrawn, so it goes with it.
#[test]
fn a_deprecate_in_doc_withdraws_a_kept_src_changelist_beside_it() {
    let scratch = Scratch::new(&[(DOC, "D\n"), (SRC, "S\n")]);
    assert_eq!(scratch.phase(), Phase::Doc);
    let run = scratch.drive(Verb::Deprecate);
    assert!(run.ok, "{}", run.said);
    assert_eq!(
        scratch.files(),
        expected(&[(DOC_DEP, "D\n"), (SRC_DEP, "S\n")])
    );
    assert_eq!(scratch.phase(), Phase::Topic);
}

/// A kept plan with no doc changelist yet is withdrawn in TOPIC, which stays TOPIC; with none
/// kept, there is nothing to withdraw.
#[test]
fn a_deprecate_in_topic_withdraws_a_kept_src_changelist() {
    let scratch = Scratch::new(&[(DOC_DEP, "D\n"), (SRC, "S\n")]);
    assert_eq!(scratch.phase(), Phase::Topic);
    let run = scratch.drive(Verb::Deprecate);
    assert!(run.ok, "{}", run.said);
    assert_eq!(
        scratch.files(),
        expected(&[(DOC_DEP, "D\n"), (SRC_DEP, "S\n")])
    );
    assert_eq!(scratch.phase(), Phase::Topic);

    let empty = Scratch::new(&[(DOC_DEP, "D\n")]);
    let run = empty.drive(Verb::Deprecate);
    assert!(!run.ok, "{}", run.said);
    assert!(
        run.said.contains("no changelist to deprecate"),
        "{}",
        run.said
    );
    assert_eq!(empty.files(), expected(&[(DOC_DEP, "D\n")]));
}

/// A doc changelist locked beside an open src changelist is in IMPL, the plan it had, and not in
/// DRAFT; with no src changelist it is in DRAFT.
#[test]
fn a_doc_lock_beside_an_active_src_changelist_returns_to_impl() {
    let text = "# doc changelist: x\n\nwhat it says\n";
    let scratch = Scratch::new(&[(DOC, text), (SRC, "S\n")]);
    let run = scratch.drive(Verb::Lock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.files(), expected(&[(DOC_LOCK, text), (SRC, "S\n")]));
    assert_eq!(scratch.phase(), Phase::Src);
    assert!(run.said.contains("DOC → IMPL"), "{}", run.said);

    let bare = Scratch::new(&[(DOC, text)]);
    let run = bare.drive(Verb::Lock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(bare.phase(), Phase::SrcPlan);
    assert!(run.said.contains("DOC → DRAFT"), "{}", run.said);
}
