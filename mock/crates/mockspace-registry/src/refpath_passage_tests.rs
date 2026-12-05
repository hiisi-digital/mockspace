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

/// The passage of the heading `name` in `text`, where the first line is the heading tried.
fn heading(text: &str, name: &str) -> Option<String> {
    Anchor::Heading(name.into())
        .passage(text)
        .map(str::to_string)
}

#[test]
fn a_hash_with_no_space_after_it_is_no_heading_and_ends_no_section() {
    assert_eq!(heading("#tag\n\nbody\n", "tag"), None);
    let text = "## A\n\nx\n#tag inside\n\ny\n## B\n";
    assert_eq!(
        heading(text, "a").as_deref(),
        Some("## A\n\nx\n#tag inside\n\ny\n")
    );
}

#[test]
fn seven_hashes_are_no_heading_and_six_are() {
    assert_eq!(heading("####### seven\n\nbody\n", "seven"), None);
    assert_eq!(
        heading("###### six\n\nbody\n", "six").as_deref(),
        Some("###### six\n\nbody\n")
    );
}

#[test]
fn four_spaces_of_indent_are_code_and_three_are_a_heading() {
    assert_eq!(heading("    # indented\n\nbody\n", "indented"), None);
    assert_eq!(
        heading("   # three spaces\n\nbody\n", "three_spaces").as_deref(),
        Some("   # three spaces\n\nbody\n")
    );
}

#[test]
fn a_tab_after_the_hashes_opens_a_heading_and_a_closing_run_is_no_part_of_its_title() {
    assert_eq!(
        heading("#\tTabbed\n\nbody\n", "tabbed").as_deref(),
        Some("#\tTabbed\n\nbody\n")
    );
    assert_eq!(
        heading("## Closed ##\n\nbody\n", "closed").as_deref(),
        Some("## Closed ##\n\nbody\n")
    );
    assert_eq!(
        heading("## C# notes\n\nbody\n", "c_notes").as_deref(),
        Some("## C# notes\n\nbody\n"),
        "a hash inside the title is the title's"
    );
}

#[test]
fn a_lone_hash_is_an_empty_heading_and_ends_a_section() {
    assert_eq!(
        heading("## A\n\nx\n#\n\ny\n", "a").as_deref(),
        Some("## A\n\nx\n")
    );
}

#[test]
fn an_anchor_resolves_to_the_line_its_passage_starts_at() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("doc.md");
    std::fs::write(&file, TEXT).unwrap();
    let line = |a: Anchor| crate::resolve_anchor(&file, &a);
    assert_eq!(line(Anchor::Heading("the_four_lanes".into())), Some(5));
    assert_eq!(line(Anchor::Lines(7, 9)), Some(7));
    assert_eq!(line(Anchor::Lines(0, 0)), None, "a span starting at zero");
    assert_eq!(
        line(Anchor::Lines(5, 3)),
        None,
        "a span ending before it starts"
    );
    assert_eq!(line(Anchor::Lines(1, 99)), None, "a span past the end");
    std::fs::write(&file, format!("above\n{TEXT}")).unwrap();
    assert_eq!(line(Anchor::Heading("the_four_lanes".into())), Some(6));
}

#[test]
fn a_heading_in_a_fenced_block_is_no_heading_and_ends_no_section() {
    for fence in ["```", "~~~"] {
        let text = format!("## A\n\nx\n{fence}\n## Hidden\n{fence}\n\ny\n## B\n");
        assert_eq!(heading(&text, "hidden"), None, "inside {fence}");
        assert_eq!(
            heading(&text, "a").as_deref(),
            Some(format!("## A\n\nx\n{fence}\n## Hidden\n{fence}\n\ny\n").as_str()),
            "a section runs through a block of {fence}"
        );
        let after = format!("{fence}\n## Hidden\n{fence}\n## Shown\n\nbody\n");
        assert_eq!(
            heading(&after, "shown").as_deref(),
            Some("## Shown\n\nbody\n"),
            "a heading after a block of {fence} is one"
        );
    }
}

#[test]
fn a_fence_of_one_kind_is_not_closed_by_the_other() {
    let text = "~~~\n```\n## Hidden\n```\n~~~\n## Shown\n";
    assert_eq!(heading(text, "hidden"), None);
    assert_eq!(heading(text, "shown").as_deref(), Some("## Shown\n"));
    let ticks = "```\n~~~\n## Hidden\n~~~\n```\n## Shown\n";
    assert_eq!(heading(ticks, "hidden"), None);
    assert_eq!(heading(ticks, "shown").as_deref(), Some("## Shown\n"));
}
