//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A kind declared with a hyphen in its key is reached by every path as declared: a reference's
//! root, `pathof` and `refsto`, a field typed with the key, and the registry's own lookup. The
//! kinds table and every lookup fold the key the same way.

use mockspace_registry::{
    Env,
    Kinds,
    RegistryEnv,
    TextView,
    load_registry_for,
    resolve_all,
    resolve_data,
    validate,
    validate_row_references,
};

const CONFIG: &str = r#"
[ref.roots.notes]
path = "notes"

[[registry.namespace]]
key = "ikiuni-renderer"

[[registry.namespace.field]]
name = "n"
type = "string"

[[registry.namespace.field]]
name = "provenance"
type = "ref[]"

[[registry.namespace]]
key = "answer"

[[registry.namespace.field]]
name = "target"
type = "ikiuni-renderer"
"#;

const CITED: &str = "[notes/present#a-heading](../notes/present.md#a-heading)";

const ROWS: &str = "[[ikiuni-renderer]]\nid = \"a_row\"\nn = \"the n\"\nprovenance = [\"notes::present::a_heading\"]\n\n[[answer]]\nid = \"one\"\ntarget = \"a_row\"\n";

fn project() -> tempfile::TempDir {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = tmp.path().join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::create_dir_all(tmp.path().join("notes")).unwrap();
    std::fs::write(
        tmp.path().join("notes/present.md"),
        "# A heading\n\nSomething to cite.\n",
    )
    .unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    std::fs::write(mock.join("registry/rows.toml"), ROWS).unwrap();
    tmp
}

#[test]
fn a_field_typed_with_a_hyphenated_key_holds_its_rows() {
    let tmp = project();
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let (kinds, refused) = Kinds::from_layers(&env.declarations());
    assert!(refused.is_empty(), "the declarations are fit: {refused:?}");
    let reg = load_registry_for(&env).unwrap();
    assert!(validate(&reg).is_empty(), "{:?}", validate(&reg));
    assert_eq!(reg.rows().count(), 2);
    assert!(validate_row_references(&TextView::of(&reg), &kinds).is_empty());
}

#[test]
fn the_registry_gives_a_row_by_its_kind_as_declared() {
    let tmp = project();
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let reg = load_registry_for(&env).unwrap();
    assert!(
        reg.row("ikiuni_renderer", "a_row").is_some(),
        "the control: the folded kind"
    );
    assert!(
        reg.row("ikiuni-renderer", "a_row").is_some(),
        "the kind as declared"
    );
}

#[test]
fn a_reference_written_with_the_declared_root_resolves() {
    let tmp = project();
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let loaded = load_registry_for(&env).unwrap();
    let (view, _) = resolve_data(&loaded, env.roots(), env.repo_root(), env.docs_dir(), &env);
    let say = |text: &str| {
        resolve_all(
            text,
            &view,
            env.roots(),
            env.repo_root(),
            env.docs_dir(),
            &env,
        )
    };
    assert_eq!(
        say("{{ ikiuni_renderer::a_row::n }}"),
        "the n",
        "the control: the folded root"
    );
    assert_eq!(say("{{ ikiuni-renderer::a_row::n }}"), "the n");
    assert!(say("{{ pathof(ikiuni-renderer::a_row) }}").contains("rows.toml"));
    assert_eq!(say("{{ refsto(ikiuni-renderer::a_row) }}"), "one");
}

/// `sourcesof` through the declared root names what the row cites. The control is the folded root,
/// and the row cites a file that is there, so an empty answer is the lookup missing the row.
#[test]
fn sourcesof_through_the_declared_root_names_what_the_row_cites() {
    let tmp = project();
    let env = Env::from_dir(&tmp.path().join("mock")).unwrap();
    let loaded = load_registry_for(&env).unwrap();
    let (view, _) = resolve_data(&loaded, env.roots(), env.repo_root(), env.docs_dir(), &env);
    let say = |text: &str| {
        resolve_all(
            text,
            &view,
            env.roots(),
            env.repo_root(),
            env.docs_dir(),
            &env,
        )
    };
    assert_eq!(
        say("{{ sourcesof(ikiuni_renderer::a_row) }}"),
        CITED,
        "the control: the folded root"
    );
    assert_eq!(say("{{ sourcesof(ikiuni-renderer::a_row) }}"), CITED);
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;
