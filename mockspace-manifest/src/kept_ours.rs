//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The record a merge driver leaves when it keeps one side of a generated file.
//!
//! The driver decides at merge time that a later hook will regenerate, and
//! nothing else checks afterwards that it did: the hook may be missing from a
//! cleaned `target/`, `cargo` may be off the hook's `PATH`, a launcher pinned to
//! an older engine may ignore the flags and exit 0 having generated nothing. So
//! the driver writes a file and only a regeneration the engine has verified
//! removes it. While it stands, a commit and a push are refused and the follow-up
//! hooks say the files may be stale. A push of nothing but deleted refs publishes
//! no file and is let by.

/// The file's name under the git directory. Asked for with
/// `git rev-parse --git-path`, which resolves it per working tree, so a
/// linked worktree keeps its own.
pub const KEPT_OURS_FILE: &str = "mockspace-kept-ours";

/// The shell every hook that reads the record shares. `ms_kept_live` says
/// whether the record still describes something; `ms_kept_say` names it.
///
/// The first line of the file is `HEAD` when the driver first kept ours, and
/// the paths follow. A merge or rebase still going is the promise itself. After
/// it, the record holds only if that `HEAD` is a proper ancestor of this one: a
/// merge aborted, a reset, or a rebase aborted leaves the file behind with
/// nothing kept, and it is removed there rather than refusing the next commit.
///
/// It is removed on git's answer and never on the want of one. A record that names
/// no commit holds until a generation removes it, which is what `ms_kept_say` asks
/// for. Where git does not say, the record holds too: `ms_kept_live` succeeds with `ms_kept_unread` naming what
/// was not read, and `ms_kept_say` says that instead.
pub const KEPT_OURS_SHELL: &str = r##"ms_kept="$(git rev-parse --git-path mockspace-kept-ours 2>/dev/null)"
ms_kept_unread=""
ms_kept_live() {
    ms_kept_unread=""
    [ -n "$ms_kept" ] || { ms_kept_unread="git does not say where their record is"; return 0; }
    [ -f "$ms_kept" ] || return 1
    for s in MERGE_HEAD SQUASH_MSG rebase-merge rebase-apply; do
        at=$(git rev-parse --git-path "$s" 2>/dev/null) || { ms_kept_unread="git does not say whether a merge is still going"; return 0; }
        [ -e "$at" ] && return 0
    done
    rec=""
    IFS= read -r rec 2>/dev/null < "$ms_kept" || true
    # a record that names no commit is one that was cut short, and stands until the next generation
    case "$rec" in "" | *[!0-9a-f]*) return 0 ;; esac
    if ! now=$(git rev-parse -q --verify HEAD 2>/dev/null); then
        # a branch with no commit names a ref that is not there; any other HEAD that is no commit was not read
        ref=$(git symbolic-ref -q HEAD 2>/dev/null) && at=$(git rev-parse --git-path "$ref" 2>/dev/null) \
            && [ -n "$at" ] && [ ! -e "$at" ] || { ms_kept_unread="git does not say what HEAD is"; return 0; }
        now=""
    fi
    # nothing is behind a branch with no commit
    if [ -n "$now" ] && [ "$rec" != "$now" ]; then
        # a commit that is not there any more is behind nothing
        git cat-file -e "$rec" 2>/dev/null
        case $? in
            0)
                git merge-base --is-ancestor "$rec" HEAD 2>/dev/null
                case $? in
                    0) return 0 ;;
                    1) ;;
                    *) ms_kept_unread="git does not say whether HEAD holds the merge"; return 0 ;;
                esac ;;
            1) ;;
            *) ms_kept_unread="git does not say whether the commit before the merge is there"; return 0 ;;
        esac
    fi
    rm -f "$ms_kept"
    return 1
}
ms_kept_say() {
    if [ -n "$ms_kept_unread" ]; then
        echo "mockspace: cannot tell whether generated files kept from one side of a merge or rebase are still to be regenerated: $ms_kept_unread. Run it again." >&2
        return 0
    fi
    echo "mockspace: generated files kept from one side of a merge or rebase ($(tail -n +2 "$ms_kept" | tr '\n' ' ')) have not been regenerated since, so they may be stale. Run \`cargo mock\`, then commit what it changes." >&2
}
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shared_shell_is_valid_and_names_the_same_file_the_driver_writes() {
        assert!(KEPT_OURS_SHELL.contains(KEPT_OURS_FILE));
        let f = crate::scratch::held().join("kept.sh");
        std::fs::write(&f, KEPT_OURS_SHELL).unwrap();
        let out = std::process::Command::new("bash")
            .arg("-n")
            .arg(&f)
            .output()
            .unwrap();
        let _ = std::fs::remove_file(&f);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
