//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that keeps a failed step of a generated hook from reading as an answer.
//!
//! A hook reads a call with programs, and each can fail: it is missing, the machine will not start
//! it, it is killed. What it would have printed is then empty, and an empty answer is the one that
//! lets a call by. So a hook that decides ends in a refusal wherever a step of it did not answer:
//!
//! - `_unread <what> [<what an inner shell printed>]` refuses the call and says what could not be
//!   read. An inner shell cannot answer for the outer one, so there it ends with a status and hands
//!   its words out on what it prints. Every `$(...)` a verdict rests on is followed by
//!   `|| _unread ...`;
//! - a script that ends without an answer refuses on its way out, with no program started;
//! - `_is` and `_matches` hold a text against a pattern. The first starts nothing. The second takes
//!   the count `grep` prints for its evidence and has it read the whole text, since a `grep` that
//!   leaves at the first match closes the pipe on what is still being written, and under `pipefail`
//!   the match is lost.
//!
//! A hook that only advises has the same names, and says nothing where it cannot read.
//!
//! The fragment is put before the hook reads its input. It needs the hook helpers and `pipefail`.

/// The fragment for a hook that decides. `hook` is what its refusals call it.
pub(super) fn refuses(hook: &str) -> String {
    format!("{SAYS}{}{HOLDS}", REFUSES.replace("{{HOOK}}", hook))
}

/// The fragment for a hook that only advises.
pub(super) fn advises() -> String {
    format!("{SAYS}{ADVISES}{HOLDS}")
}

const SAYS: &str = r##"# --- What cannot be read ---
__NL='
'
__TAB='	'
# Stands before what an inner shell says it could not read.
__SAYS_UNREAD=$'\001unread '
"##;

const REFUSES: &str = r##"# A call is let by on an answer, never on the want of one.
_unread() {
    local what=$1
    case "${2-}" in *"$__SAYS_UNREAD"*) what=${2##*"$__SAYS_UNREAD"} ;; esac
    if [ "$BASH_SUBSHELL" -ne 0 ]; then
        __ANSWERED=1
        printf '%s%s' "$__SAYS_UNREAD" "$what"
        exit 3
    fi
    deny "BLOCKED: the {{HOOK}} cannot read this call: $what.\\n\\nWhat it cannot read it refuses. Run the call again. If it is refused again, see that jq, awk, grep, sed and git run from the shell of the hooks, and that the disk is not full."
}
# The machine may refuse to start any program, so this starts none.
_unanswered() {
    [ -z "$__ANSWERED" ] || return 0
    __ANSWERED=1
    _refusal "BLOCKED: the {{HOOK}} ended before it had an answer, so this call is refused unread. Run the call again."
    exit 0
}
trap _unanswered EXIT
"##;

const ADVISES: &str = r##"_unread() {
    [ "$BASH_SUBSHELL" -eq 0 ] || exit 3
    allow
}
"##;

const HOLDS: &str = r##"# Whether a text of one line matches an extended pattern.
_is() { [[ $1 =~ $2 ]]; }
# Whether a line of a text matches, by `grep` with the options and the pattern given. All of the text is read: a reader that leaves early closes the pipe on the rest, and the match reads as none.
_matches() {
    local text=$1 count
    shift
    count=$(printf '%s\n' "$text" | grep -c "$@" 2>/dev/null)
    [ $? -le 1 ] || _unread "grep does not run over it"
    case "$count" in
        0) return 1 ;;
        "" | *[!0-9]*) _unread "grep does not run over it" ;;
    esac
    return 0
}
# The first line of a text that matches an extended pattern, nothing where none does.
_first_match() {
    local found
    found=$(printf '%s\n' "$1" | grep -E "$2" 2>/dev/null)
    [ $? -le 1 ] || _unread "grep does not run over it"
    printf '%s\n' "${found%%"$__NL"*}"
}
# Whether a directory, or one above it and under `$2`, holds a repository git did not take for one, which is what it says of one whose HEAD is damaged.
_passed_over() {
    local d
    d=$(cd "$1" 2>/dev/null && pwd -P) || return 1
    case "$d/" in "$2"/*) ;; *) return 1 ;; esac
    while [ -n "$d" ] && [ "$d" != "$2" ]; do
        if [ -f "$d/.git" ] || [ -d "$d/.git/objects" ]; then return 0; fi
        d=${d%/*}
    done
    return 1
}
# What git prints about the repository a directory is in, nothing where git says that it is in none. git ends the same way for that and for a failure, so its words tell them apart.
_git_of() {
    local said dir=$1
    shift
    if said=$(git -C "$dir" rev-parse "$@" 2>/dev/null); then
        [ "$1" != --show-toplevel ] || ! _passed_over "$dir" "$said" || _unread "git passes over a repository that $dir is in"
        printf '%s\n' "$said"
        return 0
    fi
    said=$(LC_ALL=C git -C "$dir" rev-parse "$@" 2>&1)
    case "$said" in
        *"not a git repository"*) _passed_over "$dir" "" || return 0 ;;
        *"must be run in a work tree"* | *"cannot change to"*"No such file or directory"*) return 0 ;;
    esac
    _unread "git does not say which repository $dir is in (${said%%"$__NL"*})"
}
_git_top() { _git_of "$1" --show-toplevel; }
_git_common() { _git_of "$1" --path-format=absolute --git-common-dir; }
# --- End what cannot be read ---
"##;

#[cfg(test)]
#[path = "unread_tests.rs"]
mod tests;
