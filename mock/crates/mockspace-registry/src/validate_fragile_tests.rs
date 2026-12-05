//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line citation holds only in a root whose files do not move, and a heading in any.

use std::fs;

use super::*;

/// The findings of a row citing `cited` against a root `panel` holding `notes.md`, the root
/// declared frozen where `frozen` says.
pub(super) fn found(cited: &str, frozen: bool) -> Vec<RegistryFinding> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("panel").join("notes.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "# Notes\n\n## The point\n\ntext\n").unwrap();
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  "[[registry.namespace]]\nkey = \"law\"\n[[registry.namespace.field]]\nname = \"rests_on\"\ntype = \"ref[]\"\n",
    }]);
    assert!(
        refused.is_empty(),
        "control: the declaration is fit: {refused:?}"
    );
    let mut reg = TextView::default();
    reg.insert(TextRow {
        key:    "seam".into(),
        kind:   "law".into(),
        source: PathBuf::from("t.toml"),
        line:   1,
        fields: [("rests_on".to_string(), cited.to_string())]
            .into_iter()
            .collect(),
    });
    let roots = BTreeMap::from([("panel".to_string(), "panel".to_string())]);
    let frozen: BTreeSet<String> =
        if frozen { BTreeSet::from(["panel".to_string()]) } else { BTreeSet::new() };
    validate_provenance(dir.path(), &roots, &frozen, &reg, &kinds)
}

/// The kinds of what [`found`] finds.
fn kinds_found(cited: &str, frozen: bool) -> Vec<&'static str> {
    found(cited, frozen).into_iter().map(|f| f.kind).collect()
}

#[test]
fn a_line_citation_into_a_root_that_moves_is_fragile() {
    assert_eq!(kinds_found("panel::notes::3", false), [
        "fragile-line-citation"
    ]);
}

#[test]
fn a_line_citation_into_a_frozen_root_holds() {
    assert!(kinds_found("panel::notes::3", true).is_empty());
}

#[test]
fn a_heading_citation_holds_in_a_root_that_moves() {
    assert!(kinds_found("panel::notes::the_point", false).is_empty());
}
