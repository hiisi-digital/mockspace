//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

/// The commit-msg body: hand the message, and who the commit is by, to the
/// configured message lints.
///
/// The author and committer are read from `git var` and passed as `--author`
/// and `--committer`, so a policy about agent bylines reaches an agent identity
/// as well, which a message alone never shows.
///
/// Replaces a hardcoded `grep -E` that was baked into two hook layers under a
/// comment conceding the copies "MUST stay in sync". They could not, and the
/// baked pattern contradicted configuration outright, rejecting unconditionally
/// what `[attribution] autonomous` was meant to require. Policy now lives in one
/// place and every surface reaches it through the same command.
///
/// With no launcher installed this fails closed and says how to install one,
/// rather than falling back to a second policy that can disagree with the first.
pub(crate) fn message_commit_msg_body() -> String {
    r##"MSG_FILE="$1"
# no message to check is a pass, and a pass still runs the repository's own hook
[ -z "$MSG_FILE" ] && ms_chain "$@"
[ -f "$MSG_FILE" ] || ms_chain "$@"

# every refusal of this hook names it
ms_refuse() {
    echo "blocked: commit-msg" >&2
    exit 1
}

launcher=""
if command -v mock >/dev/null 2>&1; then launcher="mock"
elif command -v cargo-mock >/dev/null 2>&1; then launcher="cargo-mock"
fi

if [ -z "$launcher" ]; then
    echo "BLOCKED: the message gate cannot run: no mockspace launcher on PATH. Policy is set in the mock directory's agent/config.toml and enforced by the engine. Install: cargo install cargo-mock" >&2
    ms_refuse
fi

# Who this commit is by, as git will write it into the object. Asked of git and
# not of the config, because `--author` and the `GIT_AUTHOR_*` and
# `GIT_COMMITTER_*` variables move it and the config does not know. When git
# cannot name one the gate is not running, and a gate that stops running without
# saying so is the failure the missing launcher above already refuses, so this
# blocks too, with the reason on one line.
if ! author_ident="$(git var GIT_AUTHOR_IDENT 2>/dev/null)" || [ -z "$author_ident" ]; then
    echo "BLOCKED: the identity gate cannot run: git could not name the commit's author (git var GIT_AUTHOR_IDENT failed)." >&2
    ms_refuse
fi
if ! committer_ident="$(git var GIT_COMMITTER_IDENT 2>/dev/null)" || [ -z "$committer_ident" ]; then
    echo "BLOCKED: the identity gate cannot run: git could not name the commit's committer (git var GIT_COMMITTER_IDENT failed)." >&2
    ms_refuse
fi

"$launcher" check-message --domain commit-message --gate commit --file "$MSG_FILE" \
    --author "$author_ident" --committer "$committer_ident" || ms_refuse
"##
    .to_string()
}

/// The pre-push message-scan body. Expects `$PREPUSH_STDIN` to hold the captured
/// `<local-ref> <local-sha> <remote-ref> <remote-sha>` lines.
///
/// Every message being pushed goes through the same configured lints the
/// commit-msg gate uses, at the push tier, so a project can warn locally and
/// block before anything is shared. Each carries its commit's author and
/// committer with it, so the identity is judged at the push as it is at the
/// commit.
///
/// Each message is validated on its own. `check-message` parses its input as
/// one message with a subject line, so a batch of them cannot be concatenated
/// and checked in a single call: the blob's first line becomes the subject and
/// every later subject is read as body text.
pub(crate) fn message_prepush_scan_body() -> String {
    r##"launcher=""
if command -v mock >/dev/null 2>&1; then launcher="mock"
elif command -v cargo-mock >/dev/null 2>&1; then launcher="cargo-mock"
fi

if [ -z "$launcher" ]; then
    echo "blocked: pre-push" >&2
    echo "BLOCKED: the message gate cannot run: no mockspace launcher on PATH. Install: cargo install cargo-mock" >&2
    exit 1
fi

# Collect the revisions being pushed, not their messages. Each message is
# validated on its own below: `check-message` parses its input as ONE message
# with a subject line, so concatenating N of them makes the blob's own first
# line the subject (always empty, since the accumulator starts empty) and
# reads every subject after the first as body text. That combination blocked
# every push while checking no subject at all.
PUSH_REVS=""
while IFS=' ' read -r _bl_ref bl_local _bl_rref bl_remote; do
    if [ -z "$bl_local" ]; then
        continue
    fi
    # An id of nothing but zeros is git's null id, of whatever width the repository's hash has.
    if [ -z "${bl_local//0/}" ]; then
        continue
    fi
    if [ -z "${bl_remote//0/}" ] || ! git cat-file -e "$bl_remote" 2>/dev/null; then
        # New branch or unknown remote: scan commits not already on any remote.
        # Bounded by `--not --remotes`; when the remote has never been fetched
        # this widens to all local history, which is the safe (over-)inclusive
        # direction for a gate of this kind.
        RANGE_REVS=$(git rev-list "$bl_local" --not --remotes 2>/dev/null || true)
    else
        # Existing branch: what this push adds to the branch, minus whatever any
        # remote ref already holds. A branch that merged the trunk would
        # otherwise re-validate every trunk commit since its last push, and a
        # published message that fails the policy would block every such push
        # for good, though published history is not rewritten and nobody
        # pushing can change it. Both arms validate exactly the commits this
        # push publishes for the first time.
        RANGE_REVS=$(git rev-list "$bl_remote".."$bl_local" --not --remotes 2>/dev/null || true)
    fi
    PUSH_REVS="$PUSH_REVS
$RANGE_REVS"
done <<< "$PREPUSH_STDIN"

# Several refs in one push routinely share commits; validate each once. The
# dedupe preserves rev-list order (history order) rather than sorting, so a
# rejection lists failing commits the way a reader expects to see them.
PUSH_REVS=$(printf '%s\n' "$PUSH_REVS" | grep -v '^[[:space:]]*$' | awk '!seen[$0]++' || true)

if [ -n "$PUSH_REVS" ]; then
    # One git process for the whole range, not two per commit. Measured on the
    # mockspace repo at 376 commits: the per-commit loop costs 11.0s against
    # 0.054s here, and the widening path below can cover all local history.
    #
    # `-z` emits one NUL-terminated record per commit, and the format puts the
    # label before an 0x1f so a rejection names the commit it came from. The
    # framing is exactly what `--batch` parses.
    #
    # The label is preceded by the commit's author and committer, as the
    # commit object holds them, each closed by an 0x1e. That is what the lints
    # judge a commit's identity by, and it is read per commit here because the
    # identities of a range differ from commit to commit and a push is exactly
    # where a commit made under a container's default identity turns up.
    #
    # The four identity fields come out of git one to a NUL-terminated field,
    # which a name cannot hold, and go through `ms_frame_records` to be joined
    # with the two separators. Git accepts an 0x1e or an 0x1f inside a name, and
    # either would split the record, so both are taken out of the four fields
    # here. The engine refuses a record whose header still does not parse, so
    # neither side falls open alone.
    ms_frame_records() {
        local an ae cn ce rest strip=$'\x1e\x1f'
        while IFS= read -r -d '' an && IFS= read -r -d '' ae \
            && IFS= read -r -d '' cn && IFS= read -r -d '' ce \
            && IFS= read -r -d '' rest; do
            an=${an//[$strip]/}
            ae=${ae//[$strip]/}
            cn=${cn//[$strip]/}
            ce=${ce//[$strip]/}
            printf '%s <%s>\x1e%s <%s>\x1e%s\0' "$an" "$ae" "$cn" "$ce" "$rest"
        done
    }
    # The scan runs captured, as a gate does: green prints nothing, red prints
    # `blocked: pre-push` and a line per lint with its count, and the per-commit
    # lines go to the gate log under the git directory. `MOCKSPACE_VERBOSE=1`
    # prints them as they come.
    ms_scan_messages() {
        local raw findings rc=0
        raw=$(mktemp)
        findings=$(mktemp)
        trap 'rm -f "$raw" "$findings"; trap - RETURN INT TERM' RETURN INT TERM
        set -o pipefail
        # `--no-walk=unsorted` keeps the order the revs were fed in; plain
        # `--no-walk` would re-sort by commit date.
        printf '%s\n' "$PUSH_REVS" \
            | git log --no-walk=unsorted --stdin -z --format='%an%x00%ae%x00%cn%x00%ce%x00%h %s%x1f%B' \
            | ms_frame_records \
            | MOCKSPACE_GATE_FINDINGS="$findings" "$launcher" check-message --domain commit-message --gate push --batch \
                >"$raw" 2>&1 || rc=$?
        set +o pipefail
        if [ "$rc" -eq 0 ]; then
            if [ -n "${MOCKSPACE_VERBOSE:-}" ] && [ "${MOCKSPACE_VERBOSE}" != "0" ]; then cat "$raw" >&2; fi
            return 0
        fi
        "$launcher" gate-report pre-push "$raw" "$findings" >&2 || { cat "$raw" >&2; echo "blocked: pre-push" >&2; }
        return "$rc"
    }
    ms_scan_messages || exit 1
fi
"##
    .to_string()
}
