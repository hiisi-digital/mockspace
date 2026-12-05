//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tree whose kinds are declared is read through the registry: its rows are typed and keyed as
//! the registry keys them, a field a kind folds out of a key is a field of the row, a reference
//! is landed by the registry's resolver, and what the registry refuses is a refusal of the run.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/write.rs"]
mod helper_write;

use std::path::Path;

use helper_write::write;
use mockspace_facts::{Described, Run, facts};
use mockspace_manifest::scratch;

const CFG: &str = "space = \"here\"\n\
    [registry]\ndir = \"registry\"\n\n\
    [[registry.namespace]]\nkey = \"tenet\"\n\
    [[registry.namespace.field]]\nname = \"what\"\ntype = \"string\"\n\n\
    [[registry.namespace]]\nkey = \"step\"\npath = \"tenet\"\n\
    [[registry.namespace.field]]\nname = \"tenet\"\ntype = \"tenet\"\n\
    [[registry.namespace.field]]\nname = \"done\"\ntype = \"boolean\"\n\
    [[registry.namespace.field]]\nname = \"at\"\ntype = \"date\"\n\
    [[registry.namespace.field]]\nname = \"n\"\ntype = \"integer\"\n\
    [[registry.namespace.field]]\nname = \"link\"\ntype = \"ref\"\n\
    [[registry.namespace.field]]\nname = \"links\"\ntype = \"ref[]\"\n\
    [[registry.namespace.field]]\nname = \"peers\"\ntype = \"tenet[]\"\n\
    [[registry.namespace.field]]\nname = \"note\"\ntype = \"string\"\n";

fn read(root: &Path) -> Run {
    let shape = Described::from_text(CFG).unwrap();
    facts(root, &shape, &[])
}

fn lines(run: &Run) -> Vec<String> {
    run.facts.iter().map(|f| f.line()).collect()
}

/// The rows of a small tree, written under a scratch directory that is returned.
fn tree() -> impl AsRef<Path> {
    let tmp = scratch::tempdir().unwrap();
    write(
        tmp.as_ref(),
        "registry/t.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"x\"\n",
    );
    write(
        tmp.as_ref(),
        "registry/s.toml",
        "[[step]]\nid = \"first::s1\"\ndone = true\nat = 2026-12-05\nn = 3\n",
    );
    tmp
}

#[test]
fn a_row_is_its_folded_kind_and_key_with_its_id_first_and_counted() {
    let tmp = tree();
    let run = read(tmp.as_ref());
    assert!(run.refusals.is_empty(), "{:?}", run.refusals);
    let got = lines(&run);
    for want in [
        "row\tstep::first::s1\t5",
        "id\tstep::first::s1\tid",
        "file\tstep::first::s1\tregistry/s.toml",
        "field\tstep::first::s1::id\tfirst::s1",
        "field\tstep::first::s1::done\ttrue\ttype=boolean",
        "field\tstep::first::s1::at\t2026-12-05\ttype=datetime",
        "field\tstep::first::s1::n\t3\ttype=integer",
    ] {
        assert!(got.contains(&want.to_string()), "{want}\n{got:#?}");
    }
}

#[test]
fn a_field_the_kind_folds_out_of_the_key_is_a_field_and_a_reference_by_its_declaration() {
    let tmp = tree();
    let got = lines(&read(tmp.as_ref()));
    assert!(
        got.contains(&"field\tstep::first::s1::tenet\tfirst".to_string()),
        "{got:#?}"
    );
    assert!(
        got.contains(
            &"reference\tstep::first::s1::tenet\tfirst\tto=tenet::first\tstate=resolved"
                .to_string()
        ),
        "{got:#?}"
    );
}

#[test]
fn a_reference_to_no_row_is_dead_and_one_to_no_space_or_kind_is_foreign() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/t.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"tenet::gone\"\n\n[[tenet]]\nid = \"second\"\nwhat = \"elsewhere::x::y\"\n",
    );
    let got = lines(&read(tmp.as_ref()));
    assert!(
        got.contains(
            &"reference\ttenet::first::what\ttenet::gone\tto=tenet::gone\tstate=dead".to_string()
        ),
        "{got:#?}"
    );
    assert!(
        got.contains(
            &"reference\ttenet::second::what\telsewhere::x::y\tto=elsewhere::x::y\tstate=foreign"
                .to_string()
        ),
        "{got:#?}"
    );
    assert!(!got.iter().any(|l| l.contains("state=ambiguous")));
}

#[test]
fn a_top_level_key_that_is_no_table_is_a_refusal_naming_the_file_and_no_loose_fact() {
    let tmp = tree();
    write(tmp.as_ref(), "registry/x.toml", "title = \"x\"\n");
    let run = read(tmp.as_ref());
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    assert_eq!(run.refusals[0].file, "registry/x.toml");
    assert!(
        run.refusals[0].reason.contains("not-rows"),
        "{}",
        run.refusals[0].reason
    );
    assert!(lines(&run).iter().all(|l| !l.starts_with("loose")));
}

#[test]
fn a_row_the_registry_refuses_is_a_refusal_and_gives_no_facts() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/bad.toml",
        "[[tenet]]\nwhat = \"no id\"\n\n[[nokind]]\nid = \"a\"\n\n[[tenet]]\nid = \"u\"\nundeclared = 1\n",
    );
    let run = read(tmp.as_ref());
    let reasons: Vec<&str> = run.refusals.iter().map(|r| r.reason.as_str()).collect();
    assert_eq!(run.refusals.len(), 3, "{reasons:?}");
    assert!(run.refusals.iter().all(|r| r.file == "registry/bad.toml"));
    let got = lines(&run);
    assert!(got.iter().all(|l| !l.contains("tenet::u")), "{got:#?}");
    // The row with no `id` is a row the registry refuses, so it gives no facts at all: the facts
    // of the tree are those of the tree without the file.
    let alone = tree();
    let without = lines(&read(alone.as_ref()));
    assert_eq!(got, without);
}

#[test]
fn two_rows_of_one_id_are_both_withheld_and_named() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/dup.toml",
        "[[tenet]]\nid = \"d\"\n\n[[tenet]]\nid = \"d\"\n",
    );
    let run = read(tmp.as_ref());
    assert_eq!(run.refusals.len(), 1, "{:?}", run.refusals);
    assert!(
        run.refusals[0].reason.contains("duplicate-id"),
        "{}",
        run.refusals[0].reason
    );
    assert!(lines(&run).iter().all(|l| !l.contains("tenet::d")));
}

#[test]
fn a_kind_declared_wrong_is_a_refusal_of_the_run() {
    let tmp = tree();
    let shape = Described::from_text(
        "space = \"here\"\n[registry]\n[[registry.namespace]]\nkey = \"tenet\"\n\
         [[registry.namespace.field]]\nname = \"what\"\ntype = \"nothing\"\n",
    )
    .unwrap();
    let run = facts(tmp.as_ref(), &shape, &[]);
    let reasons: Vec<&str> = run.refusals.iter().map(|r| r.reason.as_str()).collect();
    let named: Vec<_> = run
        .refusals
        .iter()
        .filter(|r| r.file == "the config" && r.reason.starts_with("unknown-field-type"))
        .collect();
    assert_eq!(named.len(), 1, "{reasons:?}");
    assert!(named[0].reason.contains("nothing"), "{}", named[0].reason);
}

fn has(got: &[String], line: &str) -> bool {
    got.iter().any(|l| l == line)
}

fn on_a_place<'a>(got: &'a [String], place: &str) -> Vec<&'a String> {
    let head = format!("reference\t{place}\t");
    got.iter().filter(|l| l.starts_with(&head)).collect()
}

#[test]
fn a_field_typed_ref_is_a_reference_by_its_declaration_resolved_or_dead() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nlink = \"tenet::first\"\n\n\
         [[step]]\nid = \"first::b\"\nlink = \"tenet::gone\"\n",
    );
    let run = read(tmp.as_ref());
    assert!(run.refusals.is_empty(), "{:?}", run.refusals);
    let got = lines(&run);
    assert_eq!(
        on_a_place(&got, "step::first::a::link"),
        ["reference\tstep::first::a::link\ttenet::first\tto=tenet::first\tstate=resolved"],
        "{got:#?}"
    );
    assert_eq!(
        on_a_place(&got, "step::first::b::link"),
        ["reference\tstep::first::b::link\ttenet::gone\tto=tenet::gone\tstate=dead"],
        "{got:#?}"
    );
}

#[test]
fn a_ref_naming_no_space_or_kind_is_foreign_and_so_is_a_plain_name_in_a_ref() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nlink = \"elsewhere::x\"\n\n\
         [[step]]\nid = \"first::b\"\nlink = \"first\"\n",
    );
    let run = read(tmp.as_ref());
    let got = lines(&run);
    assert_eq!(
        on_a_place(&got, "step::first::a::link"),
        ["reference\tstep::first::a::link\telsewhere::x\tto=elsewhere::x\tstate=foreign"],
        "{got:#?}"
    );
    assert_eq!(
        on_a_place(&got, "step::first::b::link"),
        ["reference\tstep::first::b::link\tfirst\tto=first\tstate=foreign"],
        "{got:#?}"
    );
}

#[test]
fn a_list_of_rows_is_a_reference_for_each_member_resolved_or_dead() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\npeers = [\"first\", \"gone\"]\n",
    );
    let got = lines(&read(tmp.as_ref()));
    let on = on_a_place(&got, "step::first::a::peers");
    assert_eq!(
        on,
        [
            "reference\tstep::first::a::peers\tfirst\tto=tenet::first\tstate=resolved",
            "reference\tstep::first::a::peers\tgone\tto=tenet::gone\tstate=dead",
        ],
        "{got:#?}"
    );
}

#[test]
fn a_list_of_ref_is_a_reference_for_each_member_resolved_or_dead() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nlinks = [\"tenet::first\", \"tenet::gone\"]\n",
    );
    let got = lines(&read(tmp.as_ref()));
    assert_eq!(
        on_a_place(&got, "step::first::a::links"),
        [
            "reference\tstep::first::a::links\ttenet::first\tto=tenet::first\tstate=resolved",
            "reference\tstep::first::a::links\ttenet::gone\tto=tenet::gone\tstate=dead",
        ],
        "{got:#?}"
    );
}

#[test]
fn a_field_typed_as_a_kind_with_a_path_for_its_key_prints_one_reference_not_two() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/t.toml",
        "[[tenet]]\nid = \"first\"\nwhat = \"x\"\n\n[[tenet]]\nid = \"sec::ond\"\nwhat = \"y\"\n",
    );
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\npeers = [\"sec::ond\"]\n",
    );
    let got = lines(&read(tmp.as_ref()));
    assert_eq!(
        on_a_place(&got, "step::first::a::peers"),
        ["reference\tstep::first::a::peers\tsec::ond\tto=tenet::sec::ond\tstate=resolved"],
        "{got:#?}"
    );
}

#[test]
fn a_row_whose_key_is_a_path_prints_no_reference_at_its_own_id() {
    let tmp = tree();
    let got = lines(&read(tmp.as_ref()));
    assert!(
        has(&got, "field\tstep::first::s1::id\tfirst::s1"),
        "{got:#?}"
    );
    assert!(
        on_a_place(&got, "step::first::s1::id").is_empty(),
        "{got:#?}"
    );
}

#[test]
fn a_string_field_with_a_path_is_still_a_candidate_by_its_shape_once() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nnote = \"tenet::first\"\n",
    );
    let got = lines(&read(tmp.as_ref()));
    assert_eq!(
        on_a_place(&got, "step::first::a::note"),
        ["reference\tstep::first::a::note\ttenet::first\tto=tenet::first\tstate=resolved"],
        "{got:#?}"
    );
}

#[test]
fn a_plain_name_in_a_string_is_no_reference_in_this_shape() {
    let tmp = tree();
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nnote = \"first\"\n",
    );
    let got = lines(&read(tmp.as_ref()));
    assert!(
        on_a_place(&got, "step::first::a::note").is_empty(),
        "{got:#?}"
    );
}

#[test]
fn a_ref_whose_first_name_is_a_root_is_a_citation_and_no_reference() {
    let tmp = tree();
    write(tmp.as_ref(), "mock/plan.md", "# a plan\n");
    write(
        tmp.as_ref(),
        "registry/r.toml",
        "[[step]]\nid = \"first::a\"\nlink = \"mock::plan\"\n",
    );
    let text = format!("{CFG}\n[[root]]\nname = \"mock\"\nunder = \"mock\"\n");
    let shape = Described::from_text(&text).unwrap();
    let got = lines(&facts(tmp.as_ref(), &shape, &[]));
    assert_eq!(
        got.iter()
            .filter(|l| {
                (l.starts_with("citation\t") || l.starts_with("reference\t"))
                    && l.contains("step::first::a::link\tmock::plan")
            })
            .collect::<Vec<_>>(),
        ["citation\tstep::first::a::link\tmock::plan\tstate=exists"],
        "{got:#?}"
    );
}
