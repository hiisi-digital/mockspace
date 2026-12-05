//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A registry finding reported as an ERROR must fail the command.
//!
//! The registry design says duplicate identifier and dangling reference are
//! errors "because both mean the registry is lying". Until 2026-08-22 the code
//! agreed in words and not in status: every finding printed `ERROR [kind]` and
//! the command returned `ExitCode::SUCCESS`, so a lying registry was
//! indistinguishable from a clean one to anything downstream. A gate that
//! reports and does not gate is the failure this whole mechanism exists to
//! prevent, committed by the mechanism itself.
//!
//! Two arms over one fixture shape, differing only in whether the registry
//! lies. **The clean arm is the control and it is not decoration**: without it,
//! "the broken arm exits non-zero" is equally consistent with a binary that
//! always exits non-zero, which is exactly what an earlier version of this
//! fixture did for unrelated reasons.

mod common;

use std::fs;
use std::path::Path;

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// A repo whose registry either declares one slug twice or does not.
///
/// The manifest is memberless on purpose: it is the shape mockspace's own
/// cargo gate forgives, so the fixture fails for the reason under test rather
/// than for a missing workspace.
fn fixture(root: &Path, duplicated: bool) {
    common::git_init(root);
    let mock = root.join("mock");
    write(
        &mock.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(
        &mock.join("mockspace.toml"),
        r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "spike"
title = "Spikes"
description = "A focused implementation that answers a question."

[[registry.namespace.field]]
name = "question"
type = "string"
required = true
description = "The question the spike answers."
"#,
    );
    // Slugs, not prefixed numbers: the schema generator emits
    // `^[a-z][a-z0-9_]*$`, so a row written the way the older design document
    // still describes fails validation before this test's subject is reached.
    write(
        &mock.join("registry/a.toml"),
        "[[spike]]\nid = \"first_one\"\nquestion = \"a\"\n",
    );
    if duplicated {
        write(
            &mock.join("registry/b.toml"),
            "[[spike]]\nid = \"first_one\"\nquestion = \"the same slug again\"\n",
        );
    }
}

fn run(root: &Path) -> Option<i32> {
    common::mockspace()
        .current_dir(root.join("mock"))
        .output()
        .ok()?
        .status
        .code()
}

/// The same run, with what it printed.
fn run_printing(root: &Path) -> (Option<i32>, String) {
    let out = common::mockspace()
        .current_dir(root.join("mock"))
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// The same run with `taplo` removed from `PATH` and nothing else touched.
///
/// It shows the gate needs no validator installed. Emptying `PATH` outright would
/// not do: the run shells out to `cargo` too. Filtering only the directories that
/// hold `taplo` removes that one tool and leaves every other lookup working.
fn run_without_taplo(root: &Path) -> Option<i32> {
    let path = std::env::var("PATH").unwrap_or_default();
    let kept: Vec<&str> = path
        .split(':')
        .filter(|d| !d.is_empty() && !Path::new(d).join("taplo").exists())
        .collect();
    common::mockspace()
        .current_dir(root.join("mock"))
        .env("PATH", kept.join(":"))
        .output()
        .ok()?
        .status
        .code()
}

#[test]
fn a_duplicate_slug_fails_the_command() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), true);
    assert_eq!(
        run(tmp.path()),
        Some(1),
        "a slug declared in two files means a reference to it cannot resolve, \
         and the command must say so in its exit status rather than only in its output"
    );
}

/// A namespace key declared twice fails the command, and says which finding.
///
/// The exit status alone does not pin this: two schemas under one key can fail
/// the schema check on their own account, so an exit of 1 is equally consistent
/// with the duplicate going unreported. The kind in the output tells the two
/// apart. `a_clean_registry_does_not` is the control, over the same fixture with
/// the key declared once.
#[test]
fn a_namespace_key_declared_twice_fails_the_command() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    let config = root.join("mock/mockspace.toml");
    let once = fs::read_to_string(&config).unwrap();
    write(
        &config,
        &format!("{once}\n[[registry.namespace]]\nkey = \"spike\"\ntitle = \"Spikes again\"\n"),
    );
    let out = common::mockspace()
        .current_dir(root.join("mock"))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("duplicate-namespace-key"),
        "the run failed, and not for the duplicate key, so the duplicate went unreported:\n{text}"
    );
}

/// A registry file that does not parse fails the command, and the run names the file and the line
/// its read stopped on. `a_clean_registry_does_not` is the control, over the same fixture without
/// the broken file.
#[test]
fn a_file_that_does_not_parse_fails_the_command_naming_it() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    write(
        &root.join("mock/registry/broken.toml"),
        "[[spike]]\nid = \"second\"\nquestion = \"never closed\n",
    );
    let out = common::mockspace()
        .current_dir(root.join("mock"))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    let line = text
        .lines()
        .find(|l| l.contains("[unreadable-source]"))
        .unwrap_or_else(|| panic!("no unreadable-source finding:\n{text}"));
    // `  ERROR [unreadable-source] <registry>/broken.toml:3: not read: <why>`, the place once
    let (head, why) = line
        .split_once("/registry/broken.toml:3: not read: ")
        .unwrap_or_else(|| panic!("not printed as ERROR [kind] file:line: message: {line}"));
    assert!(
        head.starts_with("  ERROR [unreadable-source] /") && !head[1 ..].contains(": "),
        "not printed as ERROR [kind] file:line: message: {line}"
    );
    assert!(
        !why.contains("broken.toml") && !why.is_empty(),
        "the place stands twice, or the reason is gone: {line}"
    );
}

#[test]
fn a_clean_registry_does_not() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), false);
    assert_eq!(
        run(tmp.path()),
        Some(0),
        "the control: without this passing, the test above is equally consistent \
         with a binary that fails on every registry"
    );
}

/// Every check of a row is the reader's, so the gate needs no validator installed: with no
/// `taplo` on PATH a sound registry passes and a lying one fails, as they do with it.
///
/// Until the reader typed rows, the shape of a row was held by `taplo` alone, and a run without
/// it could not check and had to fail; that run now checks.
#[test]
fn the_gate_holds_a_registry_with_no_validator_installed() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), false);
    assert_eq!(
        run_without_taplo(tmp.path()),
        Some(0),
        "the control: a sound registry passes with no validator"
    );
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    fixture(tmp.path(), true);
    assert_eq!(
        run_without_taplo(tmp.path()),
        Some(1),
        "a registry the reader refuses fails with no validator"
    );
}

#[test]
fn a_project_with_no_registry_does_not_need_the_tool() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    common::git_init(root);
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    // No `[[registry.namespace]]`: nothing here has a row shape to verify.
    write(
        &root.join("mock/mockspace.toml"),
        "project_name = \"fixture\"\ncrate_prefix = \"fixture\"\n",
    );
    assert_eq!(
        run_without_taplo(root),
        Some(0),
        "the control: gating an absent tool must not reach a project that \
         declares no namespaces, or every consumer pays for a feature it does not use"
    );
}

/// The case that separates the rows guard from a namespace guard.
///
/// `a_project_with_no_registry_does_not_need_the_tool` has neither namespaces
/// nor rows, so it passes on either reading and names the wrong one. This
/// declares a namespace and writes no rows: under a namespace guard it would
/// fail, under the rows guard it must not. Verified by hand when the guard was
/// written, and committed so nobody does that again.
#[test]
fn namespaces_with_no_rows_have_no_shape_to_verify() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    common::git_init(root);
    write(
        &root.join("mock/Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write(
        &root.join("mock/mockspace.toml"),
        r#"project_name = "fixture"
crate_prefix = "fixture"

[[registry.namespace]]
key = "spike"
title = "Spikes"
description = "A focused implementation that answers a question."
"#,
    );
    // Declared, and deliberately empty: no registry directory at all.
    assert_eq!(
        run_without_taplo(root),
        Some(0),
        "a namespace with no rows has nothing whose shape could be unverified, \
         so the absent tool must not gate it"
    );
}

/// A reference that resolves to nothing fails the command.
///
/// The design puts dangling reference and duplicate identifier on one rung, both errors, both
/// "because both mean the registry is lying". It is the finding `unresolved-reference`, with its
/// file and line, and it fails a plain run as it fails the commit gate and the push gate, which
/// `registry_unresolved_reference_gate` holds.
///
/// The control is the same document with the reference pointing at a row that exists. Without it,
/// this passes for any binary that fails on every document.
#[test]
fn a_reference_to_no_row_fails_the_command() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    write(
        &root.join("mock/PROJECT.md.tmpl"),
        "# fixture\n\nSee {{ reg::spike::no_such_row }} for the answer.\n",
    );
    // A template git does not track is not read for references.
    common::git_in_dir(root, &["add", "-A"]);
    let (code, err) = run_printing(root);
    assert_eq!(
        code,
        Some(1),
        "a reference resolving to nothing is rendered literally and must fail, because it looks \
         checked and is not: {err}"
    );
    assert!(
        err.contains("ERROR [unresolved-reference]") && err.contains("PROJECT.md.tmpl:3"),
        "a reference resolving to nothing must be said, with its file and line: {err}"
    );
}

#[test]
fn a_reference_to_a_row_that_exists_does_not() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    write(
        &root.join("mock/PROJECT.md.tmpl"),
        "# fixture\n\nSee {{ reg::spike::first_one }} for the answer.\n",
    );
    assert_eq!(
        run(root),
        Some(0),
        "the control: a reference that resolves must not be reported, or the \
         arm above passes for a binary that fails on every document"
    );
}

/// An unsubstituted placeholder is not a dangling reference.
///
/// Both survive as literal braces in the output, and only one is a lie about
/// the registry. `{{ reg::spike::nope }}` names a row that does not exist;
/// `{{abi_count}}` is a template placeholder that resolved to nothing because
/// the project has nothing to count.
///
/// The first version of this gate treated them alike and failed a real repo
/// whose own config says a project with no packages is ordinary, over fifteen
/// placeholders in one document. Caught by running against a consumer rather
/// than a fixture, which is why this arm exists.
#[test]
fn an_unsubstituted_placeholder_does_not_fail_the_command() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    write(
        &root.join("mock/PROJECT.md.tmpl"),
        "# fixture\n\nThere are {{abi_count}} of them, in {{architecture_table}}.\n",
    );
    assert_eq!(
        run(root),
        Some(0),
        "a placeholder with nothing to substitute is an ordinary state and must \
         not be reported as the registry lying"
    );
}

/// The discriminating pair: same document, one of each. The reference is said and the placeholder
/// is not.
#[test]
fn a_reference_beside_a_placeholder_still_fails() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    fixture(root, false);
    write(
        &root.join("mock/PROJECT.md.tmpl"),
        "# fixture\n\n{{abi_count}} of them, see {{ reg::spike::no_such_row }}.\n",
    );
    common::git_in_dir(root, &["add", "-A"]);
    let (code, err) = run_printing(root);
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("[unresolved-reference]") && err.contains("no_such_row"),
        "the reference must still be said when a placeholder sits beside it: {err}"
    );
    assert!(
        !err.lines()
            .any(|l| l.contains("[unresolved-reference]") && l.contains("abi_count")),
        "the placeholder was taken for a reference: {err}"
    );
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "common/ambient.rs"]
mod ambient;
