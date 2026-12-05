//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree in the first shape and the same rows in the declared shape differ only in what a move
//! changes: the file each row is written in, and the spelling of a reference where the new shape
//! writes one another way and it lands on the same row.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/declared_tree.rs"]
mod helper_declared_tree;

#[path = "common/differ.rs"]
mod helper_differ;

#[path = "common/today_tree.rs"]
mod helper_today_tree;

#[path = "common/write.rs"]
mod helper_write;

use helper_declared_tree::declared_tree;
use helper_differ::differ;
use helper_today_tree::today_tree;
use helper_write::write;
use mockspace_manifest::scratch;

#[test]
fn the_same_rows_in_the_declared_shape_differ_by_the_move_of_each_file_and_nothing_else() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    today_tree(a.path());
    declared_tree(b.path());
    let (code, text) = differ(a.path(), b.path());
    assert_eq!(
        text,
        "moved\ttenet::first\treg/a.toml\tregistry/tenets.toml\n\
         moved\ttenet::second\treg/a.toml\tregistry/tenets.toml\n\
         moved\tticket::t1\treg/b.toml\tregistry/tickets.toml\n"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn a_reference_the_new_shape_writes_with_the_space_in_front_is_respelled_and_lands_alike() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    today_tree(a.path());
    declared_tree(b.path());
    write(
        b.path(),
        "registry/tickets.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"first\"\nrelated = [\"here::tenet::first\", \
         \"mock::t202612011200_plan::readme\"]\n",
    );
    let (code, text) = differ(a.path(), b.path());
    assert_eq!(
        text,
        "changed\tfield\tticket::t1::related\tvalue\t[\"tenet::first\", \"mock::t202612011200_plan::readme\"]\t\
         [\"here::tenet::first\", \"mock::t202612011200_plan::readme\"]\n\
         moved\ttenet::first\treg/a.toml\tregistry/tenets.toml\n\
         moved\ttenet::second\treg/a.toml\tregistry/tenets.toml\n\
         moved\tticket::t1\treg/b.toml\tregistry/tickets.toml\n\
         respelled\tticket::t1::related\ttenet::first\there::tenet::first\ttenet::first\n"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn a_reference_that_came_to_land_on_no_row_is_gone_and_new_and_never_respelled() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    today_tree(a.path());
    declared_tree(b.path());
    write(
        b.path(),
        "registry/tickets.toml",
        "[[ticket]]\nid = \"t1\"\npart_of = \"first\"\nrelated = [\"tenet::nowhere\", \
         \"mock::t202612011200_plan::readme\"]\n",
    );
    let (_, text) = differ(a.path(), b.path());
    assert!(
        text.lines().any(|l| {
            l == "gone\treference\tticket::t1::related\ttenet::first\tto=tenet::first\tstate=resolved"
        }),
        "{text}"
    );
    assert!(
        text.lines().any(|l| {
            l == "new\treference\tticket::t1::related\ttenet::nowhere\tto=tenet::nowhere\tstate=dead"
        }),
        "{text}"
    );
    assert!(!text.contains("respelled"), "{text}");
}

#[test]
fn a_header_spelled_with_a_hyphen_has_the_place_of_the_declared_kind_with_an_underscore() {
    let (a, b) = (scratch::tempdir().unwrap(), scratch::tempdir().unwrap());
    write(a.path(), "cfg.toml", "[[source]]\nunder = \"registry\"\n");
    write(a.path(), "registry/x.toml", "[[some-kind]]\nid = \"one\"\n");
    write(
        b.path(),
        "cfg.toml",
        "space = \"here\"\n[registry]\ndir = \"registry\"\n[[registry.namespace]]\nkey = \"some-kind\"\n",
    );
    write(b.path(), "registry/x.toml", "[[some-kind]]\nid = \"one\"\n");
    let (code, text) = differ(a.path(), b.path());
    assert_eq!((code, text.as_str()), (Some(0), ""));
}
