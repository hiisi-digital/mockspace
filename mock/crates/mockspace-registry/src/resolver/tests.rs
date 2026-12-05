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

/// A project whose config is `config`, with its mock directory.
fn project(config: &str) -> (tempfile::TempDir, Env) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::create_dir_all(dir.path().join("mock")).unwrap();
    fs::write(dir.path().join("mockspace.toml"), config).unwrap();
    let env = Env::from_dir(&dir.path().join("mock")).unwrap();
    (dir, env)
}

#[test]
fn the_environment_gives_the_spaces_name_and_none_where_the_config_names_none() {
    let (_d, home) = project("project_name = \"home\"\n");
    assert_eq!(home.space(), Some("home"));
    let (_d, unnamed) = project("");
    assert!(unnamed.space().is_none());
}

#[test]
fn refsto_of_a_space_or_a_field_answers_no_row() {
    let reg = contract::world();
    let r = home(&reg);
    for text in ["refsto(home)", "refsto(note::a::text)"] {
        assert!(
            matches!(r.resolve(&Origin::Own, text), Err(Miss::NotARow(_))),
            "`{text}` answered {:?}",
            r.resolve(&Origin::Own, text)
        );
    }
    assert!(
        matches!(
            r.resolve(&Origin::Own, "refsto(note::nobody)"),
            Err(Miss::NoRow(_))
        ),
        "control: an argument that answers nothing keeps its own miss"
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
    let reg = contract::gathered(&[
        (&Origin::Own, "home.toml", contract::HOME_ROWS),
        (
            &Origin::Own,
            "h.toml",
            "[[note]]\nid = \"h\"\nrel = [\"far-side::note::a\"]\n",
        ),
        (&contract::far(), "far/rows.toml", contract::FAR_ROWS),
    ]);
    let r = home(&reg);
    assert_eq!(
        citing_from(&r, &Origin::Own, "refsto(far-side::note::a)"),
        ["note::h::rel", "note::x::rel", "note::x::see"],
        "control: the space the registry is of sees every row citing it"
    );
    let Ok(Target::Citing(all)) = r.resolve(&contract::far(), "refsto(note::a)") else {
        panic!("refsto answers the rows citing a row");
    };
    assert!(
        all.iter().all(|c| c.row.id().origin() == &contract::far()),
        "the reading space's `h` leaks through: {all:?}"
    );
    assert_eq!(
        all.len(),
        2,
        "x cites the far side's a by `see` and by `rel`"
    );
}

/// The resolver of `reg`, the space it is of named `home`.
fn home(reg: &Registry<Closed>) -> Resolver<'_> {
    Resolver::new(reg, Some("home"), &[])
}

/// What `text`, written in `from`, answers as the rows citing a row: each as `kind::key::field`.
fn citing_from(r: &Resolver<'_>, from: &Origin, text: &str) -> Vec<String> {
    let Ok(Target::Citing(all)) = r.resolve(from, text) else {
        panic!("`{text}` answers the rows citing a row");
    };
    let mut each: Vec<String> = all
        .iter()
        .map(|c| format!("{}::{}", c.row.id().path(), c.field))
        .collect();
    each.sort();
    each
}

/// One row `a` citing `b` by `cite`, the field and its value as written.
fn one_edge(field: &str, value: &str) -> Registry<Closed> {
    let rows = format!("[[note]]\nid = \"a\"\n{field} = {value}\n\n[[note]]\nid = \"b\"\n");
    contract::gathered(&[(&Origin::Own, "rows.toml", &rows)])
}

#[test]
fn refsto_finds_an_edge_through_one_field_typed_as_a_kind_alone() {
    let reg = one_edge("one", "\"b\"");
    assert_eq!(citing_from(&home(&reg), &Origin::Own, "refsto(note::b)"), [
        "note::a::one"
    ]);
}

#[test]
fn refsto_finds_an_edge_through_one_ref_field_alone() {
    let reg = one_edge("cite", "\"note::b\"");
    assert_eq!(citing_from(&home(&reg), &Origin::Own, "refsto(note::b)"), [
        "note::a::cite"
    ]);
}

#[test]
fn refsto_finds_an_edge_through_one_whole_expression_alone() {
    let reg = one_edge("cite", "\"{{ note::b }}\"");
    assert_eq!(citing_from(&home(&reg), &Origin::Own, "refsto(note::b)"), [
        "note::a::cite"
    ]);
}

#[test]
fn a_cycle_names_its_row_its_field_and_the_fields_on_the_way_in_order() {
    let rows = "[[note]]\nid = \"loop\"\ntext = \"{{ note::loop::label }}\"\nlabel = \"{{ \
                note::loop::text }}\"\n";
    let reg = contract::gathered(&[(&Origin::Own, "rows.toml", rows)]);
    let r = home(&reg);
    let Err(why) = r.answer(reg.row("note", "loop").unwrap()) else {
        panic!("a field whose answer leads back to itself is refused");
    };
    let cycles: Vec<(&str, &str, Vec<&str>)> = why
        .iter()
        .filter_map(|w| {
            match w {
                Refusal::ExpressionCycle {
                    key,
                    field,
                    through,
                    ..
                } => {
                    Some((
                        key.as_str(),
                        field.as_str(),
                        through.iter().map(String::as_str).collect(),
                    ))
                },
                _ => None,
            }
        })
        .collect();
    assert_eq!(cycles, [
        ("loop", "label", vec![
            "note::loop::label",
            "note::loop::text",
            "note::loop::label"
        ]),
        ("loop", "text", vec![
            "note::loop::text",
            "note::loop::label",
            "note::loop::text"
        ]),
    ]);
}

/// Kinds as declared and as every name a reference reads folds them: a hyphen is an underscore, a
/// capital its lower case, and a name that starts with a digit takes a leading letter.
const FOLDED: [(&str, &str); 5] = [
    ("hyphen-kind", "hyphen_kind"),
    ("CapKind", "capkind"),
    ("Mixed-Cap-kind", "mixed_cap_kind"),
    ("3d-asset", "t3d_asset"),
    ("plain", "plain"),
];

#[test]
fn every_rows_path_is_the_standards_read_of_its_kind_and_key() {
    let declared: String = FOLDED
        .iter()
        .map(|(kind, _)| format!("[[registry.namespace]]\nkey = \"{kind}\"\n"))
        .collect();
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  &declared,
    }]);
    assert!(
        refused.is_empty(),
        "control: the kinds are fit: {refused:?}"
    );
    let keys = ["a", "b::c", "d::e::f", "g_h::i_j"];
    let mut reg = Registry::new(kinds);
    let mut rows = 0;
    for (kind, _) in FOLDED {
        let text: String = keys
            .iter()
            .map(|key| format!("[[{kind}]]\nid = \"{key}\"\n"))
            .collect();
        reg.gather(
            &Origin::Own,
            &Table,
            &format!("{kind}.toml"),
            text.as_bytes(),
        );
        rows += keys.len();
    }
    let reg = reg.close();
    assert_eq!(reg.rows().count(), rows, "control: every row was read");
    let mut held: Vec<&str> = reg.rows().map(|r| r.id().kind()).collect();
    held.sort_unstable();
    held.dedup();
    let mut want: Vec<&str> = FOLDED.iter().map(|(_, folded)| *folded).collect();
    want.sort_unstable();
    assert_eq!(held, want, "the kinds held are the declared ones, folded");
    for row in reg.rows() {
        let (kind, key) = (row.id().kind(), row.id().key());
        let path = row.id().path();
        let standard = IdPath::parse(&format!("{kind}::{key}")).unwrap();
        assert_eq!(path, standard, "`{kind}::{key}`");
        assert_eq!(path.names()[0], kind, "the first name of `{kind}::{key}`");
        assert_eq!(
            path.names().len(),
            1 + key.split("::").count(),
            "`{kind}::{key}`"
        );
    }
}

#[test]
fn the_refusals_of_an_answer_are_no_finding_kinds() {
    for kind in ["answer-of-wrong-type", "unresolved-expression", "expression-cycle"] {
        assert!(
            !crate::FINDING_KINDS.contains(&kind),
            "`{kind}` is listed as a finding and nothing reports it"
        );
    }
}

#[test]
fn a_resolve_table_under_registry_is_an_unknown_key() {
    let found = crate::config_unknown_keys("[registry.resolve]\nplain_id = \"where-written\"\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("`resolve`"),
        "{}",
        found[0].message
    );
}

/// The kinds of what the check finds in `reg` under the config `config`.
fn checked(config: &str, files: &[(&Origin, &str, &str)]) -> Vec<&'static str> {
    let (_d, env) = project(config);
    let (kinds, _) = Kinds::from_layers(&env.declarations());
    let mut reg = Registry::new(kinds);
    for (origin, path, text) in files {
        reg.gather(origin, &Table, path, text.as_bytes());
    }
    let reg = reg.close();
    crate::check(&env, &reg, &TextView::of(&reg), &[], None)
        .findings
        .iter()
        .map(|f| f.kind)
        .collect()
}

const NOTE: &str = "[[registry.namespace]]\nkey = \"note\"\n";

#[test]
fn the_check_reports_a_space_with_no_name() {
    assert!(checked(NOTE, &[]).contains(&"unnamed-space"));
    let named = format!("project_name = \"home\"\n{NOTE}");
    assert!(
        !checked(&named, &[]).contains(&"unnamed-space"),
        "control: a named space is no finding"
    );
}

#[test]
fn the_check_reports_a_space_named_like_a_root() {
    let config = format!("project_name = \"mock\"\n{NOTE}");
    assert!(checked(&config, &[]).contains(&"space-named-like-a-root"));
}

#[test]
fn the_check_reports_two_spaces_under_one_name() {
    let config = format!("project_name = \"home\"\n{NOTE}");
    let row = "[[note]]\nid = \"a\"\n";
    let (one, two) = (
        Origin::Named("twin".to_string()),
        Origin::Named("Twin".to_string()),
    );
    let found = checked(&config, &[(&one, "a.toml", row), (&two, "b.toml", row)]);
    assert!(found.contains(&"space-named-twice"), "{found:?}");
    let alone = checked(&config, &[(&one, "a.toml", row)]);
    assert!(!alone.contains(&"space-named-twice"), "control: {alone:?}");
}
