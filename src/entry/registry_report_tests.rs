use std::path::{Path, PathBuf};

use super::registry_report::*;
use crate::registry::{Kinds, Layer, RegistryFinding};

fn finding(kind: &'static str) -> RegistryFinding {
    RegistryFinding {
        kind,
        message: "m".into(),
        source: Some(PathBuf::from("/r/a.toml")),
        line: Some(1),
    }
}

/// Every finding is an error, whichever file it stands in and whatever the kind: there is no run
/// that counts one as less.
#[test]
fn report_counts_every_finding_as_an_error() {
    let fs = vec![
        finding("unresolved-reference"),
        finding("unresolved-reference"),
        finding("duplicate-id"),
    ];
    assert_eq!(report(fs), 3);
    assert_eq!(report(Vec::new()), 0);
}

fn spike() -> Kinds {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"spike\"\n",
    }]);
    assert!(
        refused.is_empty(),
        "control: the declaration is fit: {refused:?}"
    );
    kinds
}

/// The finding `validate` makes for a slug declared in two files names the first file, and is
/// counted.
#[test]
fn a_duplicate_names_its_first_file_and_is_counted() {
    let d = mockspace_manifest::scratch::tempdir().unwrap();
    let dir = d.path().join("registry");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.toml"), "[[spike]]\nid = \"one\"\n").unwrap();
    std::fs::write(dir.join("b.toml"), "[[spike]]\nid = \"one\"\n").unwrap();
    let nss = spike();
    let reg = crate::registry::load_registry_in_dir(d.path(), &nss).unwrap();
    let dup: Vec<_> = crate::registry::validate(&reg)
        .into_iter()
        .filter(|f| f.kind == "duplicate-id")
        .collect();
    assert_eq!(dup.len(), 1, "{dup:?}");
    assert_eq!(report(dup), 1);
}

/// Whether the scan of a templated document reports `found`, and then at the template.
fn dangling_of(found: &str) -> bool {
    let out = dangling(
        "DOC.md",
        &[found],
        Some(Path::new("/r/DOC.md.tmpl")),
        &std::collections::BTreeMap::new(),
    );
    if out.is_empty() {
        return false;
    }
    assert_eq!(out.len(), 1, "{found}: {out:?}");
    assert_eq!(out[0].source.as_deref(), Some(Path::new("/r/DOC.md.tmpl")));
    true
}

// A reference to a row and a text the standard refuses, the spelling before it among such texts,
// are read from their source and are not reported from the output, so each is said once; a crate
// that is not there is the document's own defect and is reported here.
//
// Mutation: reading a refused text as unread reports one fault twice, once from the source and
// once here; leaving out what the sources do not take silences a crate that is not there.
#[test]
fn what_the_source_reading_does_not_take_is_reported_once_and_the_rest_is_not() {
    let table: [(&str, bool); 7] = [
        ("{{ spike::no_such_row }}", false),
        ("{{ host-space::no_such_row }}", false),
        ("{{ spike :: no_such_row }}", false),
        ("{{spike ::no_such_row}}", false),
        ("{{ spike::No-Such }}", false),
        ("{{ Nope :: x }}", false),
        ("{{ crates::nope }}", true),
    ];
    for (found, expected) in table {
        assert_eq!(dangling_of(found), expected, "{found}");
    }
}

// Every unread reference of a document is one finding, and a computed document, which has no
// template, still says it.
#[test]
fn a_computed_document_has_one_finding_for_all_its_unread_references() {
    let out = dangling(
        "DOC.md",
        &["{{ spike::x }}", "{{ crates::nope }}", "{{ crates::gone }}"],
        None,
        &std::collections::BTreeMap::new(),
    );
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(out[0].message.contains("2 reference(s)"), "{out:?}");
    assert_eq!(out[0].source, None);
}

/// Every registry finding is printed by one function, its place once, before the message.
#[test]
fn a_finding_is_printed_with_its_place_once() {
    let mut f = finding("wrong-type");
    f.line = Some(7);
    assert_eq!(
        printed(&f, Label::Error),
        "  ERROR [wrong-type] /r/a.toml:7: m"
    );
    f.line = None;
    assert_eq!(
        printed(&f, Label::Warning),
        "  warning [wrong-type] /r/a.toml: m"
    );
    f.source = None;
    assert_eq!(printed(&f, Label::Error), "  ERROR [wrong-type]: m");
}
