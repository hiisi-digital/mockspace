//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A registry opened, read, checked and queried by a tool that has this crate and no engine.
//!
//! Only the public surface is in reach here, so what these tests do is what such a tool can do.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::path::Path;

use mockspace_registry::{
    Env,
    Kinds,
    References,
    RegistryEnv,
    Resolver,
    TextView,
    load_registry_for,
    row_reference_shapes,
    validate,
    validate_row_references,
};

/// A config as an engine project writes it: keys of the engine's own around the registry's.
const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"
mockspace_branch = "dev"

[lints]
"no-bare-pub" = "error"

[[registry.namespace]]
key = "ticket"
title = "Tickets"

[[registry.namespace.field]]
name = "title"
type = "string"
required = true

[[registry.namespace.field]]
name = "needs"
type = "ticket[]"

[ref.roots.notes]
path = "notes"
frozen = true
"#;

fn project(config: &str, rows: &str) -> tempfile::TempDir {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = tmp.path().join("mock");
    std::fs::create_dir_all(mock.join("registry/ticket")).unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), config).unwrap();
    std::fs::write(mock.join("registry/ticket/open.toml"), rows).unwrap();
    tmp
}

fn kinds(env: &Env) -> Kinds {
    Kinds::from_layers(&env.declarations()).0
}

fn findings(env: &Env) -> Vec<&'static str> {
    let reg = load_registry_for(env).unwrap();
    let view = TextView::of(&reg);
    let resolver = Resolver::for_env(&reg, env);
    validate(&reg)
        .into_iter()
        .chain(row_reference_shapes(&view, &kinds(env)))
        .chain(
            References::new(&resolver, &view, env.roots())
                .in_rows(&kinds(env), &|file: &std::path::Path| {
                    std::fs::read_to_string(file).ok()
                }),
        )
        .map(|f| f.kind)
        .collect()
}

#[test]
fn the_declaration_is_read_from_the_config_and_the_engines_keys_are_passed_over() {
    let tmp = project(CONFIG, "");
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    assert_eq!(env.repo_root, tmp.path());
    assert!(kinds(&env).get("ticket").is_some(), "the declared kind");
    assert!(
        kinds(&env).get("vocab").is_some(),
        "the shipped kinds come with it"
    );
    assert_eq!(env.roots.get("notes").map(String::as_str), Some("notes"));
    assert!(env.frozen_roots.contains("notes"));
    // a config at the repository root is read where the mock directory has none
    std::fs::rename(
        tmp.path().join("mock/mockspace.toml"),
        tmp.path().join("mockspace.toml"),
    )
    .unwrap();
    let moved = Env::from_dir(&tmp.path().join("mock")).unwrap();
    assert!(kinds(&moved).get("ticket").is_some());
}

#[test]
fn a_config_that_does_not_parse_is_an_error_and_an_absent_one_declares_nothing() {
    let tmp = project("[[registry.namespace]\nkey = ", "");
    let why = Env::from_dir(&tmp.path().join("mock")).unwrap_err();
    assert!(why.contains("does not parse"), "{why}");
    std::fs::remove_file(tmp.path().join("mock/mockspace.toml")).unwrap();
    let none = Env::from_dir(&tmp.path().join("mock")).unwrap();
    assert!(kinds(&none).get("ticket").is_none());
}

#[test]
fn rows_are_loaded_and_checked_and_a_reference_to_no_row_is_found() {
    let good = "[[ticket]]\nid = \"one\"\ntitle = \"first\"\n\n[[ticket]]\nid = \"two\"\ntitle = \"second\"\nneeds = [\"one\"]\n";
    let tmp = project(CONFIG, good);
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    assert_eq!(TextView::of(&reg).ids().collect::<Vec<_>>(), [
        "ticket::one",
        "ticket::two"
    ]);
    assert_eq!(
        findings(&env),
        Vec::<&str>::new(),
        "the control: a registry in order has no finding"
    );

    let dangling = good.replace("needs = [\"one\"]", "needs = [\"gone\"]");
    std::fs::write(tmp.path().join("mock/registry/ticket/open.toml"), dangling).unwrap();
    assert_eq!(findings(&env), ["unresolved-reference"]);
}

/// A reader outside the engine that holds the rows as text and asks `validate_row_references` gets
/// the finding it got before the references of the rows were read through the resolver: on the
/// row's first line, in the same words, for a key of a field typed as a kind naming no row. A
/// reader that puts the finding on its row by the row's place keeps finding it.
#[test]
fn a_reader_outside_the_engine_keeps_the_finding_of_a_row_naming_no_row() {
    let good = "[[ticket]]\nid = \"one\"\ntitle = \"first\"\n\n[[ticket]]\nid = \"two\"\ntitle = \"second\"\nneeds = [\"one\"]\n";
    let tmp = project(CONFIG, good);
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let rows = |env: &Env| {
        let reg = load_registry_for(env).unwrap();
        validate_row_references(&TextView::of(&reg), &kinds(env))
    };
    assert!(rows(&env).is_empty(), "the control: {:?}", rows(&env));
    let dangling = good.replace("needs = [\"one\"]", "needs = [\"gone\"]");
    std::fs::write(tmp.path().join("mock/registry/ticket/open.toml"), dangling).unwrap();
    let found = rows(&env);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, "unresolved-reference");
    assert_eq!(
        found[0].message,
        "ticket::two: field `needs` references `ticket::gone`, which no row declares. Did you mean `one`?"
    );
    assert_eq!(
        found[0].source.as_deref(),
        Some(tmp.path().join("mock/registry/ticket/open.toml").as_path())
    );
    assert_eq!(found[0].line, Some(5), "the row's first line");
    // The shape alone, which the engine asks, says nothing of a row that is not there.
    let reg = load_registry_for(&env).unwrap();
    assert!(row_reference_shapes(&TextView::of(&reg), &kinds(&env)).is_empty());
}

#[test]
fn an_expression_is_answered_as_a_document_would_have_it() {
    let tmp = project(CONFIG, "[[ticket]]\nid = \"one\"\ntitle = \"first\"\n");
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    let text = "see {{ticket::one::title}} and {{ticket::none::title}}";
    let (pages, _) = mockspace_registry::resolve_data(
        &reg,
        env.roots(),
        env.repo_root(),
        Path::new("/nonexistent"),
        &env,
    );
    let out = mockspace_registry::resolve_all(
        text,
        &pages,
        env.roots(),
        env.repo_root(),
        Path::new("/nonexistent"),
        &env,
    );
    assert!(out.contains("see first"), "{out}");
    assert!(
        out.contains("ticket::none"),
        "a reference to no row is left to be reported: {out}"
    );
}

#[test]
fn one_call_holds_a_registry_to_everything_and_says_what_blocks() {
    let good = "[[ticket]]\nid = \"one\"\ntitle = \"first\"\n\n[[ticket]]\nid = \"two\"\ntitle = \"second\"\nneeds = [\"one\"]\n";
    let tmp = project(CONFIG, good);
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    let checked = mockspace_registry::check(&env, &reg, &TextView::of(&reg), &[], Some(CONFIG));
    assert!(
        checked.findings.is_empty(),
        "the control: a registry in order has no finding"
    );
    assert!(
        checked.inert_keys.is_empty(),
        "the engine's keys at the root are not this crate's to report"
    );

    // a row citing no row, a cycle the caller found, and a key nothing reads, each where it belongs
    let dangling = good.replace("needs = [\"one\"]", "needs = [\"gone\"]");
    std::fs::write(tmp.path().join("mock/registry/ticket/open.toml"), dangling).unwrap();
    let reg = load_registry_for(&env).unwrap();
    let cycle = mockspace_registry::RegistryFinding {
        kind:    "reference-cycle",
        message: "a cycle".into(),
        source:  None,
        line:    None,
    };
    let misspelt = format!("{CONFIG}\n[[registry.namspace]]\nkey = \"lost\"\n");
    let checked =
        mockspace_registry::check(&env, &reg, &TextView::of(&reg), &[cycle], Some(&misspelt));
    let kinds: Vec<_> = checked.findings.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, ["reference-cycle", "unresolved-reference"]);
    assert!(
        checked.blocking().count() >= 2,
        "both are among what blocks"
    );
    assert_eq!(checked.inert_keys.len(), 1);
    assert!(
        checked.inert_keys[0]
            .message
            .contains("[registry] declares `namspace`"),
        "{}",
        checked.inert_keys[0].message
    );
}

#[test]
fn a_row_the_reader_refuses_is_a_finding_that_blocks_without_any_validator() {
    // the control is the registry in order above; here a value of the wrong type is refused by the
    // reader itself, with nothing installed
    let tmp = project(CONFIG, "[[ticket]]\nid = \"one\"\ntitle = 3\n");
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    let checked = mockspace_registry::check(&env, &reg, &TextView::of(&reg), &[], None);
    let kinds: Vec<_> = checked.blocking().map(|f| f.kind).collect();
    assert_eq!(kinds, ["wrong-type"]);
}

#[test]
fn the_merge_driver_is_named_and_wired_the_same_by_every_tool() {
    use mockspace_registry::merge::{DRIVER, attributes_line};
    let root = Path::new("/repo");
    assert_eq!(
        attributes_line(root, &root.join("mock dir/registry")).as_deref(),
        Some(format!("/mock\\ dir/registry/**/*.toml merge={DRIVER}").as_str()),
        "at any depth, the path escaped as a pattern"
    );
    assert_eq!(
        attributes_line(root, Path::new("/elsewhere/registry")),
        None,
        "outside the repository"
    );
    assert_eq!(
        attributes_line(root, root),
        None,
        "the root itself is no registry directory"
    );
}

/// Every finding about a file points at the file and the line: a file that does not parse at the
/// line its read stopped on, a row refused for a field and a row that refers to no row at the line
/// of the row, and one id in two files at the line of each copy.
#[test]
fn every_finding_about_a_file_points_at_its_line() {
    // a value over lines before a row, and a comment block above one
    let rows = "[[ticket]]\nid = \"one\"\ntitle = \"\"\"\nfirst,\nover lines\"\"\"\n\n# a \
                comment\n# over two lines\n[[ticket]]\nid = \"two\"\ntitle = \
                \"second\"\nneeds = [\"gone\"]\n\n[[ticket]]\nid = \"three\"\ntitle = 3\n";
    let tmp = project(CONFIG, rows);
    let dir = tmp.path().join("mock/registry/ticket");
    std::fs::write(
        dir.join("bad.toml"),
        "[[ticket]]\nid = \"four\"\ntitle = \"x\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("crlf.toml"),
        "[[ticket]]\r\nid = \"five\"\r\ntitle = \"x\"\r\n\r\n[[ticket]]\r\nid = \"six\"\r\ntitle = 6\r\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("again.toml"),
        "\n[[ticket]]\nid = \"one\"\ntitle = \"again\"\n",
    )
    .unwrap();
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    let checked = mockspace_registry::check(&env, &reg, &TextView::of(&reg), &[], None);
    let mut at: Vec<(&str, String, u32)> = checked
        .findings
        .iter()
        .map(|f| {
            let file = f
                .source
                .as_deref()
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| panic!("`{}` names no file", f.kind));
            let line = f
                .line
                .unwrap_or_else(|| panic!("`{}` names no line", f.kind));
            (f.kind, file, line)
        })
        .collect();
    at.sort();
    assert_eq!(at, [
        ("duplicate-id", "again.toml".to_string(), 2),
        ("unreadable-source", "bad.toml".to_string(), 3),
        ("unresolved-reference", "open.toml".to_string(), 12),
        ("wrong-type", "crlf.toml".to_string(), 5),
        ("wrong-type", "open.toml".to_string(), 14),
    ]);
    // the place stands in `source` and `line`, never again in the message
    for f in &checked.findings {
        let file = f.source.as_deref().unwrap().display().to_string();
        assert!(!f.message.contains(&file), "{}: {}", f.kind, f.message);
    }
    // the finding points at the first copy read, and its message names the other copy
    let dup = checked
        .findings
        .iter()
        .find(|f| f.kind == "duplicate-id")
        .unwrap();
    assert!(dup.message.contains("open.toml:1"), "{}", dup.message);
}
