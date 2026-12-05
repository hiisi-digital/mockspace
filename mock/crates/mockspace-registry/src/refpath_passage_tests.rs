//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::Anchor;

const TEXT: &str = "# Title\n\nintro\n\n## The four lanes\n\nlane text\n\n### A detail\n\ndeeper\n\n## Next\n\nafter\n";

const SECTION: &str = "## The four lanes\n\nlane text\n\n### A detail\n\ndeeper\n\n";

#[test]
fn a_heading_stands_for_its_section_up_to_the_next_heading_of_its_level() {
    let lanes = Anchor::Heading("the_four_lanes".into());
    assert_eq!(lanes.passage(TEXT), Some(SECTION));
}

#[test]
fn a_heading_stands_for_the_same_bytes_after_lines_are_put_above_it() {
    let lanes = Anchor::Heading("the_four_lanes".into());
    let edited = format!("a new first line\n\nand another\n{TEXT}");
    assert_eq!(lanes.passage(&edited), Some(SECTION));
}

#[test]
fn a_line_stands_for_other_bytes_after_lines_are_put_above_it() {
    let line = Anchor::Lines(7, 7);
    assert_eq!(line.passage(TEXT), Some("lane text\n"));
    let edited = format!("a new first line\n{TEXT}");
    assert_eq!(
        line.passage(&edited),
        Some("\n"),
        "the line now stands for what moved under it"
    );
}

#[test]
fn a_span_of_lines_stands_for_every_line_in_it() {
    assert_eq!(
        Anchor::Lines(1, 3).passage(TEXT),
        Some("# Title\n\nintro\n")
    );
}

#[test]
fn a_heading_in_a_fence_two_headings_of_one_name_and_a_span_past_the_end_stand_for_nothing() {
    let fenced = "```\n## Hidden\n```\n";
    assert_eq!(Anchor::Heading("hidden".into()).passage(fenced), None);
    let twice = "## Same\n\na\n\n## Same\n\nb\n";
    assert_eq!(Anchor::Heading("same".into()).passage(twice), None);
    assert_eq!(Anchor::Lines(1, 99).passage(TEXT), None);
    assert_eq!(Anchor::Lines(0, 0).passage(TEXT), None);
}

#[test]
fn the_last_section_runs_to_the_end_of_the_text() {
    assert_eq!(
        Anchor::Heading("next".into()).passage(TEXT),
        Some("## Next\n\nafter\n")
    );
}
