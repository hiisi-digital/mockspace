//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A fixture registry renders as it rendered before its rows were typed.
//!
//! Every renderer reads text, and the reader of rows hands it text through one projection, so
//! nothing a document shows moves when the rows are typed. The fixture holds what a renderer
//! reads: a grouped kind, a kind whose bare reference renders a value, a field holding rows of
//! another kind, a list, a row link in a `ref[]` field, an internal field, a reference inside a
//! row's field that resolving the data puts in, and the shipped `vocab`. What it rendered before
//! the switch is `fixtures/renders_as_before.txt`, written by the loader of text rows.

use mockspace_registry::{
    Env,
    Kinds,
    RegistryEnv,
    load_registry_for,
    render_table,
    resolve_all,
    resolve_data,
};

const CONFIG: &str = r#"
[[registry.namespace]]
key = "constant"
title = "Constants"
value_field = "value"

[[registry.namespace.field]]
name = "value"
type = "string"
required = true

[[registry.namespace]]
key = "subject"
title = "Subjects"

[[registry.namespace.field]]
name = "what"
type = "string"

[[registry.namespace]]
key = "law"
title = "Laws"
group_by = "domain"

[[registry.namespace.field]]
name = "statement"
type = "string"
required = true

[[registry.namespace.field]]
name = "domain"
type = "string"

[[registry.namespace.field]]
name = "subjects"
type = "subject[]"

[[registry.namespace.field]]
name = "crates"
type = "string[]"

[[registry.namespace.field]]
name = "related"
type = "ref[]"

[[registry.namespace.field]]
name = "note"
type = "string"
visibility = "internal"
"#;

const ROWS: &str = r#"
[[constant]]
id = "froxel"
value = "32 km"

[[subject]]
id = "time"
what = "when things happen"

[[subject]]
id = "sky"
what = "what hangs above"

[[law]]
id = "keys"
statement = "a key reaches {{ constant::froxel }} out"
domain = "identity"
subjects = ["time", "sky"]
crates = ["store", "bake"]
related = ["subject::time"]
note = "for the project only"

[[law]]
id = "order"
statement = "the order of files changes nothing"
domain = "files"
subjects = ["sky"]

[[law]]
id = "loose"
statement = "no group of its own"

[[vocab]]
id = "xpbd"
name = "XPBD"
what = "constraint projection"
kind = "method"
"#;

const EXPRS: &[&str] = &[
    "{{ law::keys::statement }}",
    "{{ law::keys::subjects }}",
    "{{ law::keys::crates }}",
    "{{ constant::froxel }}",
    "{{ refsto(subject::sky) }}",
    "{{ law.where(domain=files).count() }}",
    "{{ vocab::xpbd::what }}",
    "{{ law::keys::note }}",
];

fn rendered() -> String {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = tmp.path().join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();
    std::fs::write(mock.join("mockspace.toml"), CONFIG).unwrap();
    std::fs::write(mock.join("registry/rows.toml"), ROWS).unwrap();
    let env = Env::from_dir(&mock).unwrap();
    let (kinds, refused) = Kinds::from_layers(&env.declarations());
    assert!(
        refused.is_empty(),
        "control: the fixture's declarations are fit: {refused:?}"
    );
    let loaded = load_registry_for(&env).unwrap();
    let (view, cycles) = resolve_data(&loaded, env.roots(), env.repo_root(), env.docs_dir(), &env);
    assert!(cycles.is_empty(), "{cycles:?}");
    let mut out = String::new();
    for kind in kinds.iter() {
        out.push_str(&format!(
            "## {}\n\n{}\n",
            kind.name,
            render_table(&kinds, kind, &view, &env)
        ));
    }
    for e in EXPRS {
        let answer = resolve_all(
            e,
            &kinds,
            &view,
            env.roots(),
            env.repo_root(),
            env.docs_dir(),
            &env,
        );
        out.push_str(&format!("{e} => {answer}\n"));
    }
    out
}

#[test]
fn a_fixture_registry_renders_as_it_did_before_its_rows_were_typed() {
    let want = include_str!("fixtures/renders_as_before.txt");
    let got = rendered();
    if got != want {
        let at = std::env::temp_dir().join("renders_as_before.actual.txt");
        std::fs::write(&at, &got).unwrap();
        panic!(
            "the fixture renders otherwise than before; what it renders now is in {}",
            at.display()
        );
    }
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;
