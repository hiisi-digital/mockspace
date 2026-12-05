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
    [[registry.namespace.field]]\nname = \"n\"\ntype = \"integer\"\n";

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
    assert!(!run.refusals.is_empty());
}
