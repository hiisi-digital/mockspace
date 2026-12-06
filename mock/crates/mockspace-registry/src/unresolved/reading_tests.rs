//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a document leaves unread and what it reads, the line a key and an item stand on, a field
//! no document shows, and the one owner of the fields the renderer computes.

use std::collections::BTreeMap;
use std::path::Path;

use super::tests::{DECLARED, in_rows, in_text, kinds, registry, roots};
use super::*;
use crate::resolver::Computed;
use crate::typed::{Kinds, Layer, Registry, Table};

/// The line the rows added to the control rows start on.
const FIRST: u32 = 12;

fn lines_of(found: &[RegistryFinding]) -> Vec<Option<u32>> {
    found.iter().map(|f| f.line).collect()
}

#[test]
fn a_key_of_a_field_typed_as_a_kind_is_at_the_line_of_its_value() {
    let found = in_rows("[[answer]]\nid = \"bad\"\n\nslot = \"nosuch\"\n");
    assert_eq!(lines_of(&found), [Some(FIRST + 3)], "{found:?}");
}

#[test]
fn each_item_of_a_list_over_several_lines_is_at_its_own_line() {
    let found = in_rows(
        "[[law]]\nid = \"a\"\nrests_on = [\n  \"slot::nosuch\",\n  \"slot::display\",\n  \"slot::gone\",\n]\n",
    );
    assert_eq!(
        lines_of(&found),
        [Some(FIRST + 3), Some(FIRST + 5)],
        "{found:?}"
    );
}

#[test]
fn a_fence_inside_a_blockquote_or_a_list_in_one_is_left_unread() {
    for text in [
        "> ```\n> {{ slot::nosuch }}\n> ```\n",
        "> - item\n>\n>   ```\n>   {{ slot::nosuch }}\n>   ```\n",
        "- item\n\n  ```\n  {{ slot::nosuch }}\n  ```\n",
    ] {
        for reading in [Reading::Document, Reading::Template] {
            let found = in_text(text, reading);
            assert!(
                found.is_empty(),
                "{reading:?} read a fence in {text:?}: {found:?}"
            );
        }
    }
    // The control: past the closing fence the quote is read again.
    let after = "> ```\n> {{ slot::nosuch }}\n> ```\n> and {{ slot::gone }}\n";
    assert_eq!(lines_of(&in_text(after, Reading::Document)), [Some(4)]);
}

#[test]
fn a_code_span_over_two_lines_of_a_paragraph_is_an_example_in_a_document() {
    let text = "Write `the form\n{{ slot::nosuch }}` to cite.\n";
    assert!(in_text(text, Reading::Document).is_empty());
    assert_eq!(in_text(text, Reading::Template).len(), 1);
    // A blank line ends the paragraph, so a span does not run across it.
    let apart = "Write `the form\n\n{{ slot::nosuch }}` to cite.\n";
    assert_eq!(lines_of(&in_text(apart, Reading::Document)), [Some(3)]);
}

#[test]
fn a_run_of_backticks_that_never_closes_opens_no_span() {
    let text = "a `tick and {{ slot::nosuch }} here\nand more text\n";
    assert_eq!(lines_of(&in_text(text, Reading::Document)), [Some(1)]);
}

#[test]
fn a_placeholder_after_an_escaped_backslash_is_read() {
    let escaped_backslash = "a path \\\\{{ slot::nosuch }} here\n";
    assert_eq!(in_text(escaped_backslash, Reading::Document).len(), 1);
    let escaped_brace = "an example \\\\\\{{ slot::nosuch }} here\n";
    assert!(in_text(escaped_brace, Reading::Document).is_empty());
}

const WITH_A_SECRET: &str = r#"
[[registry.namespace]]
key = "slot"
[[registry.namespace.field]]
name = "secret"
type = "string"
visibility = "internal"
"#;

#[test]
fn a_field_declared_internal_is_a_miss_of_the_resolver() {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "t",
        text:  WITH_A_SECRET,
    }]);
    assert!(refused.is_empty(), "control: {refused:?}");
    let mut reg = Registry::new(kinds);
    reg.gather(
        &Origin::Own,
        &Table,
        "a.toml",
        b"[[slot]]\nid = \"display\"\nsecret = \"hidden\"\n",
    );
    let closed = reg.close();
    let resolver = Resolver::new(&closed, Some("home"), &["crates", "reg"]);
    let miss = resolver
        .resolve(&Origin::Own, "slot::display::secret")
        .err();
    assert!(matches!(miss, Some(Miss::FieldWithheld { .. })), "{miss:?}");
    let view = TextView::of(&closed);
    let found = References::new(&resolver, &view, &BTreeMap::new()).in_text(
        Path::new("A.md.tmpl"),
        "See {{ slot::display::secret }}.\n",
        Reading::Template,
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("withheld"), "{found:?}");
    // The control: the row itself answers.
    assert!(resolver.resolve(&Origin::Own, "slot::display").is_ok());
}

/// Every field `Computed` names is no miss of the resolver and is computed by the renderer, so a
/// field added there is computed for both.
#[test]
fn every_computed_field_is_answered_by_the_resolver_and_the_renderer() {
    let closed = registry("");
    let view = TextView::of(&closed);
    let mut env = crate::Env::from_dir(Path::new("/nonexistent")).unwrap();
    env.config = ("t".into(), DECLARED.to_string());
    let rows = [("slot", "display"), ("reference", "paper")];
    for computed in Computed::ALL {
        for (kind, key) in rows {
            let expr = format!("{kind}::{key}::{}", computed.name());
            let applies = computed.kind().is_none_or(|k| k == kind);
            let read = in_text(&format!("{{{{ {expr} }}}}"), Reading::Template);
            assert_eq!(read.is_empty(), applies, "{expr}: {read:?}");
            assert_eq!(
                Computed::of(kind, computed.name()),
                applies.then_some(computed)
            );
            if applies {
                let rendered = crate::resolve_typed(
                    &expr,
                    &kinds(),
                    &view,
                    &roots(),
                    Path::new("/repo"),
                    Path::new("/repo/docs"),
                    &env,
                );
                assert!(rendered.is_some(), "the renderer does not compute {expr}");
            }
        }
    }
}

#[test]
fn a_field_no_kind_computes_is_named_by_no_entry() {
    assert_eq!(Computed::of("slot", "title"), None);
    assert_eq!(Computed::of("slot", "citation"), None);
}
