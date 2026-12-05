//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A text of facts is what a run prints, and a run ends every line with a line break: a text whose
//! last line has none is cut short, and is refused as no facts, never taken as equal to the whole.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use mockspace_facts::{NotFacts, difference};

const WHOLE: &str = "row\tk::a\t1\nid\tk::a\tid\n";

#[test]
fn a_text_cut_short_is_not_equal_to_the_whole_one_it_is_no_facts() {
    let cut = WHOLE.strip_suffix('\n').unwrap();
    let refused = difference(cut, WHOLE).unwrap_err();
    assert_eq!(refused.side, "before");
    assert_eq!(refused.line, 2);
    assert!(refused.why.contains("line break"), "{refused}");
    let after = difference(WHOLE, cut).unwrap_err();
    assert_eq!((after.side, after.line), ("after", 2));
}

#[test]
fn a_text_of_one_line_without_its_break_is_refused_at_line_one() {
    let refused: NotFacts = difference("row\tk::a\t1", "").unwrap_err();
    assert_eq!((refused.side, refused.line), ("before", 1));
}

#[test]
fn a_whole_text_and_the_empty_text_are_still_texts_of_facts() {
    assert!(!difference(WHOLE, WHOLE).unwrap().differs());
    assert!(!difference("", "").unwrap().differs());
    assert!(difference("", WHOLE).unwrap().differs());
}

#[test]
fn a_line_that_is_no_fact_is_refused_before_a_missing_break_is() {
    let refused = difference("row\tk::a\t1\nnothing", "").unwrap_err();
    assert_eq!(refused.line, 2);
    assert!(!refused.why.contains("line break"), "{refused}");
}
