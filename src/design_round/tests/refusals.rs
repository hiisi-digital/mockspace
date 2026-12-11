//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What every verb that renames a changelist refuses before it moves anything: a changelist that
//! differs from `HEAD`, and the files the gates refuse in the phase the verb leads to.

use mockspace_lint_rules::changelist_helpers::Phase;

use super::harness::{SOURCE, Scratch, Verb, git};

const DOC: &str = "202612120900_changelist.doc.md";
const DOC_LOCK: &str = "202612120900_changelist.doc.lock.md";
const DOC_DEP: &str = "202612120900_changelist.doc.deprecated.md";
const SRC: &str = "202612120900_changelist.src.md";
const TEMPLATE: &str = "crates/x/DESIGN.md.tmpl";

/// A round in IMPL: the doc changelist locked and a src changelist with text open.
fn in_impl() -> Scratch {
    Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n")])
}

/// A deprecation in DRAFT or CLOSED with no stub beside a lock has nothing to withdraw: it is
/// refused, the phase and `unlock` are named, and nothing moves.
#[test]
fn a_deprecate_in_draft_or_closed_with_no_stub_is_refused_naming_unlock() {
    let src_lock = "202612120900_changelist.src.lock.md";
    let cases: [(&str, Vec<(&str, &str)>); 2] = [
        ("DRAFT", vec![(DOC_LOCK, "D\n")]),
        ("CLOSED", vec![(DOC_LOCK, "D\n"), (src_lock, "S\n")]),
    ];
    for (phase, round) in cases {
        let scratch = Scratch::new(&round);
        let before = scratch.files();
        let run = scratch.drive(Verb::Deprecate);
        assert!(!run.ok, "{phase}: {}", run.said);
        assert_eq!(scratch.files(), before, "{phase}: nothing moved");
        assert!(
            run.said.contains(&format!("({phase} phase)")),
            "{phase}: the refusal names the phase: {}",
            run.said
        );
        assert!(
            run.said.contains("cargo mock unlock"),
            "{phase}: the refusal names the verb that reopens the round: {}",
            run.said
        );
    }
}

#[test]
fn a_renaming_verb_refuses_a_staged_source_file_the_phase_it_leads_to_refuses() {
    // IMPL takes source; TOPIC, DRAFT and CLOSED, where these three verbs lead, do not.
    for (verb, leads_to) in
        [(Verb::Unlock, "TOPIC"), (Verb::Deprecate, "DRAFT"), (Verb::Lock, "CLOSED")]
    {
        let scratch = in_impl();
        scratch.put(SOURCE, "pub struct X;\npub struct Y;\n");
        git(scratch.root(), &["add", "mock/crates/x/src/lib.rs"]);
        let before = scratch.files();
        let run = scratch.drive(verb);
        assert!(!run.ok, "{verb:?}: {}", run.said);
        assert_eq!(scratch.files(), before, "{verb:?}: nothing moved");
        assert!(
            run.said.contains(SOURCE) && run.said.contains(&format!("in {leads_to}")),
            "{verb:?}: the refusal names the file and the phase: {}",
            run.said
        );
    }
    // A lock that leaves no src changelist leads to DRAFT, which refuses source as well.
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    scratch.put(SOURCE, "pub struct X;\npub struct Y;\n");
    let run = scratch.drive(Verb::Lock);
    assert!(!run.ok, "{}", run.said);
    assert!(run.said.contains("in DRAFT"), "{}", run.said);
}

#[test]
fn a_deprecate_from_doc_refuses_an_uncommitted_template_and_says_to_set_it_aside() {
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    scratch.put(TEMPLATE, "# x, edited\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Deprecate);
    assert!(!run.ok, "{}", run.said);
    assert_eq!(scratch.files(), before, "nothing moved");
    assert!(
        run.said.contains(TEMPLATE) && run.said.contains("changelist-doc-gate"),
        "{}",
        run.said
    );
    assert!(run.said.contains("set aside"), "{}", run.said);
    assert!(
        !run.said.contains("then lock"),
        "a deprecation is not told to commit the template: {}",
        run.said
    );
}

#[test]
fn a_lock_refuses_a_changelist_edit_not_committed() {
    let edited = "# doc changelist: x\n\nan edit\n";
    // Unstaged, staged, and a changelist nobody added: each differs from HEAD.
    for how in ["unstaged", "staged", "untracked"] {
        let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
        let (put_as, expect) = if how == "untracked" {
            (
                "202612120901_changelist.src.md",
                "202612120901_changelist.src.md",
            )
        } else {
            (DOC, DOC)
        };
        scratch.put(&format!("design_rounds/{put_as}"), edited);
        if how == "staged" {
            git(scratch.root(), &[
                "add",
                &format!("mock/design_rounds/{DOC}"),
            ]);
        }
        let before = scratch.files();
        let run = scratch.drive(Verb::Lock);
        assert!(!run.ok, "{how}: {}", run.said);
        assert_eq!(scratch.files(), before, "{how}: nothing moved");
        assert!(
            run.said.contains(expect) && run.said.contains(how),
            "{how}: the refusal names the changelist and how it differs: {}",
            run.said
        );
        assert!(
            run.said.contains("commit the changelist first"),
            "{how}: {}",
            run.said
        );
    }
    // The control: the same edit committed locks.
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    scratch.put(&format!("design_rounds/{DOC}"), edited);
    scratch.commit("docs: write the changelist");
    let run = scratch.drive(Verb::Lock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.phase(), Phase::SrcPlan);
}

#[test]
fn a_renaming_verb_lets_through_what_the_gates_of_the_phase_it_leads_to_take() {
    // Source edited and not committed, and a lock from DOC that leads to IMPL, which takes it.
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n"), (SRC, "S\n")]);
    scratch.put(SOURCE, "pub struct X;\npub struct Y;\n");
    let run = scratch.drive(Verb::Lock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.phase(), Phase::Src);

    // The gates carve out SHAME and what lies outside the source directories, in every phase.
    let scratch = in_impl();
    scratch.put("crates/x/SHAME.md.tmpl", "# shame, edited\n");
    scratch.put("README.md.tmpl", "# readme, edited\n");
    let run = scratch.drive(Verb::Unlock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.phase(), Phase::Topic);

    // A template edit committed in DOC does not hold the lock that leads to DRAFT; the same edit
    // left uncommitted does, which the tests of the seal hold.
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    scratch.put(TEMPLATE, "# x, edited\n");
    scratch.commit("docs: edit the template");
    let run = scratch.drive(Verb::Lock);
    assert!(run.ok, "{}", run.said);
    assert_eq!(scratch.phase(), Phase::SrcPlan);
}

#[test]
fn a_refusal_names_each_file_and_moves_nothing() {
    let scratch = in_impl();
    scratch.put(SOURCE, "pub struct X;\npub struct Y;\n");
    scratch.put("crates/x/src/second.rs", "pub struct Z;\n");
    scratch.put(TEMPLATE, "# x, edited\n");
    scratch.put(&format!("design_rounds/{SRC}"), "S\n\nan edit\n");
    let files = scratch.files();
    let status = scratch.status();
    let run = scratch.drive(Verb::Unlock);
    assert!(!run.ok, "{}", run.said);
    for named in [SOURCE, "crates/x/src/second.rs", TEMPLATE, SRC] {
        assert_eq!(
            run.said.matches(named).count(),
            1,
            "{named} is named once: {}",
            run.said
        );
    }
    assert_eq!(scratch.files(), files, "nothing moved");
    assert_eq!(scratch.status(), status, "nothing was staged or written");
}

#[test]
fn a_text_left_under_two_names_is_refused_by_the_next_transition() {
    // What a hard link made and a removal not made leaves: the text under the old name and the
    // new one, the new one in no commit.
    let scratch = Scratch::new(&[(DOC, "# doc changelist: x\n")]);
    scratch.put(&format!("design_rounds/{DOC_DEP}"), "# doc changelist: x\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Deprecate);
    assert!(!run.ok, "{}", run.said);
    assert!(
        run.said.contains(DOC_DEP) && run.said.contains("untracked"),
        "{}",
        run.said
    );
    assert_eq!(scratch.files(), before, "nothing moved, so no text is lost");

    // The same over a locked design.
    let scratch = Scratch::new(&[(DOC_LOCK, "D\n")]);
    scratch.put(&format!("design_rounds/{DOC_DEP}"), "D\n");
    let before = scratch.files();
    let run = scratch.drive(Verb::Unlock);
    assert!(!run.ok, "{}", run.said);
    assert!(run.said.contains(DOC_DEP), "{}", run.said);
    assert_eq!(scratch.files(), before, "nothing moved, so no text is lost");
}
