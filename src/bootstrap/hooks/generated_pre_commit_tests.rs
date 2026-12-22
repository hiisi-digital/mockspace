//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::process::Command;

use super::*;

/// A real git repository with the generated hook in it, run for real.
///
/// Asserting on the generated text would pass for a script that never runs,
/// which is the defect being fixed: the hook was syntactically fine and
/// exited 0 before reaching anything.
fn run_hook(stage: &[(&str, &str)], mock_rel: &str) -> String {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.invalid"]);
    git(&["config", "user.name", "t"]);
    for (path, body) in stage {
        let p = root.join(path);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&p, body).unwrap();
        git(&["add", path]);
    }
    let hook = root.join("hook.sh");
    fs::write(
        &hook,
        gen_pre_commit(
            mock_rel,
            &HookLayout::of(&["crates"]),
            &root.join("no-user-hook"),
        ),
    )
    .unwrap();
    let out = Command::new("bash")
        .arg(&hook)
        .current_dir(root)
        // the hook runs `cargo mock`, which writes the durable hooks under the
        // home it is given, and this test is not about them
        .env("HOME", root)
        .env_remove("XDG_CONFIG_HOME")
        .env("MOCKSPACE_VERBOSE", "1")
        .output()
        .expect("bash runs");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The discriminator: the line the hook prints once it has decided to run.
const ENTERED: &str = "mockspace changes detected";

#[test]
fn a_staged_config_at_the_repository_root_enters_the_gate() {
    let out = run_hook(&[("mockspace.toml", "project_name = \"x\"\n")], "mock");
    assert!(
        out.contains(ENTERED),
        "`mockspace.toml` at the repository root is the design surface once \
         relocated, and a commit changing a field type there invalidates \
         every registry row at once. The hook matched only paths under the \
         mock directory, so this was the one commit that ran no validation. \
         Hook said:\n{out}"
    );
}

#[test]
fn a_staged_config_inside_the_mock_directory_enters_the_gate() {
    let out = run_hook(&[("mock/mockspace.toml", "project_name = \"x\"\n")], "mock");
    assert!(out.contains(ENTERED), "hook said:\n{out}");
}

/// The control. Without it the two above are equally consistent with a hook
/// that enters the gate for every commit, which guards nothing and would
/// make every unrelated commit pay for a build.
#[test]
fn a_commit_touching_nothing_of_the_surface_exits_early() {
    let out = run_hook(&[("src/unrelated.rs", "fn main() {}\n")], "mock");
    assert!(
        !out.contains(ENTERED),
        "work outside the design surface passes untouched, or the two arms \
         above establish nothing. Hook said:\n{out}"
    );
}

/// What the hook printed about the mode it chose.
const DOC_ONLY: &str = "(doc-only)";

/// The same staged tree, and what each side of the flag says about it.
///
/// The hook claims `--doc-only` and the engine verifies the claim, so the
/// two answer the same question and have to answer it the same way. They
/// did not: the hook asked which `.rs` files sit under a source directory
/// and the engine asked which `.rs` files exist anywhere under the mock
/// tree, so a staged probe made the two disagree and no commit could
/// satisfy both. They ask the same question now, and every arm below
/// asserts that rather than asserting either answer on its own.
fn both_sides(stage: &[(&str, &str)]) -> (bool, bool) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.invalid"]);
    git(&["config", "user.name", "t"]);
    for (path, body) in stage {
        let p = root.join(path);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&p, body).unwrap();
        git(&["add", path]);
    }
    let hook = root.join("hook.sh");
    fs::write(
        &hook,
        gen_pre_commit(
            "mock",
            &HookLayout::of(&["crates"]),
            &root.join("no-user-hook"),
        ),
    )
    .unwrap();
    let out = Command::new("bash")
        .arg(&hook)
        .current_dir(root)
        .env("MOCKSPACE_VERBOSE", "1")
        .output()
        .expect("bash runs");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let hook_claims_doc_only = printed.contains(DOC_ONLY);
    let mock = root.join("mock");
    let layout = mockspace_lint_rules::src_layout::SrcLayout::new(&mock, &[mock.join("crates")]);
    let engine_allows_doc_only =
        crate::entry::escape_hatch::verify_doc_only(root, "mock", &layout).is_none();
    (hook_claims_doc_only, engine_allows_doc_only)
}

#[test]
fn a_probe_staged_beside_a_doc_change_is_still_doc_only() {
    // The case that refused a merge with nothing wrong with it. Merging a
    // trunk into a branch stages every probe the trunk added, so a round
    // whose own change is one design template could not commit its merge.
    //
    // A probe is not source to either phase gate: both ask `SrcLayout`, and
    // `research/` is not a declared source directory. So the commit is
    // doc-only and both sides say so.
    let (hook, engine) = both_sides(&[
        ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
        ("mock/research/p01/probe.rs", "fn p() {}\n"),
    ]);
    assert!(hook, "a probe is not source to any gate, so the flag holds");
    assert_eq!(
        hook, engine,
        "the hook claims the flag and the engine verifies the claim, so the \
         two answer the same question about the same tree"
    );
}

#[test]
fn a_tool_staged_beside_a_doc_change_is_still_doc_only() {
    // The same reading one directory over. `tools/` is not a declared source
    // directory either. `lints/` is a shared input and runs everything, which
    // the arms in `hooks_src_dirs_tests` pin.
    let (hook, engine) = both_sides(&[
        ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
        ("mock/tools/a-tool/src/lib.rs", "fn t() {}\n"),
    ]);
    assert!(hook, "a tool is not source to any gate");
    assert_eq!(hook, engine, "the two sides disagree about the same tree");
}

/// The control that stops the two above from passing against a flag that is
/// claimed for everything, which would skip source lints on staged source
/// and is the one thing it must never do.
#[test]
fn crate_source_staged_is_not_doc_only() {
    let (hook, engine) = both_sides(&[
        ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
        ("mock/crates/foo/src/lib.rs", "fn x() {}\n"),
    ]);
    assert!(!hook, "source under a declared source directory is source");
    assert_eq!(hook, engine, "the two sides disagree about the same tree");
}

/// And the other end: a doc change alone is what the flag exists for.
#[test]
fn a_doc_change_alone_is_doc_only() {
    let (hook, engine) = both_sides(&[("mock/crates/foo/DESIGN.md.tmpl", "x\n")]);
    assert!(hook, "the flag exists for exactly this commit");
    assert_eq!(hook, engine, "the two sides disagree about the same tree");
}

/// The hook and the engine agree on a declared source directory other than
/// `crates`.
///
/// `src_dirs` defaults to `crates`, and every repository here leaves it
/// alone, so a hook that wrote `crates/` as a literal and the engine's
/// declared layout asked one question in practice. They stopped agreeing the
/// moment a project declared another source directory: the hook claimed
/// `--doc-only` over source under it and the guard refused, the deadlock the
/// default case had already lost. The hook is now generated from the
/// declaration, so both read the same list.
///
/// `changelist_lock` and `changelist_required` both carry arms over
/// `["crates", "libs"]`, so the shape is real rather than hypothetical.
#[test]
fn the_hook_and_the_engine_agree_on_a_declared_source_directory_outside_crates() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.invalid"]);
    git(&["config", "user.name", "t"]);
    for (path, body) in [
        ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
        ("mock/libs/bar/src/lib.rs", "fn b() {}\n"),
    ] {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, body).unwrap();
        git(&["add", path]);
    }
    let hook = root.join("hook.sh");
    fs::write(
        &hook,
        gen_pre_commit(
            "mock",
            &HookLayout::of(&["crates", "libs"]),
            &root.join("no-user-hook"),
        ),
    )
    .unwrap();
    let out = Command::new("bash")
        .arg(&hook)
        .current_dir(root)
        .env("MOCKSPACE_VERBOSE", "1")
        .output()
        .expect("bash runs");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        printed.contains("crates: bar,foo"),
        "the hook found both crates through the declared directories, and \
         an early exit prints nothing: {printed}"
    );
    let hook_claims_doc_only = printed.contains(DOC_ONLY);

    // The project declares both, which is what makes `mock/libs/bar/src`
    // source and what the hook has no way to learn.
    let mock = root.join("mock");
    let layout = mockspace_lint_rules::src_layout::SrcLayout::new(&mock, &[
        mock.join("crates"),
        mock.join("libs"),
    ]);
    let engine_allows_doc_only =
        crate::entry::escape_hatch::verify_doc_only(root, "mock", &layout).is_none();

    assert_eq!(
        hook_claims_doc_only, engine_allows_doc_only,
        "the hook claims the flag and the guard verifies the claim, so the two \
         answer the same question about the same tree"
    );
}

/// Source under a declared directory and nothing under `crates/` is scoped
/// to its own crate.
///
/// `CHANGED_CRATES` is built from the declaration, so the crate is found, the
/// hook does not take the `infrastructure-only` branch, and the crate lints
/// run over the source that was staged. Scoping it to `infra` would not fail
/// anything: green is what that looks like, so the arm asserts the crate
/// named and the branch not taken.
#[test]
fn source_under_a_declared_directory_alone_is_scoped_to_its_crate() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.invalid"]);
    git(&["config", "user.name", "t"]);
    // Nothing under `crates/`, which is the whole of the case. Anything
    // under `mock/` puts the hook past its own early exit, so one source
    // file is the entire fixture.
    {
        let (path, body) = ("mock/libs/bar/src/lib.rs", "fn b() {}\n");
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, body).unwrap();
        git(&["add", path]);
    }
    let hook = root.join("hook.sh");
    fs::write(
        &hook,
        gen_pre_commit(
            "mock",
            &HookLayout::of(&["crates", "libs"]),
            &root.join("no-user-hook"),
        ),
    )
    .unwrap();
    let out = Command::new("bash")
        .arg(&hook)
        .current_dir(root)
        .env("MOCKSPACE_VERBOSE", "1")
        .output()
        .expect("bash runs");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    assert!(
        printed.contains("crates: bar"),
        "the hook found the crate through the declared directory, and an early \
         exit prints nothing: {printed}"
    );
    assert!(
        !printed.contains("infrastructure-only"),
        "staged source scoped to `infra`, so no crate lint ran over it: {printed}"
    );
}
