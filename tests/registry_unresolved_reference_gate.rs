//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A reference to a row that answers nothing fails the commit gate and the push gate, in a field,
//! in a template and in a document, as a finding of its own with its file and line.
//!
//! Each plant is one fault in one place: a slug no row has, or a namespace nothing declares. The
//! commit gate judges the staged files and the push gate the files of the commits no remote has,
//! so each plant is run with its file in the change, where it must fail, and with another file
//! in the change, where it must only warn. The controls put a reference that resolves in the same
//! place and must stay green, or the failing arms would be as consistent with a gate that always
//! fails.

mod common;

use std::fs;
use std::path::Path;
use std::process::Output;

const CONFIG: &str = r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "slot"
title = "Slots"
description = "Something a person needs."

[[registry.namespace]]
key = "answer"
title = "Answers"
description = "What answers a slot."

[[registry.namespace.field]]
name = "slot"
type = "slot"
required = true
description = "The slot this answers."

[[registry.namespace]]
key = "law"
title = "Laws"
description = "A statement that holds."

[[registry.namespace.field]]
name = "rests_on"
type = "ref[]"
required = false
description = "What it rests on."

[[registry.namespace.field]]
name = "text"
type = "string"
required = false
description = "The statement."
"#;

/// One fault in one place: the file under the mock directory, its text, and the line of the
/// finding in it.
struct Plant {
    label:  &'static str,
    file:   &'static str,
    text:   &'static str,
    line:   u32,
    /// Whether the fault blocks only the run that changes its file. A slug no row has may be a row
    /// retired on purpose, and a document or a placeholder in a field was held to nothing before; a
    /// namespace nothing declares, in a `ref[]` item or a template, blocks every run.
    scoped: bool,
}

const PLANTS: [Plant; 11] = [
    Plant {
        label:  "a slug no row has, in a field typed as a kind",
        file:   "registry/bad.toml",
        text:   "[[answer]]\nid = \"bad\"\nslot = \"nosuch\"\n",
        line:   1,
        scoped: true,
    },
    Plant {
        label:  "a slug no row has, in a `ref[]` item",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\nrests_on = [\"slot::nosuch\"]\n",
        line:   1,
        scoped: true,
    },
    Plant {
        label:  "a namespace nothing declares, in a `ref[]` item",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\nrests_on = [\"nosuch::display\"]\n",
        line:   1,
        scoped: false,
    },
    Plant {
        label:  "a slug no row has, in a string field",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\ntext = \"see {{ slot::nosuch }}\"\n",
        line:   1,
        scoped: true,
    },
    Plant {
        label:  "a namespace nothing declares, in a string field",
        file:   "registry/bad.toml",
        text:   "[[law]]\nid = \"bad\"\ntext = \"see {{ nosuch::display }}\"\n",
        line:   1,
        scoped: true,
    },
    Plant {
        label:  "a slug no row has, in a template",
        file:   "ALPHA.md.tmpl",
        text:   "See {{ slot::nosuch }} here.\n",
        line:   1,
        scoped: true,
    },
    Plant {
        label:  "a namespace nothing declares, in a template",
        file:   "ALPHA.md.tmpl",
        text:   "A line.\nSee {{ nosuch::display }} here.\n",
        line:   2,
        scoped: false,
    },
    Plant {
        label:  "a slug no row has, in a note",
        file:   "research/note.md",
        text:   "# Note\n\nSee {{ slot::nosuch }} here.\n",
        line:   3,
        scoped: true,
    },
    Plant {
        label:  "a namespace nothing declares, in a note",
        file:   "research/note.md",
        text:   "# Note\n\nSee {{ nosuch::display }} here.\n",
        line:   3,
        scoped: true,
    },
    Plant {
        label:  "a slug no row has, in a file of a design round",
        file:   "design_rounds/202601010000-abcd_topic.md",
        text:   "# Topic\n\nSee {{ slot::nosuch }} here.\n",
        line:   3,
        scoped: true,
    },
    Plant {
        label:  "a namespace nothing declares, in a file of a design round",
        file:   "design_rounds/202601010000-abcd_topic.md",
        text:   "# Topic\n\nSee {{ nosuch::display }} here.\n",
        line:   3,
        scoped: true,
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

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// The scratch directory and the repository inside it, so a bare remote can sit beside the work
/// tree rather than in it.
struct Fixture {
    _dir: tempfile::TempDir,
    root: std::path::PathBuf,
}

/// A repository of `slot::display`, an answer and an unrelated file to touch, committed, with
/// `committed` also written and committed when it is given.
fn repo(committed: Option<(&str, &str)>) -> Fixture {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let root = dir.path().join("repo");
    common::git_init(&root);
    let mock = root.join("mock");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(&mock.join("mockspace.toml"), CONFIG);
    write(
        &mock.join("registry/slots.toml"),
        "[[slot]]\nid = \"display\"\n",
    );
    write(
        &mock.join("registry/other.toml"),
        "[[answer]]\nid = \"sway\"\nslot = \"display\"\n",
    );
    if let Some((file, text)) = committed {
        write(&mock.join(file), text);
    }
    common::git_in_dir(&root, &["add", "-A"]);
    common::git_in_dir(&root, &["commit", "-q", "-m", "chore: base"]);
    Fixture {
        root,
        _dir: dir,
    }
}

/// A bare repository as `origin`, with everything committed so far pushed to it.
fn push_base(tmp: &Fixture) {
    let remote = tmp.root.parent().unwrap().join("remote.git");
    let remote = remote.to_str().unwrap();
    common::git_in_dir(&tmp.root, &["init", "-q", "--bare", remote]);
    common::git_in_dir(&tmp.root, &["remote", "add", "origin", remote]);
    common::git_in_dir(&tmp.root, &["push", "-q", "origin", "HEAD:refs/heads/dev"]);
    common::git_in_dir(&tmp.root, &["fetch", "-q", "origin"]);
}

/// Writes `file` under the mock directory and stages it, as the commit gate will see it.
fn stage(tmp: &Fixture, file: &str, text: &str) {
    write(&tmp.root.join("mock").join(file), text);
    common::git_in_dir(&tmp.root, &["add", "-A"]);
}

fn commit(tmp: &Fixture) {
    common::git_in_dir(&tmp.root, &["commit", "-q", "-m", "chore: change"]);
}

fn touch_other(tmp: &Fixture) {
    let path = tmp.root.join("mock/registry/other.toml");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("# touched\n");
    fs::write(&path, text).unwrap();
    common::git_in_dir(&tmp.root, &["add", "-A"]);
}

fn gate(tmp: &Fixture, flag: &str) -> Output {
    common::mockspace()
        .current_dir(tmp.root.join("mock"))
        .args(["--lint-only", flag, "--scope", "infra"])
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn taplo_present() -> bool {
    std::process::Command::new("taplo")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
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

/// The quiet run: no failure, and the fault only said as a warning.
fn assert_warned(plant: &Plant, gate_name: &str, out: &Output) {
    let err = stderr(out);
    let at = format!("{}:{}:", plant.file, plant.line);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{gate_name}, {}: {err}",
        plant.label
    );
    assert!(
        err.lines()
            .any(|l| l.contains("warning [unresolved-reference]") && l.contains(&at)),
        "{gate_name}, {}: no warning at {at}: {err}",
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
        let tmp = repo(None);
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
        let tmp = repo(None);
        push_base(&tmp);
        stage(&tmp, plant.file, plant.text);
        commit(&tmp);
        assert_red(plant, "the push gate", &gate(&tmp, "--strict"));
    }
}

#[test]
fn a_fault_in_a_file_the_run_does_not_change_is_held_to_its_scope_on_both_gates() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(Some((plant.file, plant.text)));
        push_base(&tmp);
        touch_other(&tmp);
        let commit_gate = gate(&tmp, "--commit");
        commit(&tmp);
        let push_gate = gate(&tmp, "--strict");
        for (name, out) in [("the commit gate", commit_gate), ("the push gate", push_gate)] {
            if !plant.file.starts_with("registry/") {
                // A template or a document is read only where the run changes it.
                assert_eq!(
                    out.status.code(),
                    Some(0),
                    "{name}, {}: {}",
                    plant.label,
                    stderr(&out)
                );
                assert!(
                    !stderr(&out).contains("unresolved-reference"),
                    "{name}, {}: a file the run does not change was read: {}",
                    plant.label,
                    stderr(&out)
                );
            } else if plant.scoped {
                // The rows are read whole on every run, so the fault is said as a warning.
                assert_warned(plant, name, &out);
            } else {
                assert_red(plant, name, &out);
            }
        }
    }
}

/// A run that changes nothing reads every file: a fault that blocks only where its file changes is
/// a warning, and one that blocks every run fails it.
#[test]
fn a_run_that_changes_nothing_reads_every_file_and_holds_each_fault_to_its_scope() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(Some((plant.file, plant.text)));
        let out = common::mockspace()
            .current_dir(tmp.root.join("mock"))
            .args(["--lint-only", "--scope", "infra"])
            .output()
            .unwrap();
        if plant.scoped {
            assert_warned(plant, "a plain run", &out);
        } else {
            assert_red(plant, "a plain run", &out);
        }
    }
}

#[test]
fn a_reference_that_resolves_is_green_in_every_place_on_both_gates() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    for plant in &PLANTS {
        let tmp = repo(None);
        push_base(&tmp);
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

#[test]
fn a_page_under_docs_the_engine_did_not_write_and_a_code_span_in_a_note_are_not_read() {
    assert!(
        taplo_present(),
        "taplo absent: the schema check fails every arm without it"
    );
    let tmp = repo(None);
    let docs = tmp.root.join("docs/SYNTAX.md");
    write(
        &docs,
        "# Syntax\n\nSee {{ slot::nosuch }} and {{ nosuch::display }}.\n",
    );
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
    let tmp = repo(Some(("ALPHA.md.tmpl", "See {{ slot::nosuch }} here.\n")));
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
