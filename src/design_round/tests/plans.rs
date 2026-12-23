//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a verb does with the plan it is given: a plan belongs to the round it was found in, and the
//! verb uses that plan and does not look for another.

use mockspace_lint_rules::changelist_helpers::Phase;

use super::harness::Scratch;
use crate::design_round::*;

const DOC: &str = "202612120900_changelist.doc.md";
const DOC_DEP: &str = "202612120900_changelist.doc.deprecated.md";
const DOC_TEXT: &str = "# doc changelist: x\n\nwhat it says\n";
const SRC: &str = "202612120900_changelist.src.md";
const SRC_DEP: &str = "202612120900_changelist.src.deprecated.md";
const SRC_TEXT: &str = "# src changelist: x\n\nwhat it does\n";

fn doc_round(scratch: &Scratch) -> Round<Doc> {
    match ReadRound::read(&scratch.rounds()) {
        ReadRound::Doc(round) => round,
        other => panic!("a round read in DOC was meant: {other:?}"),
    }
}

fn topic_round(scratch: &Scratch) -> Round<Topic> {
    match ReadRound::read(&scratch.rounds()) {
        ReadRound::Topic(round) => round,
        other => panic!("a round read in TOPIC was meant: {other:?}"),
    }
}

fn kept_doc() -> Scratch {
    Scratch::new(&[(DOC, DOC_TEXT), (SRC, SRC_TEXT)])
}

fn bare_doc() -> Scratch {
    Scratch::new(&[(DOC, DOC_TEXT)])
}

fn kept_topic() -> Scratch {
    Scratch::new(&[(DOC_DEP, DOC_TEXT), (SRC, SRC_TEXT)])
}

/// A verb handed a plan of its own round does what it does; handed one found in another round it
/// is refused, says so, and moves nothing in the round it was called on.
fn settle(
    own: bool,
    scratch: &Scratch,
    before: std::collections::BTreeMap<String, String>,
    result: Result<Landed, String>,
) {
    if own {
        assert!(result.is_ok(), "the plan of its own round: {result:?}");
        return;
    }
    let said = result.expect_err("a plan found in another round is refused");
    assert!(said.contains("is no plan of the round"), "{said}");
    assert_eq!(scratch.files(), before, "nothing moved");
}

/// The four verbs that take a plan, each given a plan of its own round (the control) and one found
/// in another round.
#[test]
fn a_plan_found_in_one_round_is_refused_by_the_verbs_of_another() {
    for own in [true, false] {
        // `lock` of a round with a src changelist kept, given a kept plan.
        let under = kept_doc();
        let other = kept_doc();
        let from = if own { &under } else { &other };
        let plan = match doc_round(from).plan() {
            DocPlan::Kept(plan) => plan,
            DocPlan::None(_) => panic!("a src changelist is kept"),
        };
        let tree = CheckedTree::<Impl>::check(&under.cfg(), Act::Lock, Phase::Doc).unwrap();
        let before = under.files();
        settle(
            own,
            &under,
            before,
            doc_round(&under).lock_with_plan(plan, &tree),
        );

        // `lock` of a round with none kept, given a plan that found none.
        let under = bare_doc();
        let other = bare_doc();
        let from = if own { &under } else { &other };
        let none = match doc_round(from).plan() {
            DocPlan::None(none) => none,
            DocPlan::Kept(_) => panic!("no src changelist is kept"),
        };
        let tree = CheckedTree::<Draft>::check(&under.cfg(), Act::Lock, Phase::Doc).unwrap();
        let before = under.files();
        settle(
            own,
            &under,
            before,
            doc_round(&under).lock_without_plan(none, &tree),
        );

        // `deprecate` of a round in DOC, given the plan of a round with a src changelist kept.
        let under = kept_doc();
        let other = kept_doc();
        let from = if own { &under } else { &other };
        let plan = doc_round(from).plan();
        let tree = CheckedTree::<Topic>::check(&under.cfg(), Act::Deprecate, Phase::Doc).unwrap();
        let before = under.files();
        settle(
            own,
            &under,
            before,
            doc_round(&under).deprecate(plan, &tree),
        );

        // `deprecate` of a round in TOPIC, given the kept plan of another round.
        let under = kept_topic();
        let other = kept_topic();
        let from = if own { &under } else { &other };
        let plan = topic_round(from)
            .kept_plan()
            .expect("a src changelist is kept");
        let tree = CheckedTree::<Topic>::check(&under.cfg(), Act::Deprecate, Phase::Topic).unwrap();
        let before = under.files();
        settle(
            own,
            &under,
            before,
            topic_round(&under).deprecate(plan, &tree),
        );
    }
}

/// The plan a `deprecate` is given is the plan it uses and does not look again: where the directory
/// agrees with a plan of none, the doc changelist alone is withdrawn; where a src changelist has
/// been written since, the verb refuses and moves nothing.
#[test]
fn a_deprecate_in_doc_uses_the_plan_it_was_given_and_does_not_look_again() {
    // The control: the directory agrees with the plan of none.
    let agreeing = bare_doc();
    let plan = doc_round(&agreeing).plan();
    assert!(matches!(plan, DocPlan::None(_)));
    let tree = CheckedTree::<Topic>::check(&agreeing.cfg(), Act::Deprecate, Phase::Doc).unwrap();
    let landed = doc_round(&agreeing).deprecate(plan, &tree).unwrap();
    assert_eq!(landed.steps.len(), 1, "the doc changelist alone");
    let files = agreeing.files();
    assert!(files.contains_key(DOC_DEP), "{files:?}");
    assert!(!files.contains_key(SRC_DEP), "{files:?}");

    // A src changelist written since the plan found none.
    let scratch = bare_doc();
    let plan = doc_round(&scratch).plan();
    assert!(matches!(plan, DocPlan::None(_)));
    scratch.put(&format!("design_rounds/{SRC}"), SRC_TEXT);
    scratch.commit("chore: a src changelist");
    let tree = CheckedTree::<Topic>::check(&scratch.cfg(), Act::Deprecate, Phase::Doc).unwrap();
    let before = scratch.files();
    let said = doc_round(&scratch).deprecate(plan, &tree).unwrap_err();
    assert!(said.contains(SRC), "what was found: {said}");
    assert!(said.contains("read the round again"), "what to do: {said}");
    assert_eq!(scratch.files(), before, "nothing moved");
}

/// A `lock` given a plan that kept none is refused, and moves nothing, where a src changelist has
/// been written beside the doc changelist since; where the directory agrees, it locks.
#[test]
fn a_lock_without_a_plan_is_refused_where_a_src_changelist_stands_beside_the_doc_changelist() {
    let agreeing = bare_doc();
    let none = match doc_round(&agreeing).plan() {
        DocPlan::None(none) => none,
        DocPlan::Kept(_) => panic!("no src changelist is kept"),
    };
    let tree = CheckedTree::<Draft>::check(&agreeing.cfg(), Act::Lock, Phase::Doc).unwrap();
    let landed = doc_round(&agreeing).lock_without_plan(none, &tree);
    assert!(
        landed.is_ok(),
        "the directory agrees with the plan: {landed:?}"
    );

    let scratch = bare_doc();
    let none = match doc_round(&scratch).plan() {
        DocPlan::None(none) => none,
        DocPlan::Kept(_) => panic!("no src changelist is kept"),
    };
    scratch.put(&format!("design_rounds/{SRC}"), SRC_TEXT);
    scratch.commit("chore: a src changelist");
    let tree = CheckedTree::<Draft>::check(&scratch.cfg(), Act::Lock, Phase::Doc).unwrap();
    let before = scratch.files();
    let said = doc_round(&scratch)
        .lock_without_plan(none, &tree)
        .unwrap_err();
    assert!(said.contains(SRC), "what was found: {said}");
    assert!(said.contains("read the round again"), "what to do: {said}");
    assert_eq!(scratch.files(), before, "nothing moved");
}

/// The plan a `lock` is given is used: the src changelist it kept must still be beside the doc
/// changelist, or the round is not locked on a plan that is gone.
#[test]
fn a_lock_with_a_plan_whose_changelist_is_gone_is_refused_and_moves_nothing() {
    let scratch = kept_doc();
    let plan = match doc_round(&scratch).plan() {
        DocPlan::Kept(plan) => plan,
        DocPlan::None(_) => panic!("a src changelist is kept"),
    };
    std::fs::remove_file(scratch.rounds().join(SRC)).unwrap();
    scratch.commit("chore: remove the src changelist");
    let tree = CheckedTree::<Impl>::check(&scratch.cfg(), Act::Lock, Phase::Doc).unwrap();
    let before = scratch.files();
    let said = doc_round(&scratch).lock_with_plan(plan, &tree).unwrap_err();
    assert!(said.contains("is gone"), "{said}");
    assert_eq!(scratch.files(), before, "nothing moved");
}
