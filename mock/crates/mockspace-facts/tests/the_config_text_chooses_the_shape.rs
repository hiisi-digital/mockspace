//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The text of a config says which shape the tree is: a `registry` table is the declared shape and
//! its absence is the other, and a text that holds the keys of both is refused by name, so no
//! setting says a tree is read the wrong way.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use mockspace_facts::Described;

fn refused(text: &str) -> String {
    match Described::from_text(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn a_text_with_no_registry_table_is_the_first_shape_and_the_empty_text_too() {
    assert!(matches!(Described::from_text(""), Ok(Described::Today(_))));
    assert!(matches!(
        Described::from_text("reference_fields = [\"a\"]\n[[source]]\nunder = \"x\"\n"),
        Ok(Described::Today(_))
    ));
}

#[test]
fn a_text_with_a_registry_table_is_the_declared_shape() {
    assert!(matches!(
        Described::from_text("space = \"here\"\n[registry]\ndir = \"r\"\n"),
        Ok(Described::Declared(_))
    ));
}

#[test]
fn a_declared_text_with_a_key_of_the_first_shape_is_refused_naming_it() {
    for key in [
        "identity_fields = [\"id\"]",
        "reference_fields = [\"a\"]",
        "reference_markers = [\"for: \"]",
        "[[source]]\nunder = \"x\"",
    ] {
        let name = key
            .split(['=', '\n'])
            .next()
            .unwrap()
            .trim()
            .trim_matches(['[', ']']);
        let text = if key.starts_with('[') {
            format!("space = \"here\"\n[registry]\n{key}\n")
        } else {
            format!("space = \"here\"\n{key}\n[registry]\n")
        };
        let why = refused(&text);
        assert!(
            why.contains(name) && why.contains("registry"),
            "{key}: {why}"
        );
    }
}

#[test]
fn a_declared_text_without_a_space_is_refused() {
    assert!(refused("[registry]\n").contains("space"));
}

#[test]
fn a_declared_text_with_a_key_it_does_not_know_is_refused_by_name() {
    assert!(refused("space = \"here\"\nno_such = 1\n[registry]\n").contains("no_such"));
    assert!(refused("space = \"here\"\n[registry]\nno_such = 1\n").contains("registry.no_such"));
}

#[test]
fn the_registry_key_holds_a_table_and_its_directory_stays_inside_the_root() {
    assert!(refused("space = \"here\"\nregistry = 1\n").contains("registry"));
    assert!(refused("space = \"here\"\n[registry]\ndir = \"/abs\"\n").contains("absolute"));
    assert!(refused("space = \"here\"\n[registry]\ndir = \"../up\"\n").contains("steps out"));
}

#[test]
fn the_keys_both_shapes_have_are_read_alike() {
    for text in ["inline_max = 0", "stamp_forms = 3", "[[root]]\nname = \"x\""] {
        let first = refused(text);
        let declared = refused(&format!("space = \"here\"\nregistry = {{}}\n{text}\n"));
        assert_eq!(first, declared, "{text}");
    }
}

#[test]
fn a_registry_namespace_that_is_no_array_of_tables_is_refused_naming_the_key() {
    for text in [
        "space = \"here\"\n[registry]\nnamespace = \"tenet\"\n",
        "space = \"here\"\n[registry]\nnamespace = 3\n",
        "space = \"here\"\n[registry]\nnamespace = true\n",
    ] {
        let why = refused(text);
        assert!(why.contains("registry.namespace"), "{text}: {why}");
        assert!(why.contains("an array of tables"), "{text}: {why}");
    }
}

#[test]
fn a_registry_dir_that_is_no_string_is_refused_naming_the_key() {
    for text in [
        "space = \"here\"\n[registry]\ndir = 3\n",
        "space = \"here\"\n[registry]\ndir = [\"registry\"]\n",
        "space = \"here\"\n[registry]\ndir = true\n",
    ] {
        let why = refused(text);
        assert!(why.contains("registry.dir"), "{text}: {why}");
        assert!(why.contains("a string"), "{text}: {why}");
    }
}
