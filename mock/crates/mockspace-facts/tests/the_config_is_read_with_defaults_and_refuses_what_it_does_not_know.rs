//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The config: a default for every key, and a key the config does not have is refused by name.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use mockspace_facts::{Config, DEFAULT_FORMS, Described};

#[test]
fn an_empty_config_is_the_default() {
    assert_eq!(Config::from_text("").unwrap(), Config::default());
    let d = Config::default();
    assert_eq!(d.sources().len(), 1);
    assert_eq!(d.sources()[0].under(), ".");
    assert_eq!(d.sources()[0].readers(), ["table-file"]);
    assert_eq!(d.sources()[0].extension(), "toml");
    assert_eq!(d.identity_fields(), ["id", "key"]);
    assert!(d.reference_fields().is_empty() && d.reference_markers().is_empty());
    assert!(
        d.settings().citation_prefixes().is_empty()
            && d.settings().citation_fields().is_empty()
            && d.settings().roots().is_empty()
    );
    assert_eq!(d.settings().stamp_forms().len(), DEFAULT_FORMS.len());
    assert_eq!(d.settings().inline_max(), 80);
}

#[test]
fn every_key_is_read() {
    let c = Config::from_text(
        r#"
identity_fields = ["name"]
reference_fields = ["a"]
reference_markers = ["see: "]
citation_prefixes = ["docs/"]
citation_fields = ["doc"]
stamp_forms = ["NNNN$"]
inline_max = 5

[[source]]
under = "rows"
readers = ["file-row"]
extension = ""
space = "closed"

[[root]]
name = "docs"
under = "documents"
"#,
    )
    .unwrap();
    assert_eq!(c.identity_fields(), ["name"]);
    assert_eq!(c.reference_fields(), ["a"]);
    assert_eq!(c.reference_markers(), ["see: "]);
    assert_eq!(c.settings().citation_prefixes(), ["docs/"]);
    assert_eq!(c.settings().citation_fields(), ["doc"]);
    assert_eq!(c.settings().stamp_forms(), ["NNNN$"]);
    assert_eq!(c.settings().inline_max(), 5);
    assert_eq!(c.sources()[0].under(), "rows");
    assert_eq!(c.sources()[0].readers(), ["file-row"]);
    assert_eq!(c.sources()[0].extension(), "");
    assert_eq!(c.sources()[0].space(), "closed");
    assert_eq!(c.settings().roots()[0].name(), "docs");
    assert_eq!(c.settings().roots()[0].under(), "documents");
}

#[test]
fn a_key_it_does_not_have_is_refused_by_name_at_every_level() {
    for (text, name) in [
        ("surprise = 1\n", "unknown key `surprise`"),
        (
            "[[source]]\nunder = \"x\"\nsurprise = 1\n",
            "unknown key `source.surprise`",
        ),
        (
            "[[root]]\nname = \"x\"\nunder = \"y\"\nsurprise = 1\n",
            "unknown key `root.surprise`",
        ),
    ] {
        let refusal = Config::from_text(text).unwrap_err();
        assert!(refusal.to_string().contains(name), "{refusal}");
    }
}

#[test]
fn a_value_of_the_wrong_kind_and_a_text_that_is_no_toml_are_refused() {
    assert!(Config::from_text("inline_max = \"many\"\n").is_err());
    assert!(Config::from_text("inline_max = -1\n").is_err());
    assert!(Config::from_text("reference_fields = \"needs\"\n").is_err());
    assert!(Config::from_text("[[root]]\nname = \"only\"\n").is_err());
    assert!(Config::from_text("= broken\n").is_err());
}

#[test]
fn an_inline_max_of_zero_is_refused_as_the_message_says() {
    let refusal = Config::from_text("inline_max = 0\n").unwrap_err();
    assert!(refusal.to_string().contains("above zero"), "{refusal}");
    assert!(Config::from_text("inline_max = 1\n").is_ok());
}

#[test]
fn a_directory_that_is_absolute_or_steps_up_is_refused_by_name() {
    for text in [
        "[[source]]\nunder = \"../x\"\n",
        "[[source]]\nunder = \"a/../../x\"\n",
        "[[source]]\nunder = \"/etc\"\n",
        "[[root]]\nname = \"r\"\nunder = \"../x\"\n",
        "[[root]]\nname = \"r\"\nunder = \"/x\"\n",
    ] {
        let refusal = Config::from_text(text).unwrap_err();
        assert!(refusal.to_string().contains("under"), "{text}: {refusal}");
    }
}

#[test]
fn a_directory_is_normalised_and_a_fact_carries_the_normal_form() {
    let c = Config::from_text("[[source]]\nunder = \"./reg/\"\n[[source]]\nunder = \"a//b/./c\"\n[[source]]\nunder = \"./\"\n").unwrap();
    assert_eq!(c.sources()[0].under(), "reg");
    assert_eq!(c.sources()[1].under(), "a/b/c");
    assert_eq!(c.sources()[2].under(), ".");
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    helper_write::write(tmp.path(), "reg/a.toml", "[[k]]\nid = \"a\"\n");
    let lines = helper_lines::lines(tmp.path(), "[[source]]\nunder = \"./reg/\"\n");
    assert!(
        lines.contains(&"file\tk::a\treg/a.toml".to_string()),
        "{lines:?}"
    );
}

#[test]
fn a_root_with_an_empty_name_is_refused_by_name_in_both_shapes() {
    let root = "[[root]]\nname = \"\"\nunder = \"x\"\n";
    let first = Config::from_text(root).unwrap_err().to_string();
    assert!(
        first.contains("root.name") && first.contains("empty"),
        "{first}"
    );
    let declared = format!("space = \"here\"\n[registry]\ndir = \"r\"\n{root}");
    let second = Described::from_text(&declared)
        .err()
        .expect("accepted")
        .to_string();
    assert!(
        second.contains("root.name") && second.contains("empty"),
        "{second}"
    );
    assert!(Config::from_text("[[root]]\nname = \"n\"\nunder = \"x\"\n").is_ok());
}
