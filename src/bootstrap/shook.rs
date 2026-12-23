//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The gate registered with git-shook instead of taking `core.hooksPath`.
//!
//! Where a repository's `core.hooksPath` is git-shook's, the key is already
//! somebody's dispatcher, and replacing it would drop every other tool chained
//! on it. The gate then goes in as one more entry: a manifest in the clone's own
//! `shook/manifests/` directory naming the durable hooks, which git-shook reads
//! beside the tracked ones. The manifest sits in the git directory because the
//! durable hooks' absolute path is per machine and a tracked `shook.toml` would
//! carry one machine's home directory to every other.

use mockspace_manifest::gate::{CHAIN_HOOKS, FOLLOW_UP_HOOKS, HOOK_NAMES};

use super::*;

/// The name the manifest, and so each registered entry, answers to. git-shook runs
/// an event's entries sorted by name and stops at the first refusal, and the gate
/// refuses before anything else has run: another tool's entry, which may post a
/// status, and `00-existing`, the repository's own hook that git-shook adopted. The
/// one `0` sorts ahead of every name that begins with `00-`.
pub(crate) const NAME: &str = "0-mockspace";

/// The name the gate was registered under before. An entry left under it would run
/// the gate a second time, after the repository's own hook.
const FORMER_NAME: &str = "00-mockspace";

/// Whether a recorded `core.hooksPath` is this clone's own git-shook hooks
/// directory, the exact `<common-git-dir>/shook/hooks` git-shook writes. A
/// spelling that merely ends the same way, a tracked `tools/shook/hooks` or
/// another clone's, is somebody else's key and is not claimed.
pub(crate) fn is_shook_path(repo_root: &Path, path: &str) -> bool {
    let recorded = Path::new(path.trim().trim_end_matches('/'));
    let ours = shook_dir(repo_root).join("hooks");
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    recorded.is_absolute() && canon(recorded) == canon(&ours)
}

fn shook_dir(repo_root: &Path) -> PathBuf {
    resolve_git_dir(repo_root).join("shook")
}

fn manifest_path(repo_root: &Path) -> PathBuf {
    manifest_of(repo_root, NAME)
}

fn manifest_of(repo_root: &Path, name: &str) -> PathBuf {
    shook_dir(repo_root)
        .join("manifests")
        .join(format!("{name}.toml"))
}

/// The files a registration under `name` leaves: its manifest and an entry for each event.
fn files_of(repo_root: &Path, name: &str) -> Vec<PathBuf> {
    let entries = shook_dir(repo_root).join("entries");
    std::iter::once(manifest_of(repo_root, name))
        .chain(events().map(|e| entries.join(e).join(name)))
        .collect()
}

fn events() -> impl Iterator<Item = &'static str> {
    HOOK_NAMES
        .iter()
        .chain(FOLLOW_UP_HOOKS)
        .chain(CHAIN_HOOKS)
        .copied()
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The manifest that runs each durable hook in `hooks_dir` at its event. Git's
/// own arguments are appended by the dispatcher, which is what the hooks read.
pub(crate) fn manifest_text(hooks_dir: &Path) -> String {
    let mut out = format!("name = {}\n", quote(NAME));
    for event in events() {
        let hook = hooks_dir.join(event);
        out.push_str(&format!(
            "\n[hooks.{event}]\nrun = [{}]\n",
            quote(&hook.to_string_lossy())
        ));
    }
    out
}

/// Whether the gate is registered with git-shook and current for `hooks_dir`, under
/// its name and no other.
pub(crate) fn is_registered(repo_root: &Path, hooks_dir: &Path) -> bool {
    let manifest_current = fs::read_to_string(manifest_path(repo_root))
        .map(|t| t == manifest_text(hooks_dir))
        .unwrap_or(false);
    manifest_current
        && !files_of(repo_root, FORMER_NAME).iter().any(|f| f.exists())
        && events().all(|e| {
            shook_dir(repo_root)
                .join("entries")
                .join(e)
                .join(NAME)
                .is_file()
        })
}

/// Whether the gate has a manifest in this clone, whichever hooks it names.
pub(crate) fn has_manifest(repo_root: &Path) -> bool {
    manifest_path(repo_root).is_file()
}

/// Whether the gate is registered and git-shook holds the key: the manifest is
/// there, `core.hooksPath` is git-shook's, and an entry exists for every event.
/// A manifest alone is a declaration, not a gate.
pub(crate) fn is_live(repo_root: &Path, hooks_path: Option<&str>) -> bool {
    has_manifest(repo_root)
        && hooks_path.is_some_and(|p| is_shook_path(repo_root, p))
        && events().all(|e| {
            shook_dir(repo_root)
                .join("entries")
                .join(e)
                .join(NAME)
                .is_file()
        })
}

/// The durable hook git-shook kept as `00-existing` when it first took the key,
/// which is the gate itself and would run beside its own entry. Removed, with
/// the copy under `kept/`; a kept hook that is anybody else's stays.
fn drop_own_kept_hooks(repo_root: &Path) {
    let sd = shook_dir(repo_root);
    for event in events() {
        let entry = sd.join("entries").join(event).join("00-existing");
        let kept = sd.join("kept").join(event);
        let ours = fs::read_to_string(&kept).is_ok_and(|t| t.contains(MANAGED_MARKER));
        if ours {
            let _ = fs::remove_file(&entry);
            let _ = fs::remove_file(&kept);
        }
    }
}

/// `on_path`, where given, put at the front of the child's `PATH`.
fn with_path(cmd: &mut Command, on_path: Option<&Path>) {
    if let Some(dir) = on_path {
        let mut joined = std::ffi::OsString::from(dir);
        joined.push(":");
        joined.push(std::env::var_os("PATH").unwrap_or_default());
        cmd.env("PATH", joined);
    }
}

/// Whether `git shook` runs from `repo_root`, with `on_path` at the front of the
/// child's `PATH`. Asked of git-shook itself, since a script that is on the
/// `PATH` and cannot run is as absent as one that is not there.
pub(crate) fn runs(repo_root: &Path, on_path: Option<&Path>) -> bool {
    let mut git = Command::new("git");
    with_path(&mut git, on_path);
    git.args(["shook", "version"])
        .current_dir(repo_root)
        .stdin(std::process::Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The directory holding the `git-shook` script for a test: `GIT_SHOOK_DIR`, or a
/// `PATH` entry that has it. `None` where it is nowhere, and the test then says so
/// and skips.
#[cfg(test)]
pub(crate) fn test_shook_dir() -> Option<PathBuf> {
    shook_dir_in(std::env::var_os("GIT_SHOOK_DIR"), std::env::var_os("PATH"))
}

/// [`test_shook_dir`] over the two values it reads, so a test can give it others: the
/// directory a variable names comes first, then the entries of a path in their order. No
/// other directory is searched, whatever the machine holds.
#[cfg(test)]
pub(crate) fn shook_dir_in(
    named: Option<std::ffi::OsString>,
    path: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    let named = named.map(PathBuf::from);
    let on_path = path
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    named
        .into_iter()
        .chain(on_path)
        .find(|d| d.join("git-shook").is_file())
}

/// Write the manifest and have git-shook register it. A registration that
/// fails leaves the manifest as it was before the call, so a refusal does not
/// leave a file behind for every later run to trip over.
pub(crate) fn register(repo_root: &Path, hooks_dir: &Path) -> Result<(), String> {
    register_with(repo_root, hooks_dir, None)
}

/// [`register`], with `on_path` put at the front of the child's `PATH`.
pub(crate) fn register_with(
    repo_root: &Path,
    hooks_dir: &Path,
    on_path: Option<&Path>,
) -> Result<(), String> {
    let path = manifest_path(repo_root);
    let prior = fs::read(&path).ok();
    let registered = register_inner(repo_root, hooks_dir, &path, on_path);
    if registered.is_err() {
        match prior {
            Some(text) => {
                let _ = fs::write(&path, text);
            },
            None => {
                let _ = fs::remove_file(&path);
            },
        }
    }
    registered
}

fn register_inner(
    repo_root: &Path,
    hooks_dir: &Path,
    path: &Path,
    on_path: Option<&Path>,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("could not create {}: {e}", parent.display()))?;
    }
    fs::write(path, manifest_text(hooks_dir))
        .map_err(|e| format!("could not write {}: {e}", path.display()))?;
    let mut git = Command::new("git");
    with_path(&mut git, on_path);
    let out = git
        // `--only`, so the `--yes` is consent for the gate's own manifest and
        // not for a tracked `shook.toml` that arrived through a merge and has
        // not been looked at; this runs on any `cargo mock`, not on a person's
        // say-so
        .args(["shook", "install", "--yes", "--only", NAME])
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("git shook could not run: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git shook install failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    drop_own_kept_hooks(repo_root);
    // after the new one is there, so the gate is never without an entry
    take_out(repo_root, FORMER_NAME)?;
    if !is_registered(repo_root, hooks_dir) {
        return Err(
            "git shook install ran and the gate is still not registered; see `git shook doctor`"
                .to_string(),
        );
    }
    Ok(())
}

/// Take the gate out of git-shook: the manifest and the entries it registered.
/// Everything else registered stays, which is the point of being an entry.
pub(crate) fn unregister(repo_root: &Path) -> Result<(), String> {
    take_out(repo_root, NAME)?;
    take_out(repo_root, FORMER_NAME)
}

/// Remove what a registration under `name` left.
fn take_out(repo_root: &Path, name: &str) -> Result<(), String> {
    for file in files_of(repo_root, name) {
        if file.exists() {
            fs::remove_file(&file)
                .map_err(|e| format!("could not remove {}: {e}", file.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "shook_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "shook_chain_tests.rs"]
mod chain_tests;

#[cfg(test)]
#[path = "shook_activate_tests.rs"]
mod activate_tests;

#[cfg(test)]
#[path = "shook_gate_refusal_tests.rs"]
mod gate_refusal_tests;

#[cfg(test)]
#[path = "shook_refusal_own_hook_tests.rs"]
mod refusal_own_hook_tests;
