//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A planted dead citation shows, and so does a planted dead reference.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/diff.rs"]
mod helper_diff;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/sample.rs"]
mod helper_sample;

#[path = "common/write.rs"]
mod helper_write;

use helper_diff::diff;
use helper_lines::lines;
use helper_sample::{CFG, sample};
use helper_write::write;
use mockspace_manifest::scratch;

fn planted(extra: &str) -> (Vec<String>, Vec<String>) {
    let tmp = scratch::tempdir().unwrap();
    sample(tmp.path());
    let before = lines(tmp.path(), CFG);
    write(tmp.path(), "reg/c.toml", extra);
    let after = lines(tmp.path(), CFG);
    let (gone, new) = diff(&before, &after);
    assert!(gone.is_empty(), "{gone:?}");
    (new, after)
}

#[test]
fn a_dead_path_citation_shows_as_missing() {
    let (new, _) = planted("[[k]]\nid = \"c\"\nwhat = \"see notes/202612019999_gone/README.md\"\n");
    assert!(
        new.iter().any(|l| {
            l.starts_with("citation\tk::c::what\tnotes/202612019999_gone/README.md\tstate=missing")
        }),
        "{new:?}"
    );
}

#[test]
fn the_live_citation_beside_it_is_not_missing() {
    let (_, after) =
        planted("[[k]]\nid = \"c\"\nwhat = \"see notes/202612011200_plan/README.md\"\n");
    assert!(
        after
            .iter()
            .any(|l| l.starts_with("citation\tk::c::what\t") && l.contains("state=exists"))
    );
    assert!(
        !after
            .iter()
            .any(|l| l.starts_with("citation\tk::c::") && l.contains("state=missing"))
    );
}

#[test]
fn a_dead_rooted_citation_shows_as_missing() {
    let (new, _) =
        planted("[[k]]\nid = \"c\"\nrelated = [\"mock::research::t202612019999_gone::readme\"]\n");
    assert!(
        new.iter()
            .any(|l| l.starts_with("citation\tk::c::related\t") && l.contains("state=missing")),
        "{new:?}"
    );
}

#[test]
fn a_dead_row_reference_shows_as_dead() {
    let (new, _) = planted("[[k]]\nid = \"c\"\nrelated = [\"tenet::nobody\"]\n");
    assert!(
        new.iter().any(|l| {
            l.contains("tenet::nobody")
                && l.contains("to=tenet::nobody")
                && l.contains("state=dead")
        }),
        "{new:?}"
    );
}

#[test]
fn a_dead_plain_reference_in_a_reference_field_shows_as_dead() {
    let (new, _) = planted("[[k]]\nid = \"c\"\nneeds = \"nobody_has_this_id\"\n");
    assert!(
        new.iter()
            .any(|l| l.starts_with("reference\tk::c::needs\t") && l.contains("state=dead")),
        "{new:?}"
    );
}

#[test]
fn a_dead_reference_after_a_marker_shows_as_dead() {
    let (new, _) = planted("[[k]]\nid = \"c\"\nwhat = \"dropped; for: nobody_has_this_id\"\n");
    assert!(
        new.iter().any(|l| {
            l.starts_with("reference\tk::c::what\tnobody_has_this_id") && l.contains("state=dead")
        }),
        "{new:?}"
    );
}

#[test]
fn a_citation_that_steps_out_of_the_root_is_outside_and_never_looked_up() {
    let (new, _) = planted("[[k]]\nid = \"c\"\nwhat = \"see notes/../../etc/passwd\"\n");
    assert!(
        new.iter()
            .any(|l| l.starts_with("citation\tk::c::what\t") && l.contains("state=outside")),
        "{new:?}"
    );
}
