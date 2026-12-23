//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where `HEAD` of a tree is, asked in shell, for the hooks that decide by it.
//!
//! `git rev-parse -q --verify HEAD` ends with 1 on a branch with no commit, and with 1 as well
//! where the file of the branch is empty or names no commit. `git show-ref` passes such a file over
//! as if there were none, and a branch that is packed has no file at all. So a branch is taken for
//! one with no commit only where all three say so, each by the one end that says it, and any other
//! end of a call is a `HEAD` that was not read.

/// The function as a literal, so that a fragment that needs it can hold it.
macro_rules! head_shell {
    () => {
        r##"# Where HEAD of the tree at $1 is: 0 at the commit `ms_head_at` names, 1 on a branch with none, 2 where git does not say.
ms_head() {
    ms_head_at=$(git -C "$1" rev-parse -q --verify HEAD 2>/dev/null)
    case $? in 0) return 0 ;; 1) ms_head_at="" ;; *) return 2 ;; esac
    ms_head_ref=$(git -C "$1" symbolic-ref -q HEAD 2>/dev/null) || return 2
    git -C "$1" show-ref --verify --quiet "$ms_head_ref" 2>/dev/null
    [ $? -eq 1 ] || return 2
    ms_head_file=$(git -C "$1" rev-parse --git-path "$ms_head_ref" 2>/dev/null) || return 2
    case "$ms_head_file" in "") return 2 ;; /*) ;; *) ms_head_file="$1/$ms_head_file" ;; esac
    if [ -L "$ms_head_file" ] || [ -f "$ms_head_file" ]; then return 2; fi
    # git writes a heading into the file of the packed refs, and one with nothing in it was cut short
    ms_head_file=$(git -C "$1" rev-parse --git-path packed-refs 2>/dev/null) || return 2
    case "$ms_head_file" in "") return 2 ;; /*) ;; *) ms_head_file="$1/$ms_head_file" ;; esac
    if [ -f "$ms_head_file" ] && [ ! -s "$ms_head_file" ]; then return 2; fi
    return 1
}
"##
    };
}
pub(crate) use head_shell;

/// The function, for a hook that holds none of the shell of [`crate::kept_ours`].
pub const HEAD_SHELL: &str = head_shell!();
