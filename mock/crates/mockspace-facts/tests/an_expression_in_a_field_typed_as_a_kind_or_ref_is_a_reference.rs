//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A whole value in braces in a field of a declared tree typed as a kind or as `ref`, alone or as
//! a member of a list, is one `reference` fact of the expression as written: where the path in it
//! lands it is `resolved`, where it names no row it is `dead`, and an expression that is no path,
//! `refsto(...)`, lands nowhere and is `foreign`, the registry's own walk taking no edge there.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/write.rs"]
mod helper_write;

use helper_write::write;
use mockspace_facts::{Described, facts};
use mockspace_manifest::scratch;

const CFG: &str = "space = \"here\"\n\
    [registry]\ndir = \"registry\"\n\n\
    [[registry.namespace]]\nkey = \"tenet\"\n\
    [[registry.namespace.field]]\nname = \"needs\"\ntype = \"tenet\"\n\
    [[registry.namespace.field]]\nname = \"peers\"\ntype = \"tenet[]\"\n\
    [[registry.namespace.field]]\nname = \"see\"\ntype = \"ref\"\n\
    [[registry.namespace.field]]\nname = \"links\"\ntype = \"ref[]\"\n";

/// The `reference` lines of a tree whose one row, `first`, writes `fields` and whose other, `second`,
/// writes none.
fn references(fields: &str) -> Vec<String> {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.path(),
        "registry/t.toml",
        &format!("[[tenet]]\nid = \"first\"\n{fields}\n[[tenet]]\nid = \"second\"\n"),
    );
    let shape = Described::from_text(CFG).unwrap();
    let run = facts(tmp.path(), &shape, &[]);
    assert!(run.refusals.is_empty(), "{:?}", run.refusals);
    run.facts
        .iter()
        .map(|f| f.line())
        .filter(|l| l.starts_with("reference\t"))
        .collect()
}

fn line(field: &str, written: &str, to: &str, state: &str) -> String {
    format!("reference\ttenet::first::{field}\t{written}\tto={to}\tstate={state}")
}

#[test]
fn an_expression_that_resolves_is_a_resolved_reference_in_each_field_and_list() {
    let got = references(
        "needs = \"{{ tenet::second }}\"\nsee = \"{{ tenet::second }}\"\n\
         peers = [\"{{ tenet::second }}\"]\nlinks = [\"{{ tenet::second }}\"]\n",
    );
    let want: Vec<String> = ["needs", "peers", "see", "links"]
        .iter()
        .map(|f| line(f, "{{ tenet::second }}", "tenet::second", "resolved"))
        .collect();
    assert_eq!(sorted(got), sorted(want));
}

#[test]
fn an_expression_that_names_no_row_is_a_dead_reference_in_each_field_and_list() {
    let got = references(
        "needs = \"{{ tenet::nowhere }}\"\nsee = \"{{ tenet::nowhere }}\"\n\
         peers = [\"{{ tenet::nowhere }}\"]\nlinks = [\"{{ tenet::nowhere }}\"]\n",
    );
    let want: Vec<String> = ["needs", "peers", "see", "links"]
        .iter()
        .map(|f| line(f, "{{ tenet::nowhere }}", "tenet::nowhere", "dead"))
        .collect();
    assert_eq!(sorted(got), sorted(want));
}

#[test]
fn a_refsto_expression_is_a_foreign_reference_in_each_field_and_list() {
    let got = references(
        "needs = \"{{ refsto(tenet::second) }}\"\nsee = \"{{ refsto(tenet::second) }}\"\n\
         peers = [\"{{ refsto(tenet::second) }}\"]\nlinks = [\"{{ refsto(tenet::second) }}\"]\n",
    );
    let written = "{{ refsto(tenet::second) }}";
    let want: Vec<String> = ["needs", "peers", "see", "links"]
        .iter()
        .map(|f| line(f, written, written, "foreign"))
        .collect();
    assert_eq!(sorted(got), sorted(want));
}

fn sorted(mut lines: Vec<String>) -> Vec<String> {
    lines.sort();
    lines
}
