//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that says which tree a call works in.
//!
//! A hook runs where the shell stands before the command, and the command may move before it writes
//! or commits. A hook that reads a phase, a validator or a policy takes the tree from here, so every
//! hook follows a command the same way.
//!
//! The fragment needs `jq`, the hook helpers and `__INPUT`, and is put after the hook's own check for
//! `jq` where it has one. It holds the steps of a command ([`super::command_steps`]), the form of one
//! that only stores a text ([`super::command_stored`]) and the paths a command writes
//! ([`super::command_paths`]), and defines:
//!
//! - `_commit_dirs <verbs>`: the directories of each `git` in `$COMMAND` run with one of the verbs,
//!   an alternation, one a line;
//! - `_tree_holding <path>`: the root of the working tree that holds a path, there or not;
//! - `_own_tree <path> <mock dir>`: the same where it is a working tree of the repository the hook was
//!   generated for and has the mock directory, and that repository's own root otherwise;
//! - `_commit_trees <verbs> <mock dir>`: that tree for each of `_commit_dirs`, each once.

use super::command_paths::COMMAND_PATHS;
use super::command_steps::COMMAND_STEPS;
use super::command_stored::COMMAND_STORED;

/// The whole fragment, with no placeholder of its own.
pub(super) fn command_tree() -> String {
    [CALL_DIR, COMMAND_STEPS, COMMAND_STORED, COMMAND_PATHS, TREES].join("\n")
}

const CALL_DIR: &str = r##"# --- Which tree the call works in ---
# The directory the command starts in: the one the payload names, else the hook's own.
__CALL_DIR=$(printf '%s' "$__INPUT" | jq -r '.cwd // ""' 2>/dev/null || echo "")
[ -n "$__CALL_DIR" ] || __CALL_DIR=$(pwd)
__CALL_TOP=$(git -C "$__CALL_DIR" rev-parse --show-toplevel 2>/dev/null || echo "")
"##;

const TREES: &str = r##"_commit_dirs() {
    _command_steps "$COMMAND" | __VERBS="^($1)\$" awk -F '\t' '
        BEGIN { verbs = ENVIRON["__VERBS"] }
        $1 == "D" { dir = $2; at = 0; found = 0; skip = 0 }
        $1 == "C" { dir = $2 }
        $1 == "W" {
            at++
            if (at == 1) { git = ($2 ~ /^(.*\/)?git$/); next }
            if (!git || found) next
            if (skip) { skip = 0; next }
            if ($2 ~ /^(-C|-c|--git-dir|--work-tree|--namespace|--config-env|--super-prefix|--attr-source)$/) { skip = 1; next }
            if ($2 ~ /^-/) next
            found = 1
            if ($2 ~ verbs) print dir
        }' | tr '\034' '\n'
}

# From the nearest directory above the path that is there, so a file whose directory is still to be made is in the tree it will be in.
_tree_holding() {
    local d
    d=$(dirname "$1")
    while [ ! -d "$d" ] && [ "$d" != "/" ] && [ "$d" != "." ]; do d=$(dirname "$d"); done
    git -C "$d" rev-parse --show-toplevel 2>/dev/null || true
}

_git_common() { git -C "$1" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true; }

# A linked worktree whose branch has no mock directory has no policy and no validator to read.
_own_tree() {
    local tree common
    tree=$(_tree_holding "$1")
    if [ -n "$tree" ] && [ -d "$tree/$2" ]; then
        common=$(_git_common "$tree")
        if [ -n "$common" ] && [ "$common" = "$(_git_common "$__HOOK_REPO_ROOT")" ] \
            && [ "$tree" != "$(git -C "$__HOOK_REPO_ROOT" rev-parse --show-toplevel 2>/dev/null)" ]; then
            printf '%s\n' "$tree"
            return
        fi
    fi
    printf '%s\n' "$__HOOK_REPO_ROOT"
}

# The trees of the commits in a command, each once; the hook's own repository where none is read.
_commit_trees() {
    local dirs d
    dirs=$(_commit_dirs "$1")
    [ -n "$dirs" ] || dirs="?"
    while IFS= read -r d; do
        case "$d" in
            "?"*) printf '%s\n' "$__HOOK_REPO_ROOT" ;;
            *) _own_tree "$d/." "$2" ;;
        esac
    done <<< "$dirs" | awk '!seen[$0]++'
}
# --- End which tree ---
"##;
