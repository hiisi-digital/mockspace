//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row is not deleted or renamed while anything still refers to it. The commit that does it is
//! red at the commit gate and at the push gate, with each reference that stands named, whichever
//! file holds it and whether or not the commit touches that file: an unchanged row, an unchanged
//! template and an unchanged document.
//!
//! The control is the commit that moves the references with the row, which is green.

mod common;
mod reference_gate;

use std::process::Output;

use common::{push_base, stderr, taplo_present, write};
use reference_gate::{Fixture, commit, gate, plain, repo, stage};

const TEMPLATE: (&str, &str) = ("ALPHA.md.tmpl", "See {{ slot::display }} here.\n");
const NOTE: (&str, &str) = ("research/note.md", "# Note\n\nSee {{ slot::display }} here.\n");

/// The registry file with `display` gone, and with it renamed.
const DELETED: &str = "[[slot]]\nid = \"other\"\n";
const RENAMED: &str = "[[slot]]\nid = \"screen\"\n";

/// A repository where an unchanged row (`sway`), an unchanged template and an unchanged document
/// each refer to `slot::display`, with the base pushed.
fn referred_to() -> Fixture {
    let tmp = repo(&[TEMPLATE, NOTE]);
    push_base(&tmp.root);
    tmp
}

/// Every reference that stands is named, at its file and line, as an error.
fn assert_each_reference_named(what: &str, out: &Output) {
    let err = stderr(out);
    assert_eq!(out.status.code(), Some(1), "{what}: {err}");
    for at in ["registry/other.toml:3:", "ALPHA.md.tmpl:1:", "research/note.md:3:"] {
        assert!(
            err.lines()
                .any(|l| l.contains("ERROR [unresolved-reference]") && l.contains(at)),
            "{what}: the reference at {at} is not named: {err}"
        );
    }
}

#[test]
fn deleting_a_row_that_is_referred_to_fails_both_gates() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = referred_to();
    stage(&tmp, "registry/slots.toml", DELETED);
    assert_each_reference_named("the commit gate", &gate(&tmp, "--commit"));
    commit(&tmp);
    assert_each_reference_named("the push gate", &gate(&tmp, "--strict"));
    assert_each_reference_named("a plain run", &plain(&tmp));
}

#[test]
fn renaming_a_row_that_is_referred_to_fails_both_gates() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = referred_to();
    stage(&tmp, "registry/slots.toml", RENAMED);
    assert_each_reference_named("the commit gate", &gate(&tmp, "--commit"));
    commit(&tmp);
    assert_each_reference_named("the push gate", &gate(&tmp, "--strict"));
    assert_each_reference_named("a plain run", &plain(&tmp));
}

/// The control: the same rename, with every reference moved to the new name in the same commit,
/// is green, so the failures above are the references and not the change.
#[test]
fn renaming_a_row_and_what_refers_to_it_in_one_commit_is_green() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = referred_to();
    stage(&tmp, "registry/slots.toml", RENAMED);
    write(
        &tmp.mock("registry/other.toml"),
        "[[answer]]\nid = \"sway\"\nslot = \"screen\"\n",
    );
    stage(&tmp, TEMPLATE.0, "See {{ slot::screen }} here.\n");
    stage(&tmp, NOTE.0, "# Note\n\nSee {{ slot::screen }} here.\n");
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    commit(&tmp);
    let out = gate(&tmp, "--strict");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}
