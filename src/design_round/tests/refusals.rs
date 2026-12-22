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
        assert!(
            run.said
                .contains("source of a plan that goes on is committed")
                && !run.said.contains("template"),
            "{verb:?}: a source file is given the advice for source and none for templates: {}",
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

/// What the refusal tells the author to do with an uncommitted template is chosen by the verb and
/// the case it is made in, and never by the phase it leads to alone. Three cases once told the
/// wrong thing: a deprecation in IMPL, a lock in IMPL and the retiring of a stub in DRAFT or IMPL.
/// The lock out of DOC and the verbs that withdraw the design keep their own words.
#[test]
fn the_advice_for_an_uncommitted_template_is_chosen_by_the_verb_and_the_case() {
    const WINDOW_ENDS: &str = "commit them, then lock";
    const WITHDRAWN: &str = "edits of a design being withdrawn";
    const SET_ASIDE: &str = "set these edits aside";
    let stub = "202612120901_changelist.doc.md";
    let src_stub = "202612120901_changelist.src.md";
    let src_lock = "202612120900_changelist.src.lock.md";

    // (case, the round, the verb, what the advice says, what it must not say)
    let cases: Vec<(&str, Scratch, Verb, &str, [&str; 2])> = vec![
        (
            "lock in DOC",
            Scratch::new(&[(DOC, "# doc changelist: x\n")]),
            Verb::Lock,
            WINDOW_ENDS,
            [WITHDRAWN, SET_ASIDE],
        ),
        (
            "deprecate in DOC",
            Scratch::new(&[(DOC, "# doc changelist: x\n")]),
            Verb::Deprecate,
            WITHDRAWN,
            [WINDOW_ENDS, SET_ASIDE],
        ),
        ("unlock in IMPL", in_impl(), Verb::Unlock, WITHDRAWN, [
            WINDOW_ENDS,
            SET_ASIDE,
        ]),
        (
            "deprecate in IMPL",
            in_impl(),
            Verb::Deprecate,
            SET_ASIDE,
            [WINDOW_ENDS, WITHDRAWN],
        ),
        ("lock in IMPL", in_impl(), Verb::Lock, SET_ASIDE, [
            WINDOW_ENDS,
            WITHDRAWN,
        ]),
        (
            "retiring a stub in DRAFT",
            Scratch::new(&[(DOC_LOCK, "D\n"), (stub, "# doc changelist\n\n")]),
            Verb::Deprecate,
            SET_ASIDE,
            [WINDOW_ENDS, WITHDRAWN],
        ),
        (
            "retiring a stub in IMPL",
            Scratch::new(&[(DOC_LOCK, "D\n"), (SRC, "S\n"), (src_stub, "# src changelist\n\n")]),
            Verb::Deprecate,
            SET_ASIDE,
            [WINDOW_ENDS, WITHDRAWN],
        ),
        (
            "retiring a stub in CLOSED",
            Scratch::new(&[
                (DOC_LOCK, "D\n"),
                (src_lock, "S\n"),
                (src_stub, "# src changelist\n\n"),
            ]),
            Verb::Deprecate,
            SET_ASIDE,
            [WINDOW_ENDS, WITHDRAWN],
        ),
    ];
    for (case, scratch, verb, says, never) in cases {
        scratch.put(TEMPLATE, "# x, edited\n");
        let before = scratch.files();
        let run = scratch.drive(verb);
        assert!(!run.ok, "{case}: {}", run.said);
        assert_eq!(scratch.files(), before, "{case}: nothing moved");
        assert!(run.said.contains(TEMPLATE), "{case}: {}", run.said);
        assert!(
            run.said.contains(says),
            "{case}: wanted `{says}`: {}",
            run.said
        );
        for words in never {
            assert!(
                !run.said.contains(words),
                "{case}: said `{words}`, which is not so here: {}",
                run.said
            );
        }
    }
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

/// A changelist unlocked beside the lock of its kind that is not committed cannot be committed
/// first, since the seal lint refuses every commit while the two sit together. The refusal says what
/// to do with the text and the file, and the round moves when that is done: untracked, and tracked
/// with an edit in it.
#[test]
fn a_changelist_beside_its_lock_that_is_not_committed_is_told_how_to_leave_and_the_round_then_moves()
 {
    use crate::design_round::reading_of;

    let stray = "202612120901_changelist.doc.md";
    let text = "# doc changelist: the corrected design\n\nthe text of it\n";
    for how in ["untracked", "tracked and edited"] {
        let scratch = if how == "untracked" {
            let scratch = Scratch::new(&[(DOC_LOCK, "D\n")]);
            scratch.put(&format!("design_rounds/{stray}"), text);
            scratch
        } else {
            let scratch =
                Scratch::new(&[(DOC_LOCK, "D\n"), (stray, "# doc changelist: first\n\nold\n")]);
            scratch.put(&format!("design_rounds/{stray}"), text);
            scratch
        };
        let before = scratch.files();
        let refused = scratch.drive(Verb::Unlock);
        assert!(!refused.ok, "{how}: {}", refused.said);
        assert_eq!(scratch.files(), before, "{how}: nothing moved");
        for words in [
            "unlocked beside a locked changelist of its kind",
            "changelist-seal refuses every commit",
            "copy its text aside, remove the file",
        ] {
            assert!(
                refused.said.contains(words),
                "{how}: {words}: {}",
                refused.said
            );
        }
        assert!(
            !refused.said.contains("commit the changelist first"),
            "{how}: told to commit what no commit takes: {}",
            refused.said
        );

        // What the refusal says to do: the text copied aside, the file removed.
        let aside = std::fs::read_to_string(scratch.rounds().join(stray)).unwrap();
        if how == "untracked" {
            std::fs::remove_file(scratch.rounds().join(stray)).unwrap();
        } else {
            git(scratch.root(), &[
                "rm",
                "-q",
                "-f",
                &format!("mock/design_rounds/{stray}"),
            ]);
            scratch.commit("chore: remove the changelist beside the lock");
        }
        let moved = scratch.drive(Verb::Unlock);
        assert!(moved.ok, "{how}: the round does not move: {}", moved.said);
        assert_eq!(scratch.phase(), Phase::Topic, "{how}");

        // The text goes into the changelist opened next, and the round holds no finding.
        scratch.put("design_rounds/202612120902_changelist.doc.md", &aside);
        assert_eq!(scratch.phase(), Phase::Doc, "{how}");
        let rounds = scratch.rounds();
        assert_eq!(
            mockspace_lint_rules::active_round_findings(&reading_of(&rounds).view(), &rounds),
            Vec::<String>::new(),
            "{how}"
        );
        assert!(scratch.texts().contains(&aside), "{how}: the text is kept");
    }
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
