//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every load of a registry a process makes is counted once, whichever public function made it,
//! so a caller that means to load once can be held to it. One test in its own process, so the
//! count is this test's alone.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use mockspace_registry::{
    Env,
    Kinds,
    RegistryStores,
    load_registry_for,
    load_registry_for_expr_from,
    load_registry_from,
    load_registry_in_dir,
    load_registry_kept,
    loads,
};

#[test]
fn every_load_through_any_function_is_counted_once() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let mock = d.path().join("mock");
    std::fs::create_dir_all(mock.join("registry")).unwrap();
    std::fs::write(
        mock.join("mockspace.toml"),
        "project_name = \"counted\"\n\n[[registry.namespace]]\nkey = \"k0\"\ntitle = \"Zero\"\n\n[[registry.namespace.field]]\nname = \"follows\"\ntype = \"k1\"\n\n[[registry.namespace]]\nkey = \"k1\"\ntitle = \"One\"\n",
    )
    .unwrap();
    std::fs::write(
        mock.join("registry/a.toml"),
        "[[k0]]\nid = \"a\"\nfollows = \"b\"\n",
    )
    .unwrap();
    std::fs::write(mock.join("registry/b.toml"), "[[k1]]\nid = \"b\"\n").unwrap();
    let env = Env::from_dir(&mock).unwrap();
    let kinds = Kinds::from_layers(&mockspace_registry::RegistryEnv::declarations(&env)).0;
    let stores = RegistryStores::directory(&mock);
    assert_eq!(loads(), 0);
    load_registry_from(&stores, &kinds, None).unwrap();
    assert_eq!(loads(), 1, "load_registry_from");
    load_registry_in_dir(&mock, &kinds).unwrap();
    assert_eq!(loads(), 2, "load_registry_in_dir");
    load_registry_for(&env).unwrap();
    assert_eq!(loads(), 3, "load_registry_for");
    load_registry_kept(&stores, &kinds, None, None).unwrap();
    assert_eq!(loads(), 4, "load_registry_kept");
    // a query that runs to a fixed point over two rounds is one load
    let reg = load_registry_for_expr_from(&stores, &kinds, "k0", None).unwrap();
    assert_eq!(loads(), 5, "load_registry_for_expr_from");
    assert_eq!(mockspace_registry::TextView::of(&reg).len(), 2);
}
