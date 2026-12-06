//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// The expressions `text` holds where it is read, in order.
fn read(text: &str) -> Vec<&str> {
    placeholders(text).into_iter().map(|p| p.expr).collect()
}

/// Each row: a construct, what of it is read, and a reference after it on a line of its own,
/// `x::after`, which every row asserts is read, so no construct hides what follows it.
const TABLE: &[(&str, &str, &[&str])] = &[
    (
        "a closed fence at the margin",
        "```\n{{ x::inside }}\n```",
        &[],
    ),
    ("a closed tilde fence", "~~~\n{{ x::inside }}\n~~~", &[]),
    (
        "a fence with an info string",
        "```rust\n{{ x::inside }}\n```",
        &[],
    ),
    (
        "a fence closed indented three spaces",
        "```\n{{ x::inside }}\n   ```",
        &[],
    ),
    (
        "a fence closed by a longer run",
        "```\n{{ x::inside }}\n`````",
        &[],
    ),
    (
        "a shorter fence inside a longer one",
        "````\n```\n{{ x::inside }}\n```\n````",
        &[],
    ),
    (
        "a tilde line inside a backtick fence",
        "```\n~~~\n{{ x::inside }}\n```",
        &[],
    ),
    ("a fence never closed", "```\n{{ x::open }}", &["x::open"]),
    (
        "a fence closed by the other character",
        "```\n{{ x::other }}\n~~~",
        &["x::other"],
    ),
    (
        "a fence closed by a shorter run",
        "````\n{{ x::short }}\n```",
        &["x::short"],
    ),
    (
        "a close indented four spaces",
        "```\n{{ x::deep }}\n    ```",
        &["x::deep"],
    ),
    (
        "a close with text after it",
        "```\n{{ x::tail }}\n``` no",
        &["x::tail"],
    ),
    (
        "a backtick fence whose info holds a backtick",
        "``` a`b\n{{ x::info }}\n```",
        &["x::info"],
    ),
    ("an indented fence", "  ```\n  {{ x::indented }}\n  ```", &[
        "x::indented",
    ]),
    (
        "a fence in a blockquote",
        "> ```\n> {{ x::quoted }}\n> ```",
        &["x::quoted"],
    ),
    (
        "a fence in a blockquote never closed",
        "> ```\n> x\n\n{{ x::quoteafter }}",
        &["x::quoteafter"],
    ),
    (
        "a fence in a list item",
        "- ```\n  {{ x::listed }}\n  ```",
        &["x::listed"],
    ),
    (
        "a fence in a list item never closed",
        "- ```\n  x\n\n{{ x::listafter }}",
        &["x::listafter"],
    ),
    (
        "an indented code block",
        "para\n\n    {{ x::codeblock }}",
        &["x::codeblock"],
    ),
    (
        "a byte order mark before a fence",
        "\u{feff}```\n{{ x::bom }}\n```",
        &[],
    ),
    ("a code span", "a `{{ x::span }}` b", &[]),
    (
        "a code span of two backticks",
        "a ``{{ x::two }} ` here`` b",
        &[],
    ),
    (
        "a code span holding a longer run",
        "a ` ``{{ x::run }}`` ` b",
        &[],
    ),
    (
        "a code span over two lines",
        "a `open\n{{ x::spanned }}` b",
        &["x::spanned"],
    ),
    ("a code span never closed", "a `open {{ x::unclosed }}", &[
        "x::unclosed",
    ]),
    (
        "a code span closed by a longer run",
        "a `x {{ x::longer }} ``",
        &["x::longer"],
    ),
    ("a backtick after an escape", "a \\`{{ x::esc }}` b", &[
        "x::esc",
    ]),
    (
        "a heading then a span",
        "# C `open\n{{ x::afterheading }}` b",
        &["x::afterheading"],
    ),
    ("two list items", "- a `x\n- {{ x::seconditem }}` z", &[
        "x::seconditem",
    ]),
    ("a line then a quote", "a `x\n> {{ x::inquote }}` y", &[
        "x::inquote",
    ]),
    ("an escaped placeholder", "a \\{{ x::one }} b", &[]),
    ("an escaped backslash", "a \\\\{{ x::two }} b", &["x::two"]),
    ("three backslashes", "a \\\\\\{{ x::three }} b", &[]),
    ("a placeholder over two lines", "a {{ x::\nsplit }} b", &[]),
    (
        "a span of the line before closing on this one",
        "a `open\nclose` {{ x::carried }} `a` `b`",
        &["x::carried"],
    ),
    (
        "a line two after an open run",
        "a `open\nb\nc `{{ x::later }}` d",
        &["x::later"],
    ),
    (
        "a span past the blank line after an open run",
        "a `open\n\nc `{{ x::past }}` d",
        &[],
    ),
    (
        "a line ending in a carriage return",
        "a {{ x::crlf }}\r\nb",
        &["x::crlf"],
    ),
];

#[test]
fn each_construct_leaves_unread_what_it_should_and_nothing_after_it() {
    for (name, construct, wanted) in TABLE {
        let text = format!("{construct}\n\n{{{{ x::after }}}}\n");
        let mut want: Vec<&str> = wanted.to_vec();
        want.push("x::after");
        assert_eq!(read(&text), want, "{name}: {text:?}");
    }
}

#[test]
fn a_placeholder_names_its_line_and_the_bytes_it_stands_in() {
    let text = "# T\r\n\r\nSee {{ slot::display }} and {{ slot::x }}.\n";
    let found = placeholders(text);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 3);
    assert_eq!(found[0].whole(text), "{{ slot::display }}");
    assert_eq!(found[1].whole(text), "{{ slot::x }}");
    assert_eq!(found[1].expr, "slot::x");
}

#[test]
fn a_byte_order_mark_counts_no_line_and_moves_no_span() {
    let text = "\u{feff}See {{ slot::a }}.";
    let found = placeholders(text);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].whole(text), "{{ slot::a }}");
}

#[test]
fn a_code_span_holding_other_text_keeps_the_place_of_what_follows_it() {
    let text = "a `é ü` {{ slot::b }}";
    let found = placeholders(text);
    assert_eq!(found[0].whole(text), "{{ slot::b }}");
}
