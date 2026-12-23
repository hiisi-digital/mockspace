//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repo-side gate: durable hooks, activation, and custom-lint discovery.
//!
//! The launcher (`mock` / `cargo-mock`) is the sole entry to mockspace; it
//! plants the gate before the engine builds, and the engine keeps it current
//! through [`ensure_gate`]. The `build.rs` bootstrap, the `.cargo` alias and
//! the generated proxy crate are gone; [`bootstrap_from_buildscript`] remains
//! only as a tombstone that fails the build with the migration steps.
//!
//! # Hook model
//!
//! The gate writes nothing into `.git/hooks/`. Those are the repository's own
//! hooks, whatever tool put them there, and they run: with or without
//! mockspace, where the gate passes. (The data refs' own commands write two
//! hooks there and move a hook of the person's aside, see `data_refs::hook`.)
//! A generated hook runs mockspace validation first and then the repository's
//! `.git/hooks/<name>`, with the same arguments and the same stdin, and never
//! past a refusal; the durable gate does the same on the passes it takes
//! itself. That holds where the gate has `core.hooksPath`. Where git-shook has
//! it, a hook it adopted runs as its first entry, ahead of the gate's, so a
//! refusal does not stop it. Every run keeps the gate current, and a run that
//! finds it current writes nothing and says nothing. Activation is reversible
//! (`cargo mock activate` / `deactivate` drive `core.hooksPath`);
//! deactivated, git falls back to the repository's hooks as if mockspace was
//! never there.
//!
//! # Custom lints
//!
//! In-tree lint files under `{mock_dir}/lints/` and external packs declared
//! under `[lint-crates]` in `mockspace.toml` are discovered here and compiled
//! by the engine into one cdylib (see `custom_lints`).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use mockspace_manifest::write_executable;

mod follow_up_hooks;
pub(crate) use follow_up_hooks::*;
mod driver_script;
mod follow_up_commit;
pub(crate) use follow_up_commit::*;
mod registry_driver;
pub(crate) use registry_driver::*;
mod round_driver;
pub(crate) use round_driver::*;
mod append_driver;
pub(crate) use append_driver::*;
mod lockfile_driver;
pub(crate) use lockfile_driver::*;
mod history_driver;
pub(crate) use history_driver::*;
mod merge_driver;
pub(crate) use merge_driver::*;
mod driver_table;
pub(crate) use driver_table::*;
#[cfg(test)]
mod driver_scope_tests;
mod gitignore;
pub(crate) use gitignore::*;
mod shook;
/// The name of the gate's entry in git-shook, for a generated hook that looks for it.
pub(crate) use shook::NAME as SHOOK_ENTRY;
/// The gate registered with git-shook, for the data refs' monitor that hands the hooks to it.
pub(crate) use shook::register as register_gate_with_shook;
#[cfg(test)]
pub(crate) use shook::{register_with as register_gate_with_shook_on, test_shook_dir};
mod activate;
pub(crate) use activate::activate_with;
pub use activate::{activate, deactivate, is_active};
#[cfg(test)]
mod activate_roundtrip_tests;
#[cfg(test)]
mod ensure_gate_quiet_tests;
mod lints;
pub(crate) use lints::*;
mod hooks;
pub(crate) use hooks::*;
mod durable;
pub(crate) use durable::*;
#[cfg(test)]
mod gitignore_tests;
#[cfg(test)]
mod hooks_foreign_file_tests;
#[cfg(test)]
mod hooks_gate_quiet_tests;
#[cfg(test)]
mod hooks_identity_tests;
#[cfg(test)]
mod hooks_kept_ours_refusal_tests;
#[cfg(test)]
mod hooks_lint_packs_tests;
#[cfg(test)]
mod hooks_push_verdict_tests;
#[cfg(test)]
mod hooks_refusal_names_tests;
#[cfg(test)]
mod hooks_rows_gate_tests;
#[cfg(test)]
mod hooks_src_dirs_branch_tests;
#[cfg(test)]
mod hooks_src_dirs_delete_tests;
#[cfg(test)]
mod hooks_src_dirs_move_tests;
#[cfg(test)]
mod hooks_src_dirs_nuke_tests;
#[cfg(test)]
mod hooks_src_dirs_tests;
#[cfg(test)]
mod hooks_src_dirs_workspace_tests;
#[cfg(test)]
mod lint_crates_tests;

/// Marker in generated hooks for identification and versioning.
const MANAGED_MARKER: &str = "# mockspace-managed";

use mockspace_manifest::gate::HOOK_VERSION;

/// Hook names that mockspace generates.
const HOOK_NAMES: &[&str] = &["pre-commit", "pre-push", "commit-msg"];

/// The hooks that follow an event and never block. See
/// [`mockspace_manifest::gate::FOLLOW_UP_HOOKS`].
use mockspace_manifest::gate::{CHAIN_HOOKS, FOLLOW_UP_HOOKS};

// ──────────────────────────────────────────────────────────────────────
// Public API
// ──────────────────────────────────────────────────────────────────────

/// The retired `build.rs` bootstrap entry, kept only to fail with guidance.
///
/// The launcher is the sole entry now. A silent no-op here would leave a
/// repo believing it is gated while nothing installed anything, so this
/// fails the build and names the migration. Per the anomalous-state rule:
/// error, inform, guide; never silently degrade.
pub fn bootstrap_from_buildscript() {
    eprintln!(
        "mockspace: the build.rs bootstrap is removed. Migrate to the launcher:\n\
         \n\
         1. install it once per machine:\n\
            cargo install --git https://github.com/hiisi-digital/mockspace.git cargo-mock\n\
         2. pin the engine in the repo's root mockspace.toml:\n\
            mockspace_version = \"<release>\"   # or mockspace_branch = \"dev\"\n\
         3. delete the build.rs call to bootstrap_from_buildscript and the\n\
            [build-dependencies] mockspace entry that carried it, and remove any\n\
            legacy `mock = ...` alias from .cargo/config.toml\n\
         \n\
         then run `mock` from the repo; the launcher plants the gate itself."
    );
    std::process::exit(1);
}

/// The slim, launcher-era setup the engine runs for a call that is work (see
/// [`mockspace_manifest::call`]),
/// replacing what the `build.rs` bootstrap did: write the generated
/// validator, ensure the durable hooks that delegate to it, point
/// `core.hooksPath` (with no user involvement), and keep `target/`
/// gitignored. None of the dissolved plumbing (proxy, `.cargo` alias,
/// launcher self-install, build-cache guard).
///
/// Best-effort and quiet: setup failures never block the command the user
/// actually ran. Idempotent and cheap on the common path (fingerprint-guarded
/// hook writes, a single `git config` read).
pub fn ensure_gate(
    repo_root: &Path,
    mock_dir: &Path,
    src_dirs: &[PathBuf],
    nuke_marker: &str,
    config_path: &Path,
) {
    ensure_gate_in(
        repo_root,
        mock_dir,
        src_dirs,
        nuke_marker,
        config_path,
        None,
        &mut |line| {
            eprintln!("{line}");
        },
    );
}

/// Whether a line a hook writer reports is one the run says: what it could not do or left alone,
/// never what it wrote. A run that finds the hooks current has none of the first kind.
pub(crate) fn reports_what_was_not_done(action: &str) -> bool {
    action.contains("left as it is")
        || action.starts_with("could not ")
        || action.starts_with("failed to ")
}

/// [`ensure_gate`], with `on_path` put at the front of the `PATH` of the `git shook` it asks, and
/// every line it would print handed to `say`.
///
/// A run that finds the hooks current writes nothing and hands `say` nothing. A hook file that is
/// not the engine's stands as it is and is said on every run, since remembering that it was said
/// would be a write and the gate is not whole while it stands.
pub(crate) fn ensure_gate_in(
    repo_root: &Path,
    mock_dir: &Path,
    src_dirs: &[PathBuf],
    nuke_marker: &str,
    config_path: &Path,
    on_path: Option<&Path>,
    say: &mut dyn FnMut(&str),
) {
    let mut actions = Vec::new();
    let mut said = 0usize;
    let mut flush = |actions: &Vec<String>, say: &mut dyn FnMut(&str)| {
        for action in actions
            .iter()
            .skip(said)
            .filter(|a| reports_what_was_not_done(a))
        {
            say(action);
        }
        said = actions.len();
    };

    // The engine is the generated validator's only writer now that the
    // build.rs bootstrap is gone. The durable hook delegates to this
    // validator and blocks while it is missing, telling the user to run
    // `cargo mock`; if that run did not materialise the validator, the
    // guidance would loop forever.
    ensure_generated_hooks(
        repo_root,
        mock_dir,
        src_dirs,
        nuke_marker,
        config_path,
        &mut actions,
    );
    flush(&actions, say);

    // Generated files merge without conflict: the driver `.gitattributes` names
    // lives in the clone's config, so it is registered with the hooks.
    if std::env::var("MOCKSPACE_NO_AUTO_ACTIVATE").is_err() {
        register_all_drivers(&ConfigTarget::Clone(repo_root), &mut actions);
        flush(&actions, say);
    }

    // Opt-out for CI and sandboxed environments where git config edits are
    // unwanted. The hooks above still get written (they are inert files) and
    // the gitignore stays maintained; only the `git config` activation is
    // skipped.
    if std::env::var("MOCKSPACE_NO_AUTO_ACTIVATE").is_ok() {
        ensure_gitignore(repo_root, &mut actions);
        flush(&actions, say);
        return;
    }

    let target = hooks_path_target(mock_dir);
    let want = target.to_string_lossy();
    let current = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["config", "--local", "core.hooksPath"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    if current
        .as_deref()
        .is_some_and(|p| shook::is_shook_path(repo_root, p))
    {
        // git-shook holds the key: the gate is an entry of its, current when the
        // manifest names this run's hooks and the entries exist
        if !shook::is_registered(repo_root, &target) {
            // said, not dropped: a failed registration leaves the clone ungated
            if let Err(e) = activate_with(repo_root, mock_dir, on_path, &mut |l| {
                say(&format!("--- gate: {l} ---"))
            }) {
                say(&format!(
                    "--- gate: NOT registered with git-shook, this clone is ungated: {e} ---"
                ));
            }
        } else {
            ensure_durable_hooks(&mut actions);
        }
    } else if current.as_deref() != Some(want.as_ref()) || shook::runs(repo_root, on_path) {
        // not pointing at the durable gate yet, or pointing at it where git-shook
        // runs and so should hold the key: activate (also (re)writes the durable
        // hooks and records the mock-dir locator).
        let _ = activate_with(repo_root, mock_dir, on_path, &mut |l| {
            say(&format!("--- gate: {l} ---"))
        });
    } else {
        // already active: just keep the hook content current.
        ensure_durable_hooks(&mut actions);
    }
    flush(&actions, say);
    ensure_gitignore(repo_root, &mut actions);
    flush(&actions, say);
}

/// Where `core.hooksPath` should point: the durable home dir when a
/// config home exists, otherwise the generated (non-durable) dir. The
/// single source of truth, so `activate` and `ensure_gate` agree.
fn hooks_path_target(mock_dir: &Path) -> PathBuf {
    // The durable dir only when it actually exists (was created by
    // `ensure_durable_hooks`). Resolvable-but-unwritable must fall back to
    // the generated dir, and `activate` must make the same choice, or
    // `ensure_gate` would re-activate every run chasing a target `activate`
    // never set.
    match durable_hooks_dir() {
        Some(d) if d.exists() => d,
        _ => generated_hooks_dir(mock_dir),
    }
}

/// The common git directory: `.git` in a clone, and in a linked worktree the
/// clone's `.git` that the worktree's own `.git/worktrees/<name>` points back
/// at through its `commondir` file. The hooks the generated scripts chain to
/// live there, since git reads a worktree's hooks from the common directory,
/// and the worktree's own has none.
pub(crate) fn resolve_git_dir(repo_root: &Path) -> PathBuf {
    let git_path = repo_root.join(".git");
    if git_path.is_file() {
        // Worktree: .git file contains "gitdir: <path>"
        if let Ok(content) = fs::read_to_string(&git_path)
            && let Some(gitdir) = content.trim().strip_prefix("gitdir: ")
        {
            let gitdir = PathBuf::from(gitdir.trim());
            // and that directory names the common one, relative to itself
            if let Ok(common) = fs::read_to_string(gitdir.join("commondir")) {
                let common = gitdir.join(common.trim());
                return common.canonicalize().unwrap_or(common);
            }
            return gitdir;
        }
    }
    git_path
}

fn content_fingerprint(content: &str) -> u64 {
    let mut hash: u64 = 5381;
    for byte in content.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
    }
    hash
}

#[cfg(test)]
mod git_dir_tests {
    use super::*;

    fn run(cwd: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(cwd)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn a_linked_worktree_resolves_to_the_clones_git_dir_where_the_hooks_are() {
        let clone = mockspace_manifest::scratch::tempdir().unwrap();
        run(clone.path(), &["init", "-q", "-b", "main"]);
        fs::write(clone.path().join("f"), "x").unwrap();
        run(clone.path(), &["add", "f"]);
        run(clone.path(), &["commit", "-qm", "one"]);
        let wt = mockspace_manifest::scratch::tempdir().unwrap();
        run(clone.path(), &[
            "worktree",
            "add",
            "-q",
            wt.path().to_str().unwrap(),
            "-b",
            "side",
        ]);
        let expect = clone.path().canonicalize().unwrap().join(".git");
        assert_eq!(resolve_git_dir(clone.path()), clone.path().join(".git"));
        let from_wt = resolve_git_dir(wt.path());
        assert_eq!(from_wt, expect, "the worktree's hooks are the clone's");
        assert!(
            !from_wt.to_string_lossy().contains("worktrees"),
            "{}",
            from_wt.display()
        );
    }
}
