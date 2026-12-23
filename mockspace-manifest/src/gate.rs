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
//! then keeps it current. Both do it for a call that is work, which [`crate::call`]
//! tells, and for no query.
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
/// held until a change is ready to ship rather than done as it is developed. A change
/// of the text of the hooks without a bump has two revisions writing one directory; a
/// test holds the version to a recorded digest of the text, one row a version.
pub const HOOK_VERSION: u32 = 5;

/// The hooks a repo's gate consists of.
pub const HOOK_NAMES: &[&str] = &["pre-commit", "pre-push", "commit-msg"];

// The hooks that follow an event live beside their script, in `follow_up`.
// The hooks that only pass an event on to the repository's own live in `chain`.
pub use crate::chain::{CHAIN_HOOKS, chain_hook};
pub use crate::follow_up::FOLLOW_UP_HOOKS;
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
/// Looks for the config at the root and one level of subdirectories below it, passes
/// over a subdirectory that is a repository of its own (it holds a `.git`, a directory
/// or a file), and refuses where it finds more than one: a repo has exactly one
/// `mockspace.toml`. Each refusal calls `ms_blocked` first, so the script that
/// carries this text defines that function above it (under `set -u` an undefined
/// one stops the script): a gating hook's prints `blocked: <hook>`, a follow-up
/// hook's prints nothing, since nothing it does blocks.
///
/// Also defines `ms_unread`, which refuses with what a program did not read. A key
/// that is not read is not one that is not set.
pub const DISCOVERY: &str = r##"# resolve the repo root (MOCK_ROOT wins, else the .git ancestor)
root="${MOCK_ROOT:-}"
if [ -z "$root" ] || [ ! -d "$root" ]; then
    root=$(git rev-parse --show-toplevel 2>/dev/null) || {
        ms_blocked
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

# A step that fails is no answer, so it refuses and says what was not read.
ms_unread() {
    ms_blocked
    echo "mockspace gate: $1, and what the gate cannot read it refuses. Run it again." >&2
    exit 1
}

# Locate the one mockspace.toml + the mock dir (root first, then subdirs).
cfg=""; mockdir=""; cfgcount=0; cfglist=""
if [ -f "$root/mockspace.toml" ]; then
    cfgcount=$((cfgcount + 1)); cfglist="${cfglist}  $root/mockspace.toml
"
    cfg="$root/mockspace.toml"
    md=$(ms_read_key "$cfg" mock_dir) || ms_unread "awk does not read $cfg"
    [ -z "$md" ] && md="mock"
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
            md=$(ms_read_key "$cfg" mock_dir) || ms_unread "awk does not read $cfg"
            [ -z "$md" ] && md="."
            if [ "$md" = "." ]; then mockdir="${d%/}"; else mockdir="${d%/}/$md"; fi
        fi
    fi
done
if [ "$cfgcount" -gt 1 ]; then
    ms_blocked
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
        ms_blocked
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

/// The shell that says whether a push only deletes refs, from the lines git feeds the hook in
/// `PREPUSH_STDIN`. The durable gate and the generated hook both carry it, so the two answer
/// alike. `PUSH_REFS` and `PUSH_DELETES` are the counts it reads.
pub const ONLY_DELETES_SHELL: &str = r##"# How many refs the push names, and how many of them it deletes. A deleted ref has
# a local sha of all zeros, whatever the hash width, and publishes no commit.
PUSH_REFS=0
PUSH_DELETES=0
while IFS=' ' read -r _ ms_count_sha _; do
    if [ -z "$ms_count_sha" ]; then
        continue
    fi
    PUSH_REFS=$((PUSH_REFS + 1))
    if [ -z "${ms_count_sha//0/}" ]; then
        PUSH_DELETES=$((PUSH_DELETES + 1))
    fi
done <<< "$PREPUSH_STDIN"
# Every ref named is a deletion. A push that names none is not that: it says nothing
# of what it is, so it is held to all a push is held to.
ms_only_deletes() { [ "$PUSH_REFS" -gt 0 ] && [ "$PUSH_REFS" -eq "$PUSH_DELETES" ]; }
"##;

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
    let stdin_capture = if name == "pre-push" {
        "PREPUSH_STDIN=$(cat) || { ms_blocked; echo \"mockspace gate: the refs of the push do not come through\" >&2; exit 1; }\n"
    } else {
        ""
    };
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
    // A push of nothing but deleted refs publishes no file, so the record holds it back no more here
    // than in the generated hook.
    let (counts, unless) = if name == "pre-push" {
        (ONLY_DELETES_SHELL, "! ms_only_deletes && ")
    } else {
        ("", "")
    };
    let kept_ours = if matches!(name, "pre-commit" | "pre-push") {
        format!(
            "\n{builds}{counts}if {unless}ms_kept_live; then\n    echo \"blocked: {name}\" >&2\n    ms_kept_say\n    exit 1\nfi\n\n"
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
ms_blocked() {{ echo "blocked: {name}" >&2; }}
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
scope=$(ms_read_key "$cfg" uninitialised_blocks) || ms_unread "awk does not read $cfg"
[ -z "$scope" ] && scope="surface"

if [ "$scope" != "all" ]; then
    # `surface` scope: only changes to the design surface are the gate's
    # business. Work elsewhere in the repo passes untouched.
    surface=""
    if [ -n "$mockrel" ]; then
        surface=$(git diff --cached --name-only --no-renames -- "$mockrel" 2>/dev/null) || ms_unread "git does not say what is staged"
    fi
    if [ -z "$surface" ] && [ -n "$cfgrel" ]; then
        surface=$(git diff --cached --name-only --no-renames -- "$cfgrel" 2>/dev/null) || ms_unread "git does not say what is staged"
    fi
    [ -z "$surface" ] && ms_chain "$@"
fi

ms_blocked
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
                actions.push(format!(
                    "could not read {}: {e}; left as it is",
                    path.display()
                ));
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
/// Where git-shook's own directory holds the key, nothing is changed and nothing is said.
///
/// **What "owns" means, exactly, because it is narrower than the name suggests**:
/// the path ends in `mockspace/hooks-v<digits>`, the durable directory in the form
/// it is written in, or in `target/hooks`, the generated directory. The word
/// `mockspace` anywhere else in the path, in a clone's own directory name for one,
/// claims nothing. The second form is a heuristic and not a proof of ownership: a
/// tool that also ends its hooks path in `target/hooks` would still be overwritten.
/// Nothing here can rule that out, since git records a path and not who wrote it.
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
mod tests;

/// Whether a recorded `core.hooksPath` is one mockspace wrote.
///
/// The one copy. This predicate existed twice, spelled the same way, in this
/// file and in the engine's own activate path, which is two places for it to
/// drift and one of them would have gone on being wrong after the other was
/// fixed.
///
/// **A heuristic, and the doc on [`activate`] says how far it reaches.** Git
/// records a path and not who set it, so ownership cannot be proven from the
/// value; what this does is claim only a path that ends the way the gate's own
/// directories do, and refuse one that merely holds the words somewhere inside it.
pub fn is_ours(path: &str) -> bool {
    let p = path.trim().trim_end_matches('/');
    if is_shook_directory(p) {
        return false;
    }
    let mut tail = p.rsplit('/');
    let (Some(last), Some(above)) = (tail.next(), tail.next()) else {
        return false;
    };
    is_durable_directory_name(above, last) || (above == "target" && last == "hooks")
}

/// Whether a directory `last` under one named `above` is the durable directory's real form,
/// `mockspace/hooks-v<digits>`.
fn is_durable_directory_name(above: &str, last: &str) -> bool {
    above == "mockspace"
        && last
            .strip_prefix("hooks-v")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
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
mod ownership_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod unread_tests;
#[cfg(test)]
mod version_tests;
