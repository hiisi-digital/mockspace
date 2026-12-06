//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A reference to a row that answers nothing fails the commit gate and the push gate, in a field,
//! in a template and in a document, as a finding of its own with its file and line.
//!
//! Each plant is one fault in one place: a slug no row has, or a namespace nothing declares. Each is
//! run with its file in the change and with another file in the change, on the commit gate, the
//! push gate and a plain run, and every run must fail, since a reference that answers nothing
//! blocks every run wherever it stands. The controls put a reference that resolves in the same
//! place and must stay green, or the failing arms would be as consistent with a gate that always
//! fails.

mod common;
mod reference_gate;

use std::fs;
use std::process::Output;

use common::{push_base, stderr, taplo_present, write};
use reference_gate::{Fixture, commit, gate, plain, repo, stage};


/// One fault in one place: the file under the mock directory, its text, and the line of the
/// finding in it.
struct Plant {
    label:  &'static str,
    file:   &'static str,
    text:   &'static str,
    line:   u32,
}

const PLANTS: [Plant; 11] = [
    Plant {
        label:  "a slug no row has, in a field typed as a kind",
        file:   "registry/bad.toml",
        text:   "[[answer]]\nid = \"bad\"\nslot = \"nosuch\"\n",
        line:   3,
    },
    Plant {
        label:  "a slug no row has, in a `ref[]` item",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\nrests_on = [\"slot::nosuch\"]\n",
        line:   3,
    },
    Plant {
        label:  "a namespace nothing declares, in a `ref[]` item",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\nrests_on = [\"nosuch::display\"]\n",
        line:   3,
    },
    Plant {
        label:  "a slug no row has, in a string field",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\ntext = \"see {{ slot::nosuch }}\"\n",
        line:   3,
    },
    Plant {
        label:  "a namespace nothing declares, in a string field",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\ntext = \"see {{ nosuch::display }}\"\n",
        line:   3,
    },
    Plant {
        label:  "a slug no row has, in a template",
        file:   "ALPHA.md.tmpl",
        text:   "See {{ slot::nosuch }} here.\n",
        line:   1,
    },
    Plant {
        label:  "a namespace nothing declares, in a template",
        file:   "ALPHA.md.tmpl",
        text:   "A line.\nSee {{ nosuch::display }} here.\n",
        line:   2,
    },
    Plant {
        label:  "a slug no row has, in a note",
        file:   "research/note.md",
        text:   "# Note\n\nSee {{ slot::nosuch }} here.\n",
        line:   3,
    },
    Plant {
        label:  "a namespace nothing declares, in a note",
        file:   "research/note.md",
        text:   "# Note\n\nSee {{ nosuch::display }} here.\n",
        line:   3,
    },
    Plant {
        label:  "a slug no row has, in a file of a design round",
        file:   "design_rounds/202601010000-abcd_topic.md",
        text:   "# Topic\n\nSee {{ slot::nosuch }} here.\n",
        line:   3,
    },
    Plant {
        label:  "a namespace nothing declares, in a file of a design round",
        file:   "design_rounds/202601010000-abcd_topic.md",
        text:   "# Topic\n\nSee {{ nosuch::display }} here.\n",
        line:   3,
    },
];

impl Plant {
    /// The same text with a reference that resolves where the fault is.
    fn resolving(&self) -> String {
        self.text
            .replace("nosuch::display", "slot::display")
            .replace("nosuch", "display")
    }
}

fn touch_other(tmp: &Fixture) {
    let path = tmp.root.join("mock/registry/other.toml");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("# touched\n");
    fs::write(&path, text).unwrap();
    common::git_in_dir(&tmp.root, &["add", "-A"]);
}


/// The failing run, with the finding named by kind, file and line.
fn assert_red(plant: &Plant, gate_name: &str, out: &Output) {
    let err = stderr(out);
    let at = format!("{}:{}:", plant.file, plant.line);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{gate_name}, {}: {err}",
        plant.label
    );
    assert!(
        err.lines()
            .any(|l| l.contains("ERROR [unresolved-reference]") && l.contains(&at)),
        "{gate_name}, {}: no `ERROR [unresolved-reference]` at {at}: {err}",
        plant.label
    );
}

#[test]
fn each_fault_staged_turns_the_commit_gate_red() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(&[]);
        stage(&tmp, plant.file, plant.text);
        assert_red(plant, "the commit gate", &gate(&tmp, "--commit"));
    }
}

#[test]
fn each_fault_in_a_commit_no_remote_has_turns_the_push_gate_red() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(&[]);
        push_base(&tmp.root);
        stage(&tmp, plant.file, plant.text);
        commit(&tmp);
        assert_red(plant, "the push gate", &gate(&tmp, "--strict"));
    }
}

#[test]
fn a_fault_in_a_file_the_run_does_not_change_turns_both_gates_red() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(&[(plant.file, plant.text)]);
        push_base(&tmp.root);
        touch_other(&tmp);
        let commit_gate = gate(&tmp, "--commit");
        commit(&tmp);
        let push_gate = gate(&tmp, "--strict");
        for (name, out) in [("the commit gate", commit_gate), ("the push gate", push_gate)] {
            assert_red(plant, name, &out);
        }
    }
}

/// A plain run reads every file, and each fault fails it.
#[test]
fn a_plain_run_reads_every_file_and_each_fault_fails_it() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(&[(plant.file, plant.text)]);
        let out = plain(&tmp);
        assert_red(plant, "a plain run", &out);
    }
}

#[test]
fn a_reference_that_resolves_is_green_in_every_place_on_both_gates() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(&[]);
        push_base(&tmp.root);
        stage(&tmp, plant.file, &plant.resolving());
        let out = gate(&tmp, "--commit");
        assert_eq!(
            out.status.code(),
            Some(0),
            "commit gate, {}: {}",
            plant.label,
            stderr(&out)
        );
        assert!(
            !stderr(&out).contains("unresolved-reference"),
            "commit gate, {}: {}",
            plant.label,
            stderr(&out)
        );
        commit(&tmp);
        let out = gate(&tmp, "--strict");
        assert_eq!(
            out.status.code(),
            Some(0),
            "push gate, {}: {}",
            plant.label,
            stderr(&out)
        );
    }
}

/// A page under `docs/` that the engine did not write is read as a document, and a template under
/// the mock directory's `agent/` as a template, on both gates and a plain run; an example in a code
/// span of either page is not read.
#[test]
fn a_hand_page_under_docs_and_an_agent_template_are_read_and_their_code_spans_are_not() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    let tmp = repo(&[]);
    push_base(&tmp.root);
    write(
        &tmp.root.join("docs/SYNTAX.md"),
        "# Syntax\n\nWrite `{{ slot::gone }}` to cite.\nSee {{ slot::nosuch }}.\n",
    );
    stage(&tmp, "agent/rules/a.md.tmpl", "A rule.\nSee {{ slot::nosuch }}.\n");
    let commit_gate = gate(&tmp, "--commit");
    commit(&tmp);
    let push_gate = gate(&tmp, "--strict");
    let plain_run = plain(&tmp);
    for (name, out) in [("commit", commit_gate), ("push", push_gate), ("plain", plain_run)] {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        for at in ["docs/SYNTAX.md:4:", "mock/agent/rules/a.md.tmpl:2:"] {
            assert!(
                err.lines()
                    .any(|l| l.contains("ERROR [unresolved-reference]") && l.contains(at)),
                "{name}: nothing at {at}: {err}"
            );
        }
        assert!(!err.contains("slot::gone"), "{name}: a code span was read: {err}");
    }
}

#[test]
fn a_code_span_in_a_note_is_not_read() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    let tmp = repo(&[]);
    stage(
        &tmp,
        "research/note.md",
        "# Note\n\nWrite `{{ slot::nosuch }}` to cite a row.\n",
    );
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        !stderr(&out).contains("unresolved-reference"),
        "{}",
        stderr(&out)
    );
}

/// A reference to a row that resolves from the space the repository is, from a template that the
/// renderer resolves too, reads the same at the gate and at generation: the generation run does
/// not say the same fault again.
#[test]
fn a_dangling_reference_in_a_template_is_said_once_by_a_generation_run() {
    let tmp = repo(&[("ALPHA.md.tmpl", "See {{ slot::nosuch }} here.\n")]);
    let out = common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .arg("--generate-only")
        .output()
        .unwrap();
    let err = stderr(&out);
    let said = err
        .lines()
        .filter(|l| l.contains("{{ slot::nosuch }}"))
        .count();
    assert_eq!(said, 1, "{err}");
    assert!(err.contains("[unresolved-reference]"), "{err}");
    assert!(!err.contains("[dangling-reference]"), "{err}");
}

/// A field declared internal reaches no document: a reference to it is a miss of the resolver,
/// said where it is written at both gates and by a generation run, and the page is written without
/// the braces. The control is the same template naming the row, which resolves.
#[test]
fn a_reference_to_a_field_declared_internal_fails_every_run_and_reaches_no_page() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    let config = format!(
        "{}\n[[registry.namespace.field]]\nname = \"secret\"\ntype = \"string\"\nrequired = false\n\
         visibility = \"internal\"\ndescription = \"Kept from the documents.\"\n",
        reference_gate::CONFIG
    );
    let tmp = repo(&[
        ("mockspace.toml", config.as_str()),
        ("registry/laws.toml", "[[law]]\nid = \"kept\"\nsecret = \"hidden\"\n"),
    ]);
    push_base(&tmp.root);
    stage(&tmp, "ALPHA.md.tmpl", "A line.\nSee {{ law::kept::secret }} here.\n");
    let commit_gate = gate(&tmp, "--commit");
    commit(&tmp);
    let push_gate = gate(&tmp, "--strict");
    let generation = common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .arg("--generate-only")
        .output()
        .unwrap();
    for (name, out) in [("commit", commit_gate), ("push", push_gate), ("generation", generation)] {
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {err}");
        assert!(
            err.lines().any(|l| {
                l.contains("ERROR [unresolved-reference]")
                    && l.contains("ALPHA.md.tmpl:2:")
                    && l.contains("withheld")
            }),
            "{name}: {err}"
        );
    }
    let page = fs::read_to_string(tmp.root.join("docs/ALPHA.md")).unwrap_or_default();
    assert!(page.contains("A line."), "control: the page was written: {page}");
    assert!(!page.contains("{{"), "the page carries the braces: {page}");
    // The control: the row itself resolves, and nothing is said.
    stage(&tmp, "ALPHA.md.tmpl", "A line.\nSee {{ law::kept }} here.\n");
    let out = gate(&tmp, "--commit");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}
