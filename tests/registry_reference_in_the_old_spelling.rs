//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each place does with a reference in the spelling before the standard, as the hand page of
//! the syntax says it: an item of a `ref` field is `malformed-provenance` on every run, naming the
//! migration; a template is `dangling-reference` of a generation run; a string field and a document
//! read none, since it is no reference under the standard.

mod common;
mod reference_gate;

use common::{stderr, taplo_present};
use reference_gate::{Fixture, commit, gate, plain, repo, stage};

const OLD: &str = "Slot::Display";

fn generation(tmp: &Fixture) -> std::process::Output {
    common::mockspace()
        .current_dir(tmp.mock(""))
        .arg("--generate-only")
        .output()
        .unwrap()
}

#[test]
fn an_item_of_a_ref_field_in_the_old_spelling_is_malformed_provenance_naming_the_migration() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "registry/old.toml", &format!("[[law]]\nid = \"old\"\nrests_on = [\"{OLD}\"]\n"));
    let commit_gate = gate(&tmp, "--commit");
    commit(&tmp);
    for (name, out) in [("commit", commit_gate), ("plain", plain(&tmp))] {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(
            err.lines().any(|l| l.contains("ERROR [malformed-provenance]")
                && l.contains("migrate references-to-letkajenkka")),
            "{name}: {err}"
        );
    }
}

#[test]
fn a_template_in_the_old_spelling_is_a_dangling_reference_of_a_generation_run() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "ALPHA.md.tmpl", &format!("See {{{{ {OLD} }}}} here.\n"));
    commit(&tmp);
    let out = generation(&tmp);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("ERROR [dangling-reference]") && err.contains(OLD), "{err}");
    assert!(!err.contains("[unresolved-reference]"), "said twice: {err}");
}

#[test]
fn a_string_field_and_a_document_in_the_old_spelling_are_not_read() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "registry/old.toml", &format!("[[law]]\nid = \"old\"\ntext = \"see {{{{ {OLD} }}}}\"\n"));
    stage(&tmp, "research/note.md", &format!("# Note\n\nSee {{{{ {OLD} }}}} here.\n"));
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    // The control: the same places in the standard's spelling, naming no row, are read.
    stage(&tmp, "research/note.md", "# Note\n\nSee {{ slot::nosuch }} here.\n");
    let out = gate(&tmp, "--commit");
    assert!(stderr(&out).contains("research/note.md:3:"), "{}", stderr(&out));
}
