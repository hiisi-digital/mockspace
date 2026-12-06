//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a run leaves unread of a template and a document, and what it reads, through the one reader
//! the renderer reads through too: a fenced block opening at the left margin and closed, a code span
//! on one line, and an escaped placeholder are left unread; a fence in a blockquote or a list,
//! closed or not, an indented code block and a code span over lines are read, and nothing hides
//! what follows it.

mod common;
mod reference_gate;

use common::{stderr, taplo_present};
use reference_gate::{commit, gate, plain, repo, stage};

/// Each file, what it holds, and the slugs it names: read, at their lines, or left unread.
const FILES: &[(&str, &str, &[(&str, u32)], &[&str])] = &[
    ("a.md", "# A\n\n> ```\n> x\n\nThen {{ slot::quoteafter }} here.\n", &[("quoteafter", 6)], &[]),
    ("b.md", "# B\n\n- ```\n  x\n\nThen {{ slot::listafter }} here.\n", &[("listafter", 6)], &[]),
    ("c.md", "# C `open\n{{ slot::afterheading }}` b\n", &[("afterheading", 2)], &[]),
    ("d.md", "- a `x\n- {{ slot::seconditem }}` z\n", &[("seconditem", 2)], &[]),
    ("e.md", "# E\n\n    {{ slot::indented }}\n", &[("indented", 3)], &[]),
    (
        "f.md",
        "# F\n\n````\n```\n{{ slot::inner }}\n```\n````\n\n{{ slot::afterfour }}\n",
        &[("afterfour", 9)],
        &["inner"],
    ),
    (
        "g.md",
        "# G\n\nOne \\{{ slot::eone }} two \\\\{{ slot::etwo }} three \\\\\\{{ slot::ethree }}.\n",
        &[("etwo", 3)],
        &["eone", "ethree"],
    ),
    ("h.md.tmpl", "# H\n\n> ```\n> x\n\nThen {{ slot::tmplafter }} here.\n", &[("tmplafter", 6)], &[]),
    ("i.md", "a `x\n> {{ slot::inquote }}` y\n", &[("inquote", 2)], &[]),
    ("j.md", "# J\r\n\r\nSee {{ slot::crlfdoc }}.\r\n", &[("crlfdoc", 3)], &[]),
    ("k.md", "\u{feff}```\n{{ slot::bomfenced }}\n```\n", &[], &["bomfenced"]),
    (
        "fences.md",
        "# Q\n\n> ```\n> {{ slot::quoted }}\n> ```\n\n- item\n\n  ```\n  {{ slot::listed }}\n  ```\n",
        &[("quoted", 4), ("listed", 10)],
        &[],
    ),
    (
        "spans.md",
        "# S\n\nWrite `the form\n{{ slot::spanlines }}` to cite.\n\nA path \\\\{{ slot::escapedslash }} here.\n",
        &[("spanlines", 4), ("escapedslash", 6)],
        &[],
    ),
    ("l.md", "a `{{ slot::inspan }}` b and {{ slot::afterspan }}\n", &[("afterspan", 1)], &["inspan"]),
];

#[test]
fn each_construct_leaves_unread_only_what_the_reader_leaves_and_hides_nothing_after_it() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    for (file, text, _, _) in FILES {
        stage(&tmp, &format!("research/{file}"), text);
    }
    let commit_gate = gate(&tmp, "--commit");
    commit(&tmp);
    for (name, out) in [("commit", commit_gate), ("plain", plain(&tmp))] {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        for (file, _, read, unread) in FILES {
            for (slug, line) in *read {
                let at = format!("research/{file}:{line}: {{{{ slot::{slug} }}}} does not resolve");
                assert!(err.contains(&at), "{name}: {at} was not read: {err}");
            }
            for slug in *unread {
                assert!(!err.contains(&format!("slot::{slug} ")), "{name}: {slug} was read: {err}");
            }
        }
    }
}

/// A blockquote whose fence is never closed holds nothing unread: the renderer writes the
/// reference after it that resolves, and a run says the one that does not, at the gate and at
/// generation alike, as it says them with the fence closed.
#[test]
fn a_fence_never_closed_in_a_blockquote_leaves_nothing_on_a_page_unread() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    for quote in ["> ```\n> x\n", "> ```\n> x\n> ```\n"] {
        let tmp = repo(&[]);
        let text = format!("# Alpha\n\n{quote}\nGood {{{{ slot::display }}}} bad {{{{ slot::nosuchrow }}}}.\n");
        stage(&tmp, "ALPHA.md.tmpl", &text);
        let out = gate(&tmp, "--commit");
        assert!(stderr(&out).contains("ALPHA.md.tmpl:"), "{}", stderr(&out));
        assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
        commit(&tmp);
        let out = common::mockspace()
            .current_dir(tmp.mock(""))
            .arg("--generate-only")
            .output()
            .unwrap();
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{err}");
        assert!(err.contains("slot::nosuchrow"), "{err}");
        let page = std::fs::read_to_string(tmp.root.join("docs/ALPHA.md")).unwrap();
        assert!(page.contains("Good display bad {{ slot::nosuchrow }}."), "{page}");
    }
}
