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
//! The fragment needs the hook helpers, [`super::unread`] and `__INPUT`, and is put after the hook's
//! own check for `jq` where it has one. A step of it that fails ends in `_unread`, so what a function
//! below prints is taken only where the function ended well. It holds the steps of a command ([`super::command_steps`]), the form of one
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
__CALL_DIR=$(printf '%s' "$__INPUT" | jq -r '.cwd // ""' 2>/dev/null) || _unread "jq does not read the directory in it"
[ -n "$__CALL_DIR" ] || __CALL_DIR=$PWD
__CALL_TOP=$(_git_top "$__CALL_DIR") || _unread "git does not say which tree it starts in" "$__CALL_TOP"
# The shell of the call has it too. The hook's own moves are not to follow it.
__CALL_CDPATH=${CDPATH:-}
unset CDPATH
"##;

const TREES: &str = r##"# What the reader of a command ended with, for the function that read what it printed.
_read_through() {
    [ "$1" -ne 0 ] || return 0
    [ "$1" -ne 4 ] || _unread "a cd in it may lead by way of CDPATH to more places than are judged, so its directory has to be written out"
    _unread "awk does not read the command"
}

_commit_dirs() {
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
    _read_through $?
}

# From the nearest directory above the path that is there, so a file whose directory is still to be made is in the tree it will be in.
_tree_holding() {
    local d=$1
    while :; do
        while [ "$d" != / ] && [ "$d" != "${d%/}" ]; do d=${d%/}; done
        case "$d" in /) ;; */*) d=${d%/*}; [ -n "$d" ] || d=/ ;; *) d=. ;; esac
        if [ -d "$d" ] || [ "$d" = / ] || [ "$d" = . ]; then break; fi
    done
    _git_top "$d"
}

# A linked worktree whose branch has no mock directory has no policy and no validator to read.
_own_tree() {
    local tree common own top
    tree=$(_tree_holding "$1") || _unread "git does not say which tree $1 is in" "$tree"
    if [ -n "$tree" ] && [ -d "$tree/$2" ]; then
        common=$(_git_common "$tree") || _unread "git does not say whose tree $tree is" "$common"
        own=$(_git_common "$__HOOK_REPO_ROOT") || _unread "git does not say whose tree $__HOOK_REPO_ROOT is" "$own"
        top=$(_git_top "$__HOOK_REPO_ROOT") || _unread "git does not say which tree $__HOOK_REPO_ROOT is" "$top"
        if [ -n "$common" ] && [ "$common" = "$own" ] && [ "$tree" != "$top" ]; then
            printf '%s\n' "$tree"
            return
        fi
    fi
    printf '%s\n' "$__HOOK_REPO_ROOT"
}

# The trees of the commits in a command, each once; the hook's own repository where none is read.
_commit_trees() {
    local dirs d tree trees="$__NL" IFS="$__NL"
    dirs=$(_commit_dirs "$1") || _unread "awk does not read the command" "$dirs"
    [ -n "$dirs" ] || dirs="?"
    # The directories are listed with no file to read them from, which a full disk refuses.
    set -f
    for d in $dirs; do
        tree=$__HOOK_REPO_ROOT
        case "$d" in "?"*) ;; *) tree=$(_own_tree "$d/." "$2") || _unread "git does not say which tree $d is in" "$tree" ;; esac
        case "$trees" in *"$__NL$tree$__NL"*) ;; *) trees="$trees$tree$__NL"; printf '%s\n' "$tree" ;; esac
    done
}
# --- End which tree ---
"##;
