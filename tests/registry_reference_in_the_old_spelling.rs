//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each place does with a reference in the spelling before the standard, as the hand page of
//! the syntax says it: an item of a `ref` field is `malformed-provenance`, and a placeholder in a
//! template, a string field or a document is `unresolved-reference`, each at the commit gate, the
//! push gate and a plain run, each naming the migration, and a generation run says it once.

mod common;
mod reference_gate;

use common::{stderr, taplo_present};
use reference_gate::{Fixture, commit, gate, plain, repo, stage};

/// A reference in the old spelling naming a row in no spelling.
const OLD: &str = "reg::Slot::NoSuch";

fn generation(tmp: &Fixture) -> std::process::Output {
    common::mockspace()
        .current_dir(tmp.mock(""))
        .arg("--generate-only")
        .output()
        .unwrap()
}

/// Every run is red with `kind` at `at`, naming the migration.
fn red_on_every_run(tmp: &Fixture, kind: &str, at: &str) {
    let runs = [
        ("commit", gate(tmp, "--commit")),
        ("push", gate(tmp, "--strict")),
        ("plain", plain(tmp)),
    ];
    for (name, out) in runs {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(
            err.lines().any(|l| {
                l.contains(&format!("ERROR [{kind}]"))
                    && l.contains(at)
                    && l.contains("migrate references-to-letkajenkka")
            }),
            "{name}: {err}"
        );
    }
}

#[test]
fn an_item_of_a_ref_field_in_the_old_spelling_is_malformed_provenance_naming_the_migration() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "registry/old.toml", "[[law]]\nid = \"old\"\nrests_on = [\"Slot::Display\"]\n");
    red_on_every_run(&tmp, "malformed-provenance", "registry/old.toml");
}

#[test]
fn a_template_a_string_field_and_a_document_in_the_old_spelling_fail_every_run() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    for (file, text, at) in [
        ("ALPHA.md.tmpl", format!("See {{{{ {OLD} }}}} here.\n"), "ALPHA.md.tmpl:1"),
        (
            "registry/old.toml",
            format!("[[law]]\nid = \"old\"\ntext = \"see {{{{ {OLD} }}}}\"\n"),
            "registry/old.toml:3",
        ),
        ("research/note.md", format!("# Note\n\nSee {{{{ {OLD} }}}} here.\n"), "research/note.md:3"),
    ] {
        let tmp = repo(&[]);
        stage(&tmp, file, &text);
        red_on_every_run(&tmp, "unresolved-reference", at);
    }
}

/// The control: the same places in the standard's spelling, naming a row that stands, pass.
#[test]
fn the_same_places_in_the_standard_spelling_pass() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "ALPHA.md.tmpl", "See {{ reg::slot::display }} here.\n");
    stage(&tmp, "registry/old.toml", "[[law]]\nid = \"old\"\ntext = \"see {{ reg::slot::display }}\"\n");
    stage(&tmp, "research/note.md", "# Note\n\nSee {{ reg::slot::display }} here.\n");
    for (name, out) in [("commit", gate(&tmp, "--commit")), ("plain", plain(&tmp))] {
        assert_eq!(out.status.code(), Some(0), "{name}: {}", stderr(&out));
    }
}

/// A generation run says a template in the old spelling once, from its source, and not again from
/// the page it rendered.
#[test]
fn a_generation_run_says_a_template_in_the_old_spelling_once() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "ALPHA.md.tmpl", &format!("See {{{{ {OLD} }}}} here.\n"));
    commit(&tmp);
    let out = generation(&tmp);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert_eq!(err.matches("ERROR [unresolved-reference]").count(), 1, "{err}");
    assert!(!err.contains("[dangling-reference]"), "said twice: {err}");
}
