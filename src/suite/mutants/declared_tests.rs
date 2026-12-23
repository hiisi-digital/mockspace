//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::PathBuf;

use super::*;
use crate::suite::graph::Package;

fn plain(name: &str) -> Mutant {
    Mutant {
        name:  name.to_string(),
        value: None,
    }
}

fn valued(name: &str, value: &str) -> Mutant {
    Mutant {
        name:  name.to_string(),
        value: Some(value.to_string()),
    }
}

#[test]
fn a_cfg_is_a_mutant_by_a_word_of_its_name() {
    for (entry, held) in [
        ("cfg(mutant)", vec![plain("mutant")]),
        ("cfg(crate_mutant_sum)", vec![plain("crate_mutant_sum")]),
        ("cfg(mutant_a, loom, mutant_b)", vec![
            plain("mutant_a"),
            plain("mutant_b"),
        ]),
        // The controls: a name that only holds the letters, and cfgs that are none.
        ("cfg(mutants_left)", vec![]),
        ("cfg(commutant)", vec![]),
        ("cfg(loom)", vec![]),
        ("cfg(docsrs, values(\"mutant\"))", vec![]),
        ("cfg(any())", vec![]),
        ("cfg(r#mutant_a)", vec![plain("mutant_a")]),
        // What cannot be read is no matter where nothing of it is a mutant.
        ("cfg(other, values(\"a\\x41\"))", vec![]),
        ("cfg(other", vec![]),
    ] {
        assert_eq!(in_check_cfg(entry), Ok(held), "{entry}");
    }
}

#[test]
fn each_value_of_a_declaration_is_a_mutant() {
    assert_eq!(
        in_check_cfg("cfg(crate_mutant, values(\"sum\", \"bound\"))"),
        Ok(vec![
            valued("crate_mutant", "sum"),
            valued("crate_mutant", "bound")
        ])
    );
    assert_eq!(
        in_check_cfg("cfg(a_mutant, values(none(), \"x\"))"),
        Ok(vec![plain("a_mutant"), valued("a_mutant", "x")])
    );
    assert_eq!(
        in_check_cfg("cfg(a_mutant, b_mutant, values(\"x\"), values(\"y\"))"),
        Ok(vec![
            valued("a_mutant", "x"),
            valued("a_mutant", "y"),
            valued("b_mutant", "x"),
            valued("b_mutant", "y"),
        ])
    );
    // written with an escape, a value is what the escape stands for, there and back
    let read = in_check_cfg("cfg(a_mutant, values(\"a\\\"b\"))").unwrap();
    assert_eq!(read, vec![valued("a_mutant", "a\"b")]);
    assert_eq!(read[0].to_string(), "a_mutant=\"a\\\"b\"");
    // a value it can be given is none that is given
    for entry in ["cfg(a_mutant, values(any()))", "cfg(a_mutant, values())"] {
        let e = in_check_cfg(entry).unwrap_err();
        assert!(e.contains(entry) && e.contains("no value"), "{e}");
    }
    assert_eq!(in_check_cfg("cfg(loom, values(any()))"), Ok(vec![]));
}

#[test]
fn an_entry_that_cannot_be_read_is_an_error_that_names_it() {
    for entry in ["cfg(a_mutant", "a_mutant", "not(a_mutant)", "cfg(a_mutant, values(\"a\\x41\"))"]
    {
        let e = in_check_cfg(entry).expect_err(entry);
        assert!(e.contains(entry), "{e}");
    }
}

#[test]
fn a_mutant_is_written_as_the_compiler_takes_it() {
    assert_eq!(plain("mutant_a").to_string(), "mutant_a");
    assert_eq!(valued("mutant", "a").to_string(), "mutant=\"a\"");
}

#[test]
fn no_two_mutants_share_a_directory() {
    let all = [
        plain("mutant"),
        plain("mutant_a"),
        plain("mutant_A"),
        valued("mutant", "a"),
        valued("mutant", ""),
        valued("mutant", "a b"),
        valued("mutant", "a_b"),
        valued("mutant", "a/b"),
        valued("mutant", "a%2fb"),
    ];
    let names: std::collections::BTreeSet<String> = all.iter().map(Mutant::directory).collect();
    assert_eq!(names.len(), all.len(), "{names:?}");
    assert!(names.iter().all(|n| !n.contains('/')), "{names:?}");
    // nor where the file system reads two cases of a letter as one
    assert!(names.iter().all(|n| *n == n.to_lowercase()), "{names:?}");
}

/// A workspace of members, each with its manifest's end and its library.
fn workspace(shared: &str, members: &[(&str, &str, &str)]) -> (tempfile::TempDir, Graph, PathBuf) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let manifest = tmp.path().join("Cargo.toml");
    std::fs::write(&manifest, format!("[workspace]\n{shared}")).unwrap();
    let mut graph = Graph::default();
    for (name, lints, lib) in members {
        let dir = tmp.path().join(name);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n{lints}"),
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.rs"), lib).unwrap();
        graph.members.push(name.to_string());
        graph.packages.insert(name.to_string(), Package {
            name: name.to_string(),
            dir,
            deps: Vec::new(),
        });
    }
    (tmp, graph, manifest)
}

fn own(list: &str) -> String {
    format!("[lints.rust]\nunexpected_cfgs = {{ level = \"warn\", check-cfg = [{list}] }}\n")
}

fn asked(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn a_members_own_list_is_read_for_the_members_asked_about() {
    let (_tmp, graph, manifest) = workspace("", &[
        ("a", &own("'cfg(mutant_x)', 'cfg(loom)'"), ""),
        ("b", &own("'cfg(mutant_y)'"), ""),
        ("c", "", "#[cfg(mutant_z)] fn f() {}"),
    ]);
    let all = read(&graph, &asked(&["a", "b", "c"]), &manifest).unwrap();
    assert_eq!(all.of.len(), 2, "{all:?}");
    assert_eq!(all.of["a"], vec![plain("mutant_x")]);
    assert_eq!(all.of["b"], vec![plain("mutant_y")]);
    assert_eq!(all.count(), 2);
    let one = read(&graph, &asked(&["b"]), &manifest).unwrap();
    assert_eq!(one.of.keys().collect::<Vec<_>>(), ["b"]);
}

#[test]
fn a_mutant_of_the_workspace_belongs_to_each_member_that_takes_its_lints_and_names_it() {
    let shared = own("'cfg(mutant, values(\"x\"))', 'cfg(other_mutant)', 'cfg(lost_mutant)'")
        .replace("[lints.rust]", "[workspace.lints.rust]");
    let takes = "[lints]\nworkspace = true\n";
    let (_tmp, graph, manifest) = workspace(&shared, &[
        ("a", takes, "#[cfg(mutant = \"x\")] fn f() {}"),
        ("b", takes, "#[cfg(other_mutant)] fn f() {}"),
        ("c", takes, "fn mutants() {}"),
        ("d", "", "#[cfg(mutant = \"x\")] fn f() {}"),
    ]);
    let all = read(&graph, &asked(&["a", "b", "c", "d"]), &manifest).unwrap();
    assert_eq!(all.of.len(), 2, "{all:?}");
    assert_eq!(all.of["a"], vec![valued("mutant", "x")]);
    assert_eq!(all.of["b"], vec![plain("other_mutant")]);
    assert_eq!(all.nobody, vec![plain("lost_mutant")]);
    assert_eq!(all.count(), 3);
    // Which one no member names is told where every member is asked about.
    let one = read(&graph, &asked(&["a"]), &manifest).unwrap();
    assert_eq!(one.of.keys().collect::<Vec<_>>(), ["a"]);
    assert_eq!(one.nobody, vec![]);
    assert_eq!(
        read(&graph, &asked(&["d"]), &manifest),
        Ok(Declared::default())
    );
}

/// The package at the root of a workspace has the others below it.
#[test]
fn a_member_does_not_take_the_mutants_of_a_package_below_it() {
    let shared = own("'cfg(upper_mutant)', 'cfg(lower_mutant)'")
        .replace("[lints.rust]", "[workspace.lints.rust]");
    let takes = "[lints]\nworkspace = true\n";
    let (_tmp, graph, manifest) = workspace(&shared, &[
        ("a", takes, "#[cfg(upper_mutant)] fn f() {}"),
        ("a/b", takes, "#[cfg(lower_mutant)] fn f() {}"),
    ]);
    let all = read(&graph, &asked(&["a", "a/b"]), &manifest).unwrap();
    assert_eq!(all.of["a"], vec![plain("upper_mutant")]);
    assert_eq!(all.of["a/b"], vec![plain("lower_mutant")]);
}

/// What is wrong in the list of a member that is not asked about is for a run that asks.
#[test]
fn an_unread_entry_stops_only_a_run_that_asks_about_its_member() {
    let (_tmp, graph, manifest) = workspace("", &[
        ("a", &own("'cfg(mutant_x)'"), ""),
        ("b", &own("'cfg(mutant_y'"), ""),
    ]);
    assert_eq!(read(&graph, &asked(&["a"]), &manifest).unwrap().count(), 1);
    let e = read(&graph, &asked(&["a", "b"]), &manifest).unwrap_err();
    assert!(e.contains("cfg(mutant_y"), "{e}");
}

#[test]
fn a_manifest_that_does_not_parse_is_an_error_that_names_it() {
    let (tmp, graph, manifest) = workspace("", &[("a", "[lints", "")]);
    let e = read(&graph, &asked(&["a"]), &manifest).unwrap_err();
    assert!(
        e.contains(&tmp.path().join("a/Cargo.toml").display().to_string()),
        "{e}"
    );
}
