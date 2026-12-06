//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a text reads, the line a key and an item stand on, a field no document shows, and the one
//! owner of the fields the renderer computes.

use std::collections::BTreeMap;
use std::path::Path;

use super::tests::{DECLARED, in_rows, in_text, registry, roots};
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

/// A fence inside a blockquote or a list is read, closed or not, and what follows it is read.
#[test]
fn a_fence_inside_a_blockquote_or_a_list_is_read() {
    for (text, line) in [
        ("> ```\n> {{ slot::nosuch }}\n> ```\n", 2),
        ("> - item\n>\n>   ```\n>   {{ slot::nosuch }}\n>   ```\n", 4),
        ("- item\n\n  ```\n  {{ slot::nosuch }}\n  ```\n", 4),
        ("> ```\n> x\n\nThen {{ slot::nosuch }} here.\n", 4),
    ] {
        assert_eq!(lines_of(&in_text(text)), [Some(line)], "{text:?}");
    }
}

/// A code span ends on its line, so a backtick of one line never pairs with one of the next.
#[test]
fn a_code_span_over_two_lines_is_no_span() {
    for text in [
        "Write `the form\n{{ slot::nosuch }}` to cite.\n",
        "# C `open\n{{ slot::nosuch }}` b\n",
        "- a `x\n- {{ slot::nosuch }}` z\n",
        "a `x\n> {{ slot::nosuch }}` y\n",
    ] {
        assert_eq!(lines_of(&in_text(text)), [Some(2)], "{text:?}");
    }
}

#[test]
fn a_run_of_backticks_that_never_closes_opens_no_span() {
    let text = "a `tick and {{ slot::nosuch }} here\nand more text\n";
    assert_eq!(lines_of(&in_text(text)), [Some(1)]);
}

#[test]
fn a_placeholder_after_an_escaped_backslash_is_read() {
    let escaped_backslash = "a path \\\\{{ slot::nosuch }} here\n";
    assert_eq!(in_text(escaped_backslash).len(), 1);
    let escaped_brace = "an example \\\\\\{{ slot::nosuch }} here\n";
    assert!(in_text(escaped_brace).is_empty());
}

#[test]
fn a_byte_order_mark_before_a_fence_leaves_the_fence_unread() {
    let text = "\u{feff}```\n{{ slot::nosuch }}\n```\n\n{{ slot::gone }}\n";
    assert_eq!(lines_of(&in_text(text)), [Some(5)]);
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
    let found = References::new(&resolver, &view, &BTreeMap::new())
        .in_text(Path::new("A.md.tmpl"), "See {{ slot::display::secret }}.\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("withheld"), "{found:?}");
    // The control: the row itself answers.
    assert!(resolver.resolve(&Origin::Own, "slot::display").is_ok());
}

/// Every field `Computed` names is no miss of the resolver, and the renderer shows the value of
/// each as the resolver's miss names it: the key for `id`, the full citation for `citation`.
#[test]
fn every_computed_field_is_answered_by_the_resolver_and_shown_by_the_renderer() {
    let closed = registry("");
    let mut env = crate::Env::from_dir(Path::new("/nonexistent")).unwrap();
    env.config = ("t".into(), DECLARED.to_string());
    let (pages, _) = crate::resolve_data(
        &closed,
        &roots(),
        Path::new("/repo"),
        Path::new("/repo/docs"),
        &env,
    );
    let paper = crate::format_citation(pages.get("reference::paper").unwrap());
    assert!(paper.contains("A paper"), "control: {paper}");
    let rows = [("slot", "display"), ("reference", "paper")];
    for computed in Computed::ALL {
        for (kind, key) in rows {
            let expr = format!("{kind}::{key}::{}", computed.name());
            let applies = computed.kind().is_none_or(|k| k == kind);
            let read = in_text(&format!("{{{{ {expr} }}}}"));
            assert_eq!(read.is_empty(), applies, "{expr}: {read:?}");
            assert_eq!(
                Computed::of(kind, computed.name()),
                applies.then_some(computed)
            );
            let shown = pages
                .found(
                    &expr,
                    &roots(),
                    Path::new("/repo"),
                    Path::new("/repo/docs"),
                    &env,
                )
                .map(|f| f.to_markdown());
            let want = match computed {
                Computed::Id => key.to_string(),
                Computed::Citation => paper.clone(),
            };
            assert_eq!(shown, applies.then_some(want), "{expr}");
        }
    }
}

#[test]
fn a_field_no_kind_computes_is_named_by_no_entry() {
    assert_eq!(Computed::of("slot", "title"), None);
    assert_eq!(Computed::of("slot", "citation"), None);
}
