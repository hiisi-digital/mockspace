//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the resolver answers, as the gates report it and a page shows it: a field declared internal
//! is a miss wherever it is written, a row's own field among the places; a declared optional field
//! a row leaves out shows nothing and is no miss; each reference of a row is named at the line it
//! stands on; and the closest row offered for a missing one does not depend on the order of files.

mod common;
mod reference_gate;

use common::{stderr, taplo_present};
use reference_gate::{CONFIG, Fixture, commit, gate, plain, repo, stage};

fn generation(tmp: &Fixture) -> std::process::Output {
    common::mockspace()
        .current_dir(tmp.mock(""))
        .arg("--generate-only")
        .output()
        .unwrap()
}

/// The law kind with two fields declared internal.
fn with_secrets() -> String {
    let field = |name: &str| {
        format!(
            "\n[[registry.namespace.field]]\nname = \"{name}\"\ntype = \"string\"\nrequired = false\n\
             visibility = \"internal\"\ndescription = \"Kept.\"\n"
        )
    };
    format!("{CONFIG}{}{}", field("secret"), field("copy"))
}

/// A field declared internal read by another row's field, visible or internal itself, fails the
/// commit gate, a plain run and a generation run, saying it is withheld, and no page shows it.
#[test]
fn a_field_declared_internal_read_by_a_row_is_a_miss_at_every_run() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    for reader in ["text", "copy"] {
        let tmp = repo(&[]);
        stage(&tmp, "mockspace.toml", &with_secrets());
        let rows = format!(
            "[[law]]\nid = \"kept\"\nsecret = \"hidden\"\n\n[[law]]\nid = \"reader\"\n{reader} = \"{{{{ law::kept::secret }}}}\"\n"
        );
        stage(&tmp, "registry/laws.toml", &rows);
        stage(&tmp, "ALPHA.md.tmpl", "# Alpha\n\n{{ law }}\n");
        let commit_gate = gate(&tmp, "--commit");
        commit(&tmp);
        for (name, out) in [("commit", commit_gate), ("plain", plain(&tmp)), ("generation", generation(&tmp))] {
            let err = stderr(&out);
            assert_eq!(out.status.code(), Some(1), "{reader} {name}: {err}");
            assert!(
                err.lines().any(|l| l.contains("ERROR [unresolved-reference]")
                    && l.contains("registry/laws.toml:7")
                    && l.contains("withheld")),
                "{reader} {name}: {err}"
            );
        }
        let page = std::fs::read_to_string(tmp.root.join("docs/ALPHA.md")).unwrap_or_default();
        assert!(!page.contains("hidden"), "{reader}: a page shows an internal field: {page}");
    }
}

/// A declared optional field a row leaves out answers its field, and the page shows nothing for
/// it, as the table cell of the field does: no braces on a page, and no run red for it.
#[test]
fn a_declared_optional_field_a_row_leaves_out_shows_nothing() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    stage(&tmp, "registry/bare.toml", "[[law]]\nid = \"bare\"\n");
    stage(&tmp, "ALPHA.md.tmpl", "# Alpha\n\nThe text: {{ law::bare::text }} end.\n");
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    commit(&tmp);
    let out = generation(&tmp);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let page = std::fs::read_to_string(tmp.root.join("docs/ALPHA.md")).unwrap();
    assert!(page.contains("The text: end."), "{page}");
    assert!(!page.contains("{{"), "braces on the page: {page}");
    // The control: a field the kind does not declare is a miss.
    stage(&tmp, "ALPHA.md.tmpl", "# Alpha\n\nThe text: {{ law::bare::nosuch }} end.\n");
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
}

/// Each reference of a row is named at the line its value stands on, in a file with carriage
/// returns, one with a byte order mark, an item named twice, an item that is the start of an earlier
/// one, a key that is the name of its field, and a multi-line string.
#[test]
fn each_reference_of_a_row_is_named_at_its_own_line() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    let tmp = repo(&[]);
    for (file, text) in [
        ("registry/crlf.toml", "[[answer]]\r\nid = \"crlf\"\r\n\r\nslot = \"nocrlf\"\r\n"),
        ("registry/bom.toml", "\u{feff}[[answer]]\nid = \"bom\"\nslot = \"nobom\""),
        (
            "registry/dup.toml",
            "[[law]]\nid = \"dup\"\nrests_on = [\n  \"slot::twice\",\n  \"slot::display\",\n  \"slot::twice\",\n]\n",
        ),
        ("registry/sub.toml", "[[law]]\nid = \"sub\"\nrests_on = [\n  \"slot::abc\",\n  \"slot::ab\",\n]\n"),
        ("registry/same.toml", "[[answer]]\nid = \"slot\"\nslot = \"slot\"\n"),
        ("registry/ml.toml", "[[law]]\nid = \"ml\"\ntext = \"\"\"\nfirst\nsee {{ slot::mlmiss }}\n\"\"\"\n"),
    ] {
        stage(&tmp, file, text);
    }
    commit(&tmp);
    let err = stderr(&plain(&tmp));
    for (at, what) in [
        ("registry/crlf.toml:4", "slot::nocrlf"),
        ("registry/bom.toml:3", "slot::nobom"),
        ("registry/dup.toml:4", "slot::twice"),
        ("registry/dup.toml:6", "slot::twice"),
        ("registry/sub.toml:4", "slot::abc"),
        ("registry/sub.toml:5", "slot::ab`"),
        ("registry/same.toml:3", "slot::slot"),
        ("registry/ml.toml:5", "slot::mlmiss"),
    ] {
        assert!(
            err.lines().any(|l| l.contains(at) && l.contains(what)),
            "{what} not at {at}: {err}"
        );
    }
}

/// The closest row offered for a missing one is the same whichever file holds which row.
#[test]
fn the_closest_row_does_not_depend_on_the_order_of_files() {
    assert!(taplo_present(), "taplo absent: the schema check fails every arm without it");
    for (a, b) in [("abd", "abe"), ("abe", "abd")] {
        let tmp = repo(&[]);
        stage(&tmp, "registry/a.toml", &format!("[[slot]]\nid = \"{a}\"\n"));
        stage(&tmp, "registry/b.toml", &format!("[[slot]]\nid = \"{b}\"\n"));
        stage(&tmp, "research/n.md", "x {{ slot::abc }}\n");
        commit(&tmp);
        let err = stderr(&plain(&tmp));
        assert!(err.contains("Did you mean `abd`?"), "{a} then {b}: {err}");
    }
}
