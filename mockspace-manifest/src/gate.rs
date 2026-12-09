//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The durable gate's script bodies and installer, shared by the launcher and
//! the engine.
//!
//! # Why the launcher needs these
//!
//! The gate used to be installed only by the engine, on invocation. That leaves a
//! window nothing covers: if the *engine* cannot run, nothing is installed. And
//! the engine has real reasons not to run. Its build can fail on a bad pin, on a
//! network outage, or on a compile error in the pinned revision; and it can fail
//! on the repo's own contents, which is not hypothetical, since a workspace with
//! no members made `mock` exit non-zero before it reached any setup.
//!
//! In every one of those cases the repo is left with no gate at all, silently, and
//! the next commit goes unchecked. The launcher runs *before* the engine and
//! cannot fail for any of those reasons, so it plants the gate first. The engine
//! then keeps it current.
//!
//! Living in this crate rather than in either binary is what makes that possible:
//! both already depend on it for the pin schema, and a second copy of the script
//! in the launcher is exactly the drift this arc has been removing.
//!
//! # What the gate does
//!
//! Nothing, by itself. It resolves the repo, then either delegates to the
//! generated per-repo hook or blocks at the configured scope. It carries no
//! policy, because it is machine-global (one body serves every repo on this
//! version) while policy is per-repo.
//!
//! # The repository's own hook runs after it
//!
//! `core.hooksPath` pointing here means git never reads `.git/hooks/` on its
//! own, so whatever another tool installed there would be silent. Every pass
//! through the gate therefore ends by running `.git/hooks/<event>` when one
//! exists and is executable, with the same arguments and, for `pre-push`, the
//! same refs on stdin, and its exit status is the hook's. The generated
//! per-repo hook does the same at its own tail, so the gate chains only on the
//! exits it takes itself: a repository it does not govern, and an uninitialised
//! one whose commit stays outside the design surface. A block never chains:
//! mockspace names nobody and runs nothing past its own refusal.

use std::path::{Path, PathBuf};

use crate::kept_ours::KEPT_OURS_SHELL;

/// The gate's version, keying the durable hooks directory.
///
/// Lives here because the launcher and the engine both install and read the same
/// hooks. Two copies of this number is how a repo ends up with hooks written by
/// one era and wired by another, so there is exactly one.
///
/// Bumping it makes every existing install regenerate, which is why the bump is
/// held until a change is ready to ship rather than done as it is developed.
pub const HOOK_VERSION: u32 = 3;

/// The hooks a repo's gate consists of.
pub const HOOK_NAMES: &[&str] = &["pre-commit", "pre-push", "commit-msg"];

// The hooks that follow an event live beside their script, in `follow_up`.
pub use crate::follow_up::FOLLOW_UP_HOOKS;
// The hooks that only pass an event on to the repository's own live in `chain`.
pub use crate::chain::{CHAIN_HOOKS, chain_hook};
use crate::follow_up::{CAN_GENERATE_SHELL, durable_follow_up_hook};

/// Marks a file as generated, so a reader knows not to edit it and the installer
/// knows it may overwrite it.
pub const MANAGED_MARKER: &str = "# mockspace-managed";

/// The durable hooks directory for a given hook version.
///
/// Under the user config home, so it survives a `target/` clean. Version-keyed so
/// several mockspace versions coexist without clobbering each other.
#[must_use]
pub fn durable_hooks_dir_from(
    xdg: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
    hook_version: u32,
) -> Option<PathBuf> {
    let base = xdg
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|h| PathBuf::from(h).join(".config")))?;
    Some(
        base.join("mockspace")
            .join(format!("hooks-v{hook_version}")),
    )
}

/// The durable hooks directory, resolved from the process environment.
#[must_use]
pub fn durable_hooks_dir(hook_version: u32) -> Option<PathBuf> {
    durable_hooks_dir_from(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
        hook_version,
    )
}

/// The one shell implementation of mockspace-project discovery.
///
/// Resolves `root`, `cfg`, `mockdir`, `cfgrel` and `mockrel`, then hands over
/// to the repository's own hook through `ms_chain` when the repo is not a
/// mockspace project at all, which is the pass that used to be a bare exit.
/// `ms_chain` is defined by the hook body above this text, since what it
/// replays on stdin differs per event. Also defines `ms_read_key`, which reads
/// a top-level scalar from a `mockspace.toml`.
///
/// Mirrors the launcher's `discover::locate`, including the single-config rule: a
/// repo has exactly one `mockspace.toml`, and more than one is a hard error.
pub const DISCOVERY: &str = r##"# resolve the repo root (MOCK_ROOT wins, else the .git ancestor)
root="${MOCK_ROOT:-}"
if [ -z "$root" ] || [ ! -d "$root" ]; then
    root=$(git rev-parse --show-toplevel 2>/dev/null) || {
        echo "mockspace gate: not inside a git repository." >&2
        exit 1
    }
fi

# Read a top-level scalar key from a mockspace.toml. $1 = file, $2 = key.
# Stops at the first table header, so a same-named key inside a [table] is not
# mistaken for the top-level one.
ms_read_key() {
    [ -f "$1" ] || return 0
    awk -v key="$2" '
        /^[[:space:]]*\[/ { exit }
        $0 ~ "^[[:space:]]*" key "[[:space:]]*=" {
            sub(/^[^=]*=[[:space:]]*/, ""); gsub(/"/, ""); sub(/[[:space:]].*$/, "");
            print; exit
        }' "$1" 2>/dev/null
}

# Locate the one mockspace.toml + the mock dir (root first, then subdirs).
cfg=""; mockdir=""; cfgcount=0; cfglist=""
if [ -f "$root/mockspace.toml" ]; then
    cfgcount=$((cfgcount + 1)); cfglist="${cfglist}  $root/mockspace.toml
"
    cfg="$root/mockspace.toml"
    md=$(ms_read_key "$cfg" mock_dir); [ -z "$md" ] && md="mock"
    mockdir="$root/$md"
fi
for d in "$root"/.*/ "$root"/*/; do
    [ -d "$d" ] || continue
    base=$(basename "$d")
    case "$base" in .|..|.git|target|node_modules) continue ;; esac
    # a repository of its own below this one is governed by its own config and hooks
    [ -e "${d}.git" ] && continue
    if [ -f "${d}mockspace.toml" ]; then
        cfgcount=$((cfgcount + 1)); cfglist="${cfglist}  ${d}mockspace.toml
"
        if [ -z "$cfg" ]; then
            cfg="${d}mockspace.toml"
            md=$(ms_read_key "$cfg" mock_dir); [ -z "$md" ] && md="."
            if [ "$md" = "." ]; then mockdir="${d%/}"; else mockdir="${d%/}/$md"; fi
        fi
    fi
done
if [ "$cfgcount" -gt 1 ]; then
    echo "mockspace gate: found more than one mockspace.toml; a repo must have exactly one. Remove the extras, keep one:" >&2
    printf '%s' "$cfglist" >&2
    exit 1
fi

# Not a mockspace project: the gate governs nothing here, and whatever the
# repository keeps under .git/hooks still runs.
[ -z "$cfg" ] && ms_chain "$@"

mockrel="${mockdir#"$root"/}"
cfgrel="${cfg#"$root"/}"
"##;

/// The shell tail every pass through a hook ends in: the repository's own
/// `.git/hooks/<name>`, when it exists and is executable, with the same
/// arguments, `stdin_replay` piped in ahead of it, and its exit status as the
/// script's. Nothing there is an exit 0. The hooks directory is the common
/// git directory's, asked for by `--git-common-dir`: `--git-path hooks`
/// honours `core.hooksPath` and would answer with the durable directory
/// itself, and `--git-dir` in a linked worktree answers with the worktree's
/// own `.git/worktrees/<name>`, which has no `hooks/` and would read as no
/// hook at all in exactly the seats this workspace works from. A git that
/// cannot say where its directory is fails the hook closed, with the reason
/// on stderr, since a gate that cannot find the repository has not passed.
#[must_use]
pub fn chain_tail(name: &str, stdin_replay: &str) -> String {
    format!(
        r##"{SHOOK_KEEPS}
# The repository's own hook, once the gate has passed: what another tool
# installed under .git/hooks, which git does not read while core.hooksPath
# points elsewhere. Same arguments, same stdin, its exit status.
ms_chain() {{
    # a probe asks only whether a generated hook would run, and runs nothing
    [ -z "${{MOCKSPACE_PROBE:-}}" ] || exit 1
    gitdir=$(git -C "$root" rev-parse --git-common-dir) || {{
        echo "mockspace gate: cannot find the repository's git directory" >&2
        exit 1
    }}
    case "$gitdir" in /*) ;; *) gitdir="$root/$gitdir" ;; esac
    ms_shook_keeps "$gitdir" {name} && exit 0
    own="$gitdir/hooks/{name}"
    [ -x "$own" ] || exit 0
    {stdin_replay}"$own" "$@"
    exit $?
}}
"##
    )
}

/// The shell function every chain defines: whether git-shook's dispatcher is
/// the hooks path and holds the repository's own hook as its `00-existing`
/// entry, which it keeps a copy of when it adopts a clone. Then that entry
/// already runs the hook, and chaining to the original as well would run it
/// twice. The same where git-shook declined to keep a hook because a
/// manifest registers what it does, and recorded a copy of it under `declined/`
/// that still equals the file. Where no copy was kept, because the hook arrived
/// after the adoption, the chain is the only thing that runs it and stays.
///
/// Two questions, one body. `ms_shook_keeps` asks it of `hooks/<hook>`, the file
/// the chain would run. `ms_shook_keeps_chained` asks it of `hooks/<hook>.chained`,
/// where the data refs move the person's hook when they put the engine's in its
/// place: git-shook adopted the person's hook first, so its entry already runs
/// what is now the `.chained` file, and the engine's hook, which runs that file
/// again, must be told not to (`MOCKSPACE_CHAINED_RAN`, see the data refs' hook).
/// The engine's hook itself is still the chain's to run: it holds the copy of
/// the files of an instance, which no entry does.
pub const SHOOK_KEEPS: &str = r##"ms_shook_ran() { # <git-common-dir> <hook> <file the chain would run>
    hp=$(git config --get core.hooksPath 2>/dev/null) || return 1
    [ -n "$hp" ] || return 1
    [ "$(cd "$hp" 2>/dev/null && pwd -P)" = "$(cd "$1/shook/hooks" 2>/dev/null && pwd -P)" ] || return 1
    # the kept copy runs as the entry, so it stands for the original only while
    # it still equals it: a hook adopted from another directory, or edited since,
    # is a different file and the chain is what runs the current one
    if [ -f "$1/shook/entries/$2/00-existing" ] && cmp -s "$1/shook/kept/$2" "$3"; then
        return 0
    fi
    # a hook git-shook left in place because a manifest registers what it does:
    # the copy it recorded equal to the file means the entry already runs it
    [ -f "$1/shook/declined/$2" ] && cmp -s "$1/shook/declined/$2" "$3"
}
ms_shook_keeps() { ms_shook_ran "$1" "$2" "$1/hooks/$2"; }
ms_shook_keeps_chained() { ms_shook_ran "$1" "$2" "$1/hooks/$2.chained"; }"##;

/// The full script for one durable hook.
///
/// Discover, then delegate to the generated per-repo hook when one exists, or
/// block at the repo's configured `uninitialised_blocks` scope when it does not.
/// Every pass ends in the repository's own hook; see [`chain_tail`].
#[must_use]
pub fn durable_hook(name: &str, hook_version: u32) -> String {
    if CHAIN_HOOKS.contains(&name) {
        return chain_hook(name, hook_version);
    }
    if FOLLOW_UP_HOOKS.contains(&name) {
        return durable_follow_up_hook(name, hook_version);
    }
    let stdin_capture = if name == "pre-push" { "PREPUSH_STDIN=$(cat)\n" } else { "" };
    let stdin_replay = if name == "pre-push" { "printf '%s\\n' \"$PREPUSH_STDIN\" | " } else { "" };
    // A file the merge driver left says some generated files were kept from one
    // side on the promise of a regeneration. With no generated hook here to make
    // it, a commit or a push would carry them, so those two refuse.
    //
    // A gate that fires with no generated hook here, while a side is owed, first builds that hook
    // as the follow-up hooks do, and hands over to it, rather than refusing a tree the driver was
    // told would be regenerated. Only `pre-commit` may stage what the build regenerates: the commit
    // that concludes a stopped merge or a squash carries the index, and no follow-up hook runs for
    // it. Any other gate builds without staging, so the record stands for whatever it gates: a
    // merge commit's tree is written before `commit-msg` runs, and a push publishes commits, never
    // the index, so a build that cleared the record there would hide a stale tree.
    let build_flag = if name == "pre-commit" { " --stage" } else { "" };
    let builds = if matches!(name, "pre-commit" | "commit-msg" | "pre-push") {
        format!(
            "{KEPT_OURS_SHELL}{CAN_GENERATE_SHELL}if ms_kept_live && ms_can_generate; then\n    cargo mock --generate-only{build_flag} >&2 2>&1\n    if [ -x \"$generated\" ]; then\n        {stdin_replay}\"$generated\" \"$@\"\n        exit $?\n    fi\nfi\n"
        )
    } else {
        String::new()
    };
    let kept_ours = if matches!(name, "pre-commit" | "pre-push") {
        format!(
            "\n{builds}if ms_kept_live; then\n    echo \"blocked: {name}\" >&2\n    ms_kept_say\n    exit 1\nfi\n\n"
        )
    } else {
        format!("\n{builds}")
    };
    let chain = chain_tail(name, stdin_replay);
    format!(
        r##"#!/usr/bin/env bash
{MANAGED_MARKER}
# mockspace durable gate ({name}), v{hook_version}. Do not edit; rewritten on each
# `mock` run. core.hooksPath points here: invisible to the repo, and it survives a
# target/ clean. Carries no policy: it delegates to the generated per-repo hook
# when mockspace is initialised (building it first where a merge left a side owed and
# `cargo mock` resolves), and blocks at the configured scope when it is not.
set -u
{stdin_capture}
{chain}
{DISCOVERY}
# --- initialised? then the generated per-repo hook owns this ---
generated="$mockdir/target/hooks/{name}"
# the merge driver asks whether this hook would hand over to a generated one in
# this working tree, and a hook that would not is not one that regenerates
if [ -n "${{MOCKSPACE_PROBE:-}}" ]; then
    [ -x "$generated" ]
    exit $?
fi
if [ -x "$generated" ]; then
    {stdin_replay}"$generated" "$@"
    exit $?
fi
{kept_ours}
# --- not initialised: block at the configured scope ---
scope=$(ms_read_key "$cfg" uninitialised_blocks)
[ -z "$scope" ] && scope="surface"

if [ "$scope" != "all" ]; then
    # `surface` scope: only changes to the design surface are the gate's
    # business. Work elsewhere in the repo passes untouched.
    surface=""
    [ -n "$mockrel" ] && surface=$(git diff --cached --name-only --no-renames -- "$mockrel" 2>/dev/null || true)
    if [ -z "$surface" ] && [ -n "$cfgrel" ]; then
        surface=$(git diff --cached --name-only --no-renames -- "$cfgrel" 2>/dev/null || true)
    fi
    [ -z "$surface" ] && ms_chain "$@"
fi

echo "" >&2
echo "BLOCKED: mockspace is not initialised in this repo, so the {name} gate cannot run." >&2
echo "" >&2
echo "  expected the generated hook at:" >&2
echo "    $generated" >&2
echo "" >&2
if [ "$scope" = "all" ]; then
    echo "  scope: all (uninitialised_blocks = \"all\"), so every commit and push" >&2
    echo "  is blocked until mockspace is initialised." >&2
else
    echo "  scope: surface (the default), so this is blocked because it changes" >&2
    echo "  ${{mockrel:-mock}} or the mockspace config. Work outside that passes." >&2
fi
echo "" >&2
echo "  to initialise:  mock" >&2
echo "  if the launcher is missing:  cargo install cargo-mock" >&2
exit 1
"##
    )
}

/// A stable fingerprint of a script, so an unchanged hook is not rewritten.
#[must_use]
pub fn fingerprint(content: &str) -> u64 {
    // FNV-1a: vendored rather than pulled in, since this crate is deliberately
    // dependency-light and the hash only needs to be stable, not strong.
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in content.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Write the durable hooks, skipping any already current.
///
/// Idempotent by fingerprint. Returns the actions taken, for reporting. Every
/// failure is reported rather than raised: a gate that cannot be written is worth
/// telling the user about, but it must not stop the command they actually ran.
pub fn install_durable_hooks(dir: &Path, hook_version: u32) -> Vec<String> {
    let mut actions = Vec::new();
    if let Err(e) = std::fs::create_dir_all(dir) {
        actions.push(format!(
            "could not create the durable hooks dir {}: {e}",
            dir.display()
        ));
        return actions;
    }

    for name in HOOK_NAMES.iter().chain(FOLLOW_UP_HOOKS).chain(CHAIN_HOOKS) {
        let path = dir.join(name);
        let content = durable_hook(name, hook_version);
        let fp_line = format!(
            "{MANAGED_MARKER} v{hook_version} fp:{:016x}",
            fingerprint(&content)
        );

        match std::fs::read_to_string(&path) {
            Ok(current) if current.contains(&fp_line) => continue,
            // somebody else's file at the place of ours is never written over
            Ok(current) if !current.contains(MANAGED_MARKER) => {
                actions.push(format!(
                    "the file at {} is not mockspace's own {name}; left as it is",
                    path.display()
                ));
                continue;
            },
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                actions.push(format!("could not read {}: {e}; left as it is", path.display()));
                continue;
            },
            _ => {},
        }

        let final_content = content.replacen(MANAGED_MARKER, &fp_line, 1);
        if let Err(e) = crate::exec::write_executable(&path, &final_content) {
            actions.push(format!("failed to write the durable {name}: {e}"));
            continue;
        }
        actions.push(format!("wrote the durable {name} to {}", dir.display()));
    }
    actions
}

/// Point the repo's `core.hooksPath` at `dir`, unless it already points somewhere
/// mockspace owns.
///
/// Taking over another tool's hooks without asking is not this gate's business,
/// so a path it does not recognise is left alone and reported.
///
/// **What "owns" means, exactly, because it is narrower than the name suggests**:
/// the path names mockspace, or it ends in `target/hooks`, which is the shape
/// this gate writes. That second half is a heuristic and not a proof of
/// ownership. It was `contains("target/hooks")` and is now a suffix test, which
/// is the difference between matching any path with those characters anywhere in
/// it and matching a path that ends the way ours do.
///
/// So a tool that also ends its hooks path in `target/hooks` would still be
/// overwritten. Nothing here can rule that out, since git records a path and not
/// who wrote it; what the suffix test buys is that an unrelated path merely
/// containing the substring is no longer taken.
pub fn activate(repo_root: &Path, dir: &Path) -> Vec<String> {
    let mut actions = Vec::new();
    let current = std::process::Command::new("git")
        .args(["config", "--local", "--get", "core.hooksPath"])
        .current_dir(repo_root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let want = dir.display().to_string();
    if current == want || is_shook_directory(&current) {
        return actions;
    }
    if !current.is_empty() && !is_ours(&current) {
        actions.push(format!(
            "core.hooksPath points at {current}, which mockspace does not own; leaving it alone"
        ));
        return actions;
    }
    let ok = std::process::Command::new("git")
        .args(["config", "--local", "core.hooksPath", &want])
        .current_dir(repo_root)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        actions.push(format!("pointed core.hooksPath at {want}"));
    } else {
        actions.push("could not set core.hooksPath".to_string());
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hook_delegates_before_it_blocks() {
        let h = durable_hook("pre-commit", 3);
        let delegate = h.find("$generated\" \"$@\"").expect("a delegation");
        let block = h.find("BLOCKED:").expect("a block");
        assert!(
            delegate < block,
            "delegation must be attempted before blocking, or an initialised repo would be blocked"
        );
    }

    #[test]
    fn the_hook_carries_no_policy() {
        // Machine-global: one body serves every repo, so it cannot hold per-repo
        // policy. Any attribution or lint rule here would contradict the
        // configured one.
        for name in HOOK_NAMES {
            let h = durable_hook(name, 3);
            assert!(!h.to_lowercase().contains("co-authored-by"), "{name}");
            assert!(!h.contains("--lint-only"), "{name}");
        }
    }

    #[test]
    #[ignore = "catalogue: a clean merge runs pre-merge-commit, which is not \
                installed, so its staged source and doc templates reach a commit \
                in any phase. Closing it needs a reader that does not depend on \
                MERGE_HEAD, which is unset at that point."]
    fn a_clean_merge_is_gated_too() {
        // Measured on git 2.55: a merge that resolves without conflict never
        // runs `pre-commit`. It runs `pre-merge-commit`, which nothing here
        // writes, so every phase gate is silent for that commit. A conflicted
        // merge finished with `git commit` does run `pre-commit`, which is why
        // the hole shows up only sometimes and why it was not noticed while
        // the merge filter was being built for the conflicted case.
        //
        // The assertion is what closing it looks like, not what today does.
        assert!(
            HOOK_NAMES.contains(&"pre-merge-commit"),
            "a clean merge reaches a commit with no gate run against it"
        );
    }

    #[test]
    fn a_non_project_hands_over_to_the_repositorys_own_hook() {
        // Every pass ends in the repository's own hook rather than a bare exit:
        // the two passes the gate takes itself, and never the block. The
        // delegation to the generated hook is not a chain site, since that hook
        // chains at its own tail and a second run would be a double.
        for name in HOOK_NAMES {
            let h = durable_hook(name, 3);
            assert!(
                h.contains(r#"[ -z "$cfg" ] && ms_chain "$@""#),
                "{name}: a non-project chains"
            );
            assert!(
                h.contains(r#"[ -z "$surface" ] && ms_chain "$@""#),
                "{name}: outside the surface chains"
            );
            assert!(
                !h.contains(r#"[ -z "$cfg" ] && exit 0"#),
                "{name}: the bare exit is gone"
            );
            assert!(
                h.contains(&format!(r#"own="$gitdir/hooks/{name}""#)),
                "{name}: its own event"
            );
            let define = h.find("ms_chain() {").expect("the chain is defined");
            let first_use = h.find(r#"ms_chain "$@""#).expect("the chain is used");
            assert!(
                define < first_use,
                "{name}: defined before the discovery that calls it"
            );
            // every block ends in its exit before anything could chain
            let mut blocks = 0;
            for (at, _) in h.match_indices("BLOCKED:") {
                blocks += 1;
                let rest = &h[at..];
                let exit = rest.find("exit 1").expect("a block exits");
                assert!(
                    rest[..exit].find("ms_chain").is_none(),
                    "{name}: a block never chains"
                );
            }
            assert!(blocks >= 1, "{name}: it blocks somewhere");
            // the common git dir: never the hooks path, which would point back
            // here, and never the worktree's own git dir, which has no hooks
            assert!(h.contains("rev-parse --git-common-dir"), "{name}");
            assert!(!h.contains("--git-path hooks"), "{name}");
            assert!(!h.contains("rev-parse --git-dir"), "{name}");
            // and a git that cannot answer fails the hook closed, out loud
            assert!(
                h.contains("cannot find the repository's git directory"),
                "{name}"
            );
            assert!(
                !h.contains("--git-common-dir 2>/dev/null"),
                "{name}: stderr is kept"
            );
        }
    }

    #[test]
    fn only_pre_push_captures_and_replays_stdin() {
        // git hands pre-push its refs on stdin; the others get none, and reading
        // stdin they will never receive would hang the hook. Both the delegate
        // and the repository's own hook get the refs back.
        let pp = durable_hook("pre-push", 3);
        assert!(pp.contains("PREPUSH_STDIN=$(cat)"));
        assert!(pp.contains(r#"printf '%s\n' "$PREPUSH_STDIN" | "$generated""#));
        assert!(pp.contains(r#"printf '%s\n' "$PREPUSH_STDIN" | "$own" "$@""#));
        for other in ["pre-commit", "commit-msg"] {
            let h = durable_hook(other, 3);
            assert!(!h.contains("$(cat)"), "{other}");
            assert!(
                h.contains(r#"    "$own" "$@""#),
                "{other}: the chain takes no stdin"
            );
        }
    }

    #[test]
    fn every_hook_is_valid_bash() {
        // A syntax error fails open: the hook errors, git proceeds, nothing is
        // gated, and it still looks installed.
        for name in HOOK_NAMES {
            let h = durable_hook(name, 3);
            let f = crate::scratch::held().join("hook.sh");
            std::fs::write(&f, &h).unwrap();
            let out = std::process::Command::new("bash")
                .arg("-n")
                .arg(&f)
                .output()
                .unwrap();
            let _ = std::fs::remove_file(&f);
            assert!(
                out.status.success(),
                "bash -n rejected the durable {name}:\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    #[test]
    fn the_version_keys_the_directory() {
        let a = durable_hooks_dir_from(None, Some("/h".into()), 2).unwrap();
        let b = durable_hooks_dir_from(None, Some("/h".into()), 3).unwrap();
        assert_ne!(a, b, "versions must not share a directory");
        assert!(b.ends_with("hooks-v3"));
    }

    #[test]
    fn xdg_wins_over_home_but_only_when_set() {
        assert_eq!(
            durable_hooks_dir_from(Some("/x".into()), Some("/h".into()), 3).unwrap(),
            PathBuf::from("/x/mockspace/hooks-v3")
        );
        // an empty XDG value is not a setting
        assert_eq!(
            durable_hooks_dir_from(Some("".into()), Some("/h".into()), 3).unwrap(),
            PathBuf::from("/h/.config/mockspace/hooks-v3")
        );
        assert_eq!(durable_hooks_dir_from(None, None, 3), None);
    }

    #[test]
    fn installing_twice_writes_once() {
        let dir = crate::scratch::held();
        let _ = std::fs::remove_dir_all(&dir);
        let first = install_durable_hooks(&dir, 3);
        let second = install_durable_hooks(&dir, 3);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            first.len(),
            HOOK_NAMES.len() + FOLLOW_UP_HOOKS.len() + CHAIN_HOOKS.len(),
            "first run writes every hook"
        );
        assert!(second.is_empty(), "second run rewrites nothing: {second:?}");
    }

    #[test]
    fn install_durable_hooks_leaves_a_file_it_did_not_write() {
        let dir = crate::scratch::tempdir().unwrap();
        let own = dir.path().join("pre-commit");
        std::fs::write(&own, "#!/bin/sh\necho somebody else's\n").unwrap();

        let actions = install_durable_hooks(dir.path(), 3);

        assert_eq!(
            std::fs::read_to_string(&own).unwrap(),
            "#!/bin/sh\necho somebody else's\n",
            "a file with no marker is not ours to write over"
        );
        assert!(
            actions.iter().any(|a| a.contains("pre-commit") && a.contains("left as it is")),
            "and it is said: {actions:?}"
        );
        // control: the hooks around it are written, and a file of ours is rewritten
        assert!(dir.path().join("pre-push").is_file());
        let stale = dir.path().join("pre-push");
        std::fs::write(&stale, format!("#!/bin/sh\n{MANAGED_MARKER} v2 fp:0000000000000000\n")).unwrap();
        install_durable_hooks(dir.path(), 3);
        assert!(std::fs::read_to_string(&stale).unwrap().contains("durable gate (pre-push)"));
    }

    /// Runs the discovery text over `root` and prints what it resolved, or `chained` where the
    /// repository governed nothing and `ms_chain` ran, or what it refused with.
    fn discovered(root: &std::path::Path) -> String {
        let script = format!(
            "ms_chain() {{ echo chained; exit 0; }}\n{DISCOVERY}\necho \"cfg=${{cfg#\"$root\"/}}\"\n"
        );
        let file = root.join("discover.sh");
        std::fs::write(&file, script).unwrap();
        let out = std::process::Command::new("bash")
            .arg(&file)
            .env("MOCK_ROOT", root)
            .current_dir(root)
            .output()
            .unwrap();
        let _ = std::fs::remove_file(&file);
        format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string()
    }

    // Mutation: drop the line that passes over a subdirectory holding a `.git`; a repository's own
    // policy then governs the repository around it.
    #[test]
    fn discovery_stops_at_a_nested_repository() {
        let tmp = crate::scratch::tempdir().unwrap();
        let root = tmp.path();
        let nested = root.join("member");
        std::fs::create_dir_all(nested.join(".git")).unwrap();
        std::fs::write(nested.join("mockspace.toml"), "").unwrap();
        assert_eq!(discovered(root), "chained", "a repository below the root governs nothing here");

        // and beside the root's own config it is not a second one
        std::fs::write(root.join("mockspace.toml"), "").unwrap();
        assert_eq!(discovered(root), "cfg=mockspace.toml");

        // control: a plain subdirectory with a config is still found where the root has none
        std::fs::remove_file(root.join("mockspace.toml")).unwrap();
        std::fs::remove_dir_all(nested.join(".git")).unwrap();
        assert_eq!(discovered(root), "cfg=member/mockspace.toml");
    }

    #[test]
    fn the_fingerprint_changes_with_the_content() {
        assert_ne!(fingerprint("a"), fingerprint("b"));
        assert_eq!(fingerprint("same"), fingerprint("same"));
    }

    // The behaviour of `remove_var` is std's to test; the contract owned here
    // is the *set*: which variables count as repo-location. These pin it
    // without touching the process environment, which the test harness's
    // sibling threads read concurrently (env mutation under the default
    // multi-threaded harness is undefined behaviour).
}

/// Whether a recorded `core.hooksPath` is one mockspace wrote.
///
/// The one copy. This predicate existed twice, spelled the same way, in this
/// file and in the engine's own activate path, which is two places for it to
/// drift and one of them would have gone on being wrong after the other was
/// fixed.
///
/// **A heuristic, and the doc on [`activate`] says how far it reaches.** Git
/// records a path and not who set it, so ownership cannot be proven from the
/// value; what this does is refuse to claim a path merely because the substring
/// `target/hooks` appears somewhere inside it.
pub fn is_ours(path: &str) -> bool {
    let p = path.trim().trim_end_matches('/');
    if is_shook_directory(p) {
        return false;
    }
    let parts: Vec<&str> = p.split('/').collect();
    let durable = parts.windows(2).any(|w| w[0] == "mockspace" && w[1].starts_with("hooks"));
    durable || p.ends_with("target/hooks")
}

/// Whether a recorded path is a git-shook dispatcher's directory, `<git dir>/shook/hooks`. A
/// spelling check only: the engine asks the clone itself, and what is not sure to be the
/// dispatcher's is left alone by the launcher either way.
#[must_use]
pub fn is_shook_directory(path: &str) -> bool {
    let p = path.trim().trim_end_matches('/');
    p == "shook/hooks" || p.ends_with("/shook/hooks")
}

#[cfg(test)]
mod ownership_tests {
    use super::is_ours;

    #[test]
    fn the_paths_this_gate_writes_are_recognised() {
        // The positive control. Without it the predicate could be `false`
        // always, every assertion below would pass, and activate would refuse to
        // take over its own hooks path on the second run.
        assert!(is_ours("mock/target/hooks"));
        assert!(is_ours("/home/x/.config/mockspace/hooks"));
        assert!(is_ours("some/deep/mock/target/hooks"));
        assert!(
            is_ours("mock/target/hooks/"),
            "a trailing slash is the same path"
        );
    }

    #[test]
    fn another_tools_hooks_path_is_left_alone() {
        for other in [".husky", ".githooks", "hooks", "/opt/lefthook/hooks", ".git/hooks"] {
            assert!(!is_ours(other), "{other} is not ours and must not be taken");
        }
    }

    #[test]
    fn the_substring_alone_no_longer_claims_a_path() {
        // The defect this narrowing exists for. `contains("target/hooks")` took
        // every one of these, because the characters appear somewhere in each.
        for near in [
            "target/hooks-of-another-tool",
            "build/target/hooks/../elsewhere",
            "vendor/target/hooksmith",
            "/etc/target/hooks.d",
        ] {
            assert!(
                !is_ours(near),
                "{near} merely contains the substring and is not a path we write"
            );
        }
    }

    #[test]
    fn a_shook_directory_under_a_clone_named_mockspace_is_not_the_gates() {
        // The word in the clone's own directory claimed the dispatcher's directory, and the
        // launcher then moved the key away from it on every call.
        assert!(!is_ours("/home/user/mockspace/.git/shook/hooks"));
        assert!(!is_ours("/srv/mockspace.git/shook/hooks/"));
    }

    #[test]
    fn a_foreign_path_under_a_directory_named_mockspace_is_not_ours() {
        for other in [
            "/home/user/mockspace/.husky",
            "/home/user/mockspace/tools/githooks",
            "/home/user/mockspace-fork/.githooks",
        ] {
            assert!(!is_ours(other), "{other} only sits in a directory of that name");
        }
        // control: the durable directory itself, in either spelling of the config home
        assert!(is_ours("/home/user/.config/mockspace/hooks-v3"));
        assert!(is_ours("/x/mockspace/hooks"));
    }

    fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git").args(args).current_dir(dir).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn activating_where_git_shook_holds_the_key_changes_and_says_nothing() {
        let tmp = crate::scratch::tempdir().unwrap();
        let repo = tmp.path().join("mockspace");
        std::fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q"]);
        let shook = repo.join(".git/shook/hooks");
        std::fs::create_dir_all(&shook).unwrap();
        git_in(&repo, &["config", "--local", "core.hooksPath", &shook.display().to_string()]);

        let durable = tmp.path().join("durable");
        let actions = super::activate(&repo, &durable);

        assert!(actions.is_empty(), "a run that changes nothing says nothing: {actions:?}");
        assert_eq!(
            git_in(&repo, &["config", "--local", "--get", "core.hooksPath"]),
            shook.display().to_string(),
            "the key stays where git-shook holds it"
        );
    }

    #[test]
    fn the_heuristics_own_limit_is_pinned() {
        // Stated rather than left implicit: a foreign tool ending its path the
        // way we end ours is still claimed, and nothing in a git config value
        // can distinguish it. Written down so a later reader knows the gap was
        // measured rather than missed, and so removing it is a decision.
        assert!(
            is_ours("/opt/some-other-tool/target/hooks"),
            "documented limit: a foreign path ending like ours is indistinguishable"
        );
    }
}
