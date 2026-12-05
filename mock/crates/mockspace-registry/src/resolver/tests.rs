//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The resolver held to what it promises, each case with its failing one.

use std::fs;

use super::*;
use crate::typed::{Kinds, Layer, Table};
use crate::{Env, TextView};

#[test]
fn an_id_is_read_by_the_standard_and_its_root_is_held_folded() {
    let id = IdPath::parse("ikiuni-renderer::a_row::field").unwrap();
    assert_eq!(id.names(), ["ikiuni_renderer", "a_row", "field"]);
    assert_eq!(id.to_string(), "ikiuni_renderer::a_row::field");
    for refused in ["a::B", "a::b-c", "a:::b", "a::{b,c}", "a::*", "", "Upper"] {
        assert!(IdPath::parse(refused).is_err(), "`{refused}` is no id");
    }
}

#[test]
fn a_rows_path_is_its_kind_then_the_names_of_its_key() {
    let (kinds, _) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"note\"\n",
    }]);
    let mut reg = Registry::new(kinds);
    reg.gather(&Origin::Own, &Table, "a.toml", b"[[note]]\nid = \"c::d\"\n");
    let reg = reg.close();
    let row = reg.row("note", "c::d").unwrap();
    assert_eq!(row.id().path(), IdPath::parse("note::c::d").unwrap());
}

#[test]
fn a_key_the_standard_refuses_is_malformed() {
    let (kinds, _) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"note\"\n",
    }]);
    let mut reg = Registry::new(kinds);
    reg.gather(
        &Origin::Own,
        &Table,
        "a.toml",
        b"[[note]]\nid = \"c:::d\"\n[[note]]\nid = \"e::f\"\n",
    );
    let reg = reg.close();
    let kinds: Vec<&str> = reg.refusals().iter().map(Refusal::kind).collect();
    assert_eq!(kinds, ["malformed-key"]);
    assert!(reg.row("note", "e::f").is_some());
}

#[test]
fn the_origins_are_each_space_read_once_and_the_spaces_fold_their_names() {
    let reg = contract::world();
    let origins: Vec<&Origin> = reg.origins().collect();
    assert_eq!(origins, [&Origin::Own, &contract::far()]);
    let (spaces, refused) = Spaces::check(&reg, Some("Home"), &[]);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(spaces.named("home"), Some(&Origin::Own));
    assert_eq!(spaces.named("far_side"), Some(&contract::far()));
    assert_eq!(
        spaces.name_of(&contract::far()).map(SpaceName::as_str),
        Some("far_side")
    );
}

/// A project whose config writes `project_name` and `[registry.resolve]`, with its mock directory.
fn project(config: &str) -> (tempfile::TempDir, Env) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::create_dir_all(dir.path().join("mock")).unwrap();
    fs::write(dir.path().join("mockspace.toml"), config).unwrap();
    let env = Env::from_dir(&dir.path().join("mock")).unwrap();
    (dir, env)
}

#[test]
fn the_environment_gives_the_spaces_name_and_the_rule_with_where_written_the_default() {
    let (_d, env) = project("project_name = \"home\"\n");
    assert_eq!(env.space(), Some("home"));
    assert_eq!(env.plain_ids(), PlainIds::WhereWritten);
    let (_d, env) =
        project("project_name = \"home\"\n[registry.resolve]\nplain_id = \"where-read\"\n");
    assert_eq!(env.plain_ids(), PlainIds::WhereRead);
    assert!(
        Env::from_dir(&project("").0.path().join("mock"))
            .unwrap()
            .space()
            .is_none()
    );
}

#[test]
fn an_unknown_key_of_the_resolve_table_is_reported_and_its_known_key_is_not() {
    let text = "[registry.resolve]\nplain_id = \"where-written\"\nplain_ids = \"where-read\"\n";
    let found = crate::config_unknown_keys(text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("`plain_ids`"),
        "{}",
        found[0].message
    );
}

#[test]
fn the_check_reports_a_space_named_like_a_kind() {
    let config = "project_name = \"note\"\n[[registry.namespace]]\nkey = \"note\"\n";
    let (_d, env) = project(config);
    let (kinds, _) = Kinds::from_layers(&env.declarations());
    let reg = Registry::new(kinds).close();
    let found = crate::check(&env, &reg, &TextView::of(&reg), &[], Some(config));
    let kinds: Vec<&str> = found.findings.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&"space-named-like-a-kind"), "{kinds:?}");
    let (_d, env) = project("project_name = \"home\"\n[[registry.namespace]]\nkey = \"note\"\n");
    let found = crate::check(&env, &reg, &TextView::of(&reg), &[], None);
    assert!(
        found.findings.iter().all(|f| !f.kind.starts_with("space-")),
        "control: a fit name is no finding"
    );
}

#[test]
fn a_space_read_by_another_sees_only_its_own_rows_citing_a_row() {
    let reg = contract::world();
    let r = Resolver::new(&reg, Some("home"), PlainIds::default(), &[]);
    let Ok(Target::Citing(all)) = r.resolve(&contract::far(), "refsto(note::a)") else {
        panic!("refsto answers the rows citing a row");
    };
    assert!(
        all.iter().all(|c| c.row.id().origin() == &contract::far()),
        "{all:?}"
    );
    assert_eq!(
        all.len(),
        2,
        "x cites the far side's a by `see` and by `rel`"
    );
}
