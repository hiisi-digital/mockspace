//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line span is read before it is resolved: one that starts at line zero or ends before it
//! starts is refused as a citation, and only a span reaching past the end of its file is reported
//! as past the end, with the line it reached for.

use super::fragile_tests::found;

/// The one finding of a row citing `cited` in `notes.md`, five lines long, as its kind and text.
fn only(cited: &str) -> (&'static str, String) {
    let mut all = found(cited, true);
    assert_eq!(all.len(), 1, "one finding is owed for `{cited}`: {all:?}");
    let one = all.remove(0);
    (one.kind, one.message)
}

#[test]
fn a_span_ending_before_it_starts_is_refused_as_a_citation_and_never_as_past_the_end() {
    let (kind, message) = only("panel::notes::5..3");
    assert_eq!(kind, "malformed-provenance", "{message}");
    assert!(!message.contains("past the end"), "{message}");
}

#[test]
fn a_span_starting_at_line_zero_is_refused_as_a_citation_and_never_as_past_the_end() {
    let (kind, message) = only("panel::notes::0..3");
    assert_eq!(kind, "malformed-provenance", "{message}");
    assert!(!message.contains("past the end"), "{message}");
}

#[test]
fn a_span_reaching_past_the_end_says_the_line_it_reached_for() {
    let (kind, message) = only("panel::notes::2..99");
    assert_eq!(kind, "unresolvable-provenance");
    assert!(
        message.contains("points past the end of notes (99 requested)"),
        "{message}"
    );
    let within = found("panel::notes::2..5", true);
    assert!(
        within.is_empty(),
        "control: a span inside the file holds: {within:?}"
    );
}
