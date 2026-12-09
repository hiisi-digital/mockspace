//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use mockspace_manifest::kept_ours::KEPT_OURS_SHELL;

use super::*;

/// Where generated hooks live. Build artifact, gitignored.
pub(crate) fn generated_hooks_dir(mock_dir: &Path) -> PathBuf {
    crate::build_dir::target_dir(mock_dir).join("hooks")
}

/// Write the generated hooks.
///
/// `src_dirs` are the declared source directories, absolute as the config carries
/// them. The hooks decide which crate a staged path belongs to from them, so a
/// project declaring a directory other than `crates` is scoped by its own
/// declaration rather than by a literal.
pub(crate) fn ensure_generated_hooks(
    repo_root: &Path,
    mock_dir: &Path,
    src_dirs: &[PathBuf],
    nuke_marker: &str,
    config_path: &Path,
    actions: &mut Vec<String>,
) {
    let out_dir = crate::build_dir::ensure_under_target(mock_dir, &["hooks"]);
    let layout = HookLayout::declared(repo_root, mock_dir, src_dirs, nuke_marker, config_path);

    let mock_rel = mock_dir
        .strip_prefix(repo_root)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| mock_dir.display().to_string());

    // The repository's own hooks under .git/hooks/, which the generated hooks
    // run at their tail so whatever another tool installed there still fires.
    let git_dir = resolve_git_dir(repo_root);
    let user_hooks_dir = git_dir.join("hooks");

    for hook_name in HOOK_NAMES.iter().chain(FOLLOW_UP_HOOKS).chain(CHAIN_HOOKS) {
        let path = out_dir.join(hook_name);
        let user_hook = user_hooks_dir.join(hook_name);

        let content = gen_hook(hook_name, &mock_rel, &layout, &user_hook);
        let fingerprint = content_fingerprint(&content);
        let fp_line = format!("{MANAGED_MARKER} v{HOOK_VERSION} fp:{fingerprint:016x}");

        // Skip if already up-to-date, and never write over a file that is not the
        // engine's own: one without the marker is somebody else's.
        match fs::read_to_string(&path) {
            Ok(current) if current.contains(&fp_line) => continue,
            Ok(current) if !current.contains(MANAGED_MARKER) => {
                actions.push(format!(
                    "the file at {} is not mockspace's own {hook_name} hook; left as it is",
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

        if let Err(e) = write_executable(&path, &final_content) {
            actions.push(format!("failed to write {hook_name} hook: {e}"));
            continue;
        }

        actions.push(format!("generated {hook_name} hook"));
    }
}

mod layout;
pub(crate) use layout::*;

pub(crate) fn gen_hook(
    name: &str,
    mock_rel: &str,
    layout: &HookLayout,
    user_hook: &Path,
) -> String {
    match name {
        "pre-commit" => gen_pre_commit(mock_rel, layout, user_hook),
        "pre-push" => gen_pre_push(mock_rel, layout, user_hook),
        "commit-msg" => gen_commit_msg(user_hook),
        "post-merge" => gen_post_merge(user_hook),
        "post-rewrite" => gen_post_rewrite(user_hook),
        chain if CHAIN_HOOKS.contains(&chain) => mockspace_manifest::gate::chain_hook(chain, HOOK_VERSION),
        _ => String::new(),
    }
}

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

/// Generate the commit-msg hook: rejects agent authorship bylines and
/// tool-advertising trailers in the commit message.
///
/// A git hook fires regardless of how the commit is made (bash `git`, an
/// editor, an MCP git tool), so it closes the gap that a bash-only PreToolUse
/// hook leaves open. Byline attribution is reserved for genuinely headless
/// autonomous work; a commit made under human direction carries none. Human
/// co-authors are kept.
pub(crate) fn gen_commit_msg(user_hook: &Path) -> String {
    let chain = chain_user_hook(user_hook, false);
    let byline = message_commit_msg_body();

    format!(
        r##"#!/usr/bin/env bash
{MANAGED_MARKER}
# Generated by mockspace. The repository's own .git/hooks/commit-msg runs after it.

set -e

{chain}
{byline}
ms_chain "$@"
"##
    )
}

/// The shell function every pass through a generated hook ends in: the
/// repository's own `.git/hooks/<name>` when it exists and is executable, with
/// the same arguments and, where `replay_stdin`, the refs git handed the hook
/// piped back in, and its exit status as the hook's.
///
/// It ran first, once. That put a hook that reads stdin, which a pre-push gate
/// does, ahead of this hook's own capture of it, so the refs went to whichever
/// of the two read them first and the other scanned nothing. Running after
/// the gate, on the captured refs, is what mockspace ruled for its durable gate
/// too: its own checks, then whatever the repository keeps there, and nothing
/// past a refusal.
pub(crate) fn chain_user_hook(user_hook: &Path, replay_stdin: bool) -> String {
    let path = user_hook.display();
    let keeps = mockspace_manifest::gate::SHOOK_KEEPS;
    let replay = if replay_stdin { "printf '%s\\n' \"$PREPUSH_STDIN\" | " } else { "" };
    format!(
        r#"{keeps}
# The repository's own hook, once validation has passed: same arguments,
# same stdin, its exit status. Absent or not executable, the pass stands.
USER_HOOK="{path}"
ms_chain() {{
    ms_shook_keeps "$(dirname "$(dirname "$USER_HOOK")")" "$(basename "$USER_HOOK")" && exit 0
    [ -x "$USER_HOOK" ] || exit 0
    {replay}"$USER_HOOK" "$@"
    exit $?
}}
"#
    )
}

pub(crate) fn gen_pre_commit(mock_rel: &str, layout: &HookLayout, user_hook: &Path) -> String {
    let chain = chain_user_hook(user_hook, false);
    let layout = src_layout_shell(layout);
    let gate = gate_shell();

    format!(
        r##"#!/usr/bin/env bash
{MANAGED_MARKER}
# Generated by mockspace. The repository's own .git/hooks/pre-commit runs after it.

set -e

{chain}
MOCK_DIR="{mock_rel}"

{layout}

{gate}

# A merge concluding here stopped on something that was not a generated file,
# since generated files merge without conflict, or was a squash, which stops
# for nothing and leaves no MERGE_HEAD. Or the merge driver kept one side of a
# generated file in a merge or rebase that went on without it. Whatever side of
# them it holds, they are regenerated from the merged tree and staged before
# anything is checked, so this commit never carries one side's copy.
{KEPT_OURS_SHELL}
if [ -f "$(git rev-parse --git-path MERGE_HEAD 2>/dev/null)" ] \
    || [ -f "$(git rev-parse --git-path SQUASH_MSG 2>/dev/null)" ] \
    || ms_kept_live; then
    ms_say "pre-commit: concluding a merge, regenerating the generated files..."
    if ! ms_gate pre-commit --generate-only --stage; then
        exit 1
    fi
    # the engine removes the record once it has checked what it staged, so one
    # still standing is a regeneration that did not happen, whatever it exited
    if ms_kept_live; then
        echo "blocked: pre-commit" >&2
        ms_kept_say
        exit 1
    fi
fi

# A commit staging a test-history file must not null the green record of a member
# whose inputs it does not touch: a run cut short leaves that, and every clone
# then reruns the member. The engine says which member and why; a merge whose
# driver dropped a green is not that case and passes.
if ! git diff --cached --quiet -- "$MOCK_DIR/test-history" 2>/dev/null; then
    if ! cargo mock check-test-history 2>&1; then
        echo "blocked: pre-commit" >&2
        echo "BLOCKED: the test-history files in this commit lose a green record they have no reason to." >&2
        exit 1
    fi
fi

# Only run mockspace validation when staged files touch the design surface.
STAGED=$(git diff --cached --name-only --no-renames -- "$MOCK_DIR" 2>/dev/null || true)

# The config counts as the surface, wherever it sits. `mockspace.toml` may live
# at the repository root rather than inside the mock directory, and that is its
# home once relocated, so the check above misses it entirely. A commit that adds
# a required field, changes a field type or renames a namespace invalidates
# every row in the registry at once, and it was the one commit that ran no
# validation at all. The durable hook already checked both; this one did not.
if [ -z "$STAGED" ]; then
    STAGED=$(git diff --cached --name-only --no-renames -- '*mockspace.toml' ${{MS_PACKS[@]+"${{MS_PACKS[@]}}"}} 2>/dev/null || true)
fi

[ -z "$STAGED" ] && ms_chain "$@"

ms_say "pre-commit: mockspace changes detected, running validation..."

# Extract changed crate names from staged paths, under whichever source
# directories the project declares.
SRC_CRATES=$(ms_crates_of "$STAGED")
# A staged manifest or lockfile reaches the crates of its own workspace, since a
# changed dependency can change what those crates' lints see and report (its
# features, its lint table, the API a crate builds against), so their lints run.
WS_CRATES=$(ms_ws_crates_of "$STAGED")
CHANGED_CRATES=$(ms_union "$SRC_CRATES" "$WS_CRATES")
# Source is a `.rs` file under a source directory, and a crate's own manifest or
# lockfile: a `[features]` or `[lints]` edit changes what the source lints see,
# which a `--doc-only` run skips.
STAGED_SRC=$(
    ms_src_files_of "$STAGED" ".rs"
    ms_src_files_of "$STAGED" "/Cargo.toml"
    ms_src_files_of "$STAGED" "/Cargo.lock"
)

# A staged shared input (the project lints and packs, the config) reaches every
# crate, so it is never bounded to the crates also staged. Asked of the whole
# index, since the config may sit at the repo root. The registry is not one: a
# commit staging only registry rows lands in the infrastructure arm below, which
# runs the repo lints that read it and no crate's.
SHARED_STAGED=0
if ! git diff --cached --quiet -- "${{MS_SHARED[@]}}" 2>/dev/null; then
    SHARED_STAGED=1
fi

ARGS=(--lint-only --commit)

if [ "$SHARED_STAGED" = "1" ]; then
    # No `--scope`: every crate and every repo lint runs. `--doc-only` still
    # holds when nothing under a source directory is staged source, and the
    # engine verifies the claim against the same layout.
    ms_say "  shared inputs staged: full scope"
    # A staged project lint or lint pack is code the run has to compile and run,
    # which `--doc-only` would skip, so it keeps the flag off.
    if [ -z "$STAGED_SRC" ] && [ -z "$WS_CRATES" ] && git diff --cached --quiet -- "${{MS_CODE[@]}}" 2>/dev/null; then
        ARGS+=(--doc-only)
    fi
elif [ -n "$CHANGED_CRATES" ]; then
    if [ -z "$STAGED_SRC" ] && [ -z "$WS_CRATES" ]; then
        ms_say "  crates: $CHANGED_CRATES (doc-only)"
        ARGS+=(--scope "$CHANGED_CRATES" --doc-only)
    else
        ms_say "  crates: $CHANGED_CRATES"
        ARGS+=(--scope "$CHANGED_CRATES")
    fi
else
    STAGED_NON_REGISTRY=$(printf '%s\n' "$STAGED" | grep -v -e '^$' -e "^$MOCK_DIR/registry/" || true)
    STAGED_REGISTRY=$(printf '%s\n' "$STAGED" | grep -e "^$MOCK_DIR/registry/" || true)
    if [ -n "$STAGED_REGISTRY" ] && [ -n "$STAGED_NON_REGISTRY" ]; then
        # A registry row beside a file that reaches no crate keeps the full scope a staged registry row
        # always had: a workspace lint (the writing-style one) reads whatever sits beside the row, and
        # `--scope infra` parses no crates for it to start from.
        ms_say "  registry rows beside other files: full scope"
        if [ -z "$STAGED_SRC" ] && [ -z "$WS_CRATES" ]; then
            ARGS+=(--doc-only)
        fi
    else
        ms_say "  infrastructure-only (no crate files staged)"
        ARGS+=(--scope infra)
        # Registry rows and nothing else under the mock directory: no source is staged, which is what
        # `--doc-only` claims, and the engine checks that claim against the staged index (`verify_doc_only`).
        # It is the claim a staged registry row made before the registry stopped being a shared input.
        if [ -n "$STAGED_REGISTRY" ] && [ -z "$STAGED_NON_REGISTRY" ]; then
            # Rows of the namespaces the console commits straight onto the trunk, and nothing
            # else in the whole index: `rows-gate` holds them to the registry check alone and
            # records the tree for the pre-push hook. It answers 3 when the index holds more,
            # and the commit takes the gate below.
            ROWS_RC=0
            MS_GATE_SOFT=3 ms_gate pre-commit rows-gate || ROWS_RC=$?
            if [ "$ROWS_RC" = "0" ]; then
                ms_say "pre-commit: console-direct rows passed the registry check."
                ms_chain "$@"
            elif [ "$ROWS_RC" != "3" ]; then
                exit 1
            fi
            ARGS+=(--doc-only)
        fi
    fi
fi

if ! ms_gate pre-commit "${{ARGS[@]}}"; then
    exit 1
fi

ms_say "pre-commit: validation passed."
ms_chain "$@"
"##
    )
}

pub(crate) fn gen_pre_push(mock_rel: &str, layout: &HookLayout, user_hook: &Path) -> String {
    let chain = chain_user_hook(user_hook, true);
    let layout = src_layout_shell(layout);
    let gate = gate_shell();
    let byline = message_prepush_scan_body();

    format!(
        r##"#!/usr/bin/env bash
{MANAGED_MARKER}
# Generated by mockspace. The repository's own .git/hooks/pre-push runs after it.

set -e

{chain}
MOCK_DIR="{mock_rel}"

{layout}

{gate}

# Git feeds `<local-ref> <local-sha> <remote-ref> <remote-sha>` lines on
# stdin. Capture once so both the byline scan and the crate-diff loop below
# can read it (a here-string keeps the loop in this shell so its vars persist).
PREPUSH_STDIN=$(cat)

# The store pushes a data ref with `MOCKSPACE_DATA_REF` naming the ref it
# writes. Such a push carries the engine's own commits of data and no commit of
# a branch, and this gate is a branch's, so it stands down. It does so only when
# every ref being pushed is the one named: a branch pushed beside it is gated.
# Anyone can set the variable by hand, which skips this gate as `--no-verify` does and no further.
if [ -n "${{MOCKSPACE_DATA_REF:-}}" ]; then
    MS_DATA_ANY=""
    MS_DATA_ONLY=1
    while IFS=' ' read -r _ ms_data_sha ms_data_remote _; do
        if [ -z "$ms_data_sha" ]; then
            continue
        fi
        MS_DATA_ANY=1
        if [ "$ms_data_remote" != "$MOCKSPACE_DATA_REF" ]; then
            MS_DATA_ONLY=""
        fi
    done <<< "$PREPUSH_STDIN"
    if [ -n "$MS_DATA_ANY" ] && [ -n "$MS_DATA_ONLY" ]; then
        exit 0
    fi
fi

# Generated files the merge driver kept one side of, with nothing having
# regenerated them since, are a stale document, and a push would publish it.
{KEPT_OURS_SHELL}
if ms_kept_live; then
    echo "blocked: pre-push" >&2
    ms_kept_say
    exit 1
fi

# Byline safety net (runs first, before any launcher work, so it holds
# regardless of install state). The commit-msg hook catches bylines at commit
# time; this catches anything that reached the branch another way.
{byline}
ms_say "pre-push: running mockspace validation..."

# Compute changed crates between remote and local across every ref being
# pushed. Git pre-push hooks receive `<local-ref> <local-sha> <remote-ref>
# <remote-sha>` lines on stdin (per `git help githooks`).
#
# - Existing branches: diff `<remote-sha>..<local-sha>` for crate-path
#   changes; union across all pushed refs.
# - New branches (remote-sha = all zeros): no upstream reference; fall
#   back to full project scope so we don't miss anything.
# `set -e` is in effect from the prelude. `&&-continue` short-circuit
# in the loop body would exit the script if the left side is false, so
# use explicit `if` blocks for every short-circuit.
#
# Empty stdin is what git feeds the hook for a push that is already up to
# date (it runs the hook all the same): the loop does not run, PUSH_REFS stays
# 0, and the push takes the full scope below. With no ref there is no range to
# scope by, and a hook that is fed nothing for another reason must not stand
# down, so an empty push runs everything. A push of deleted refs is told apart
# from it by PUSH_REFS, which counts the lines it was given.
FULL_REASON=""
CHANGED_CRATES=""
PUSH_REPO_ONLY=""
PUSH_NOT_REGISTRY=""
PUSH_REFS=0
PUSH_DELETES=0
PUSH_ROWS_GATED=0
# The trees `mock rows-gate` passed at commit, one to a line, in this worktree's git directory.
MS_ROWS_RECORD=$(git rev-parse --git-path mockspace/gated-rows 2>/dev/null || true)
ms_rows_gated() {{
    local c n=0
    if [ -z "$MS_ROWS_RECORD" ] || [ ! -f "$MS_ROWS_RECORD" ]; then
        return 1
    fi
    if [ -n "$(git rev-list --min-parents=2 "$1..$2" 2>/dev/null)" ]; then
        return 1
    fi
    for c in $(git rev-list "$1..$2" 2>/dev/null); do
        grep -qxF "$(git rev-parse "$c^{{tree}}")" "$MS_ROWS_RECORD" || return 1
        n=$((n + 1))
    done
    [ "$n" -gt 0 ]
}}
while IFS=' ' read -r _local_ref local_sha _remote_ref remote_sha; do
    if [ -z "$local_sha" ]; then
        continue
    fi
    PUSH_REFS=$((PUSH_REFS + 1))
    # A deleted ref (local_sha all zeros, whatever the hash width) publishes no commit, so it adds nothing to lint.
    # It is counted, because a push of nothing but deletions has no scope at all (below).
    if [ -z "${{local_sha//0/}}" ]; then
        PUSH_DELETES=$((PUSH_DELETES + 1))
        continue
    fi
    if [ -n "$remote_sha" ] && [ -z "${{remote_sha//0/}}" ]; then
        FULL_REASON="new branch"
        break
    fi
    # Unknown remote_sha (we never fetched the remote, or it's a stale
    # sha that no longer exists locally): cat-file -e returns non-zero.
    # Treat as new-branch-equivalent and force full scope; otherwise
    # `git diff` would fail closed and silently drop this ref's changes.
    if ! git cat-file -e "$remote_sha" 2>/dev/null; then
        FULL_REASON="remote sha not fetched"
        break
    fi
    # Every commit of the range passed `rows-gate` at commit on the very tree it carries, and
    # none is a merge: the range is console-direct rows alone, already held to the registry
    # check on each tree, so the push lints none of it again.
    if ms_rows_gated "$remote_sha" "$local_sha"; then
        PUSH_ROWS_GATED=$((PUSH_ROWS_GATED + 1))
        continue
    fi
    # A pushed shared input (the project lints, the config) reaches every crate,
    # so it forces the full scope, under its own reason.
    if ! git diff --quiet "$remote_sha".."$local_sha" -- "${{MS_SHARED[@]}}" 2>/dev/null; then
        FULL_REASON="shared input"
        break
    fi
    PUSH_FILES=$(git diff --name-only --no-renames "$remote_sha".."$local_sha" -- "$MOCK_DIR/" 2>/dev/null || true)
    PUSH_CHANGED=$(ms_union "$(ms_crates_of "$PUSH_FILES")" "$(ms_ws_crates_of "$PUSH_FILES")")
    # A dependency input anywhere in the repository, not only under the mock
    # directory the diff above is limited to: cargo-deny reads manifests,
    # lockfiles, its own config and cargo's (`[source]` and `[patch]` sit in
    # `.cargo/config`). A push free of them in every ref is what `--deps-unchanged`
    # below claims, and what lets the dependency gate stand down, so a ref that
    # touches one is not for it. A diff that fails to run counts as a change,
    # which keeps the gate. What cargo-deny reads from outside the repository, the
    # advisory database and the yank state of a crate, moves with no push at all.
    PUSH_DEPS=""
    if ! git diff --quiet "$remote_sha".."$local_sha" -- '*Cargo.toml' '*Cargo.lock' '*deny.toml' '*.cargo/config*' 2>/dev/null; then
        PUSH_DEPS=1
    fi
    if [ -z "$PUSH_CHANGED" ]; then
        # Registry rows are read by the repo lints and by no crate's, so a ref
        # that changes nothing else under the mock directory is for them alone.
        # Anything else that reaches no crate keeps the full run it always had.
        PUSH_OTHER=$(printf '%s\n' "$PUSH_FILES" | grep -v -e '^$' -e "^$MOCK_DIR/registry/" || true)
        if [ -n "$PUSH_FILES" ] && [ -z "$PUSH_OTHER" ] && [ -z "$PUSH_DEPS" ]; then
            PUSH_REPO_ONLY=1
        else
            PUSH_NOT_REGISTRY=1
        fi
        continue
    fi
    if [ -z "$CHANGED_CRATES" ]; then
        CHANGED_CRATES="$PUSH_CHANGED"
    else
        CHANGED_CRATES="$CHANGED_CRATES,$PUSH_CHANGED"
    fi
done <<< "$PREPUSH_STDIN"

# De-duplicate the comma-joined crate list (multiple refs may touch the
# same crate). tr-sort-uniq round trip.
if [ -n "$CHANGED_CRATES" ]; then
    CHANGED_CRATES=$(echo "$CHANGED_CRATES" \
        | tr ',' '\n' \
        | sort -u \
        | grep -v '^$' \
        | tr '\n' ',' \
        | sed 's/,$//')
fi

# Every line was a deletion: no commit is published, so there is nothing for the launcher to
# lint. Without this the loop above leaves every scope variable empty, which is what a push
# with no crate changes looks like too, and the push ran the full project to delete a branch.
# A deletion beside a ref that publishes a commit leaves the scope to that ref.
if [ "$PUSH_REFS" -gt 0 ] && [ "$PUSH_REFS" -eq "$PUSH_DELETES" ]; then
    ms_say "  scope: none (the push deletes refs and publishes no commit)"
    ms_say "pre-push: validation passed."
    ms_chain "$@"
fi

# Every ref publishes only commits the rows gate passed (or deletes): nothing is left to lint.
if [ "$PUSH_ROWS_GATED" -gt 0 ] && [ -z "$FULL_REASON" ] && [ -z "$CHANGED_CRATES" ] \
    && [ -z "$PUSH_REPO_ONLY" ] && [ -z "$PUSH_NOT_REGISTRY" ] \
    && [ $((PUSH_DELETES + PUSH_ROWS_GATED)) -eq "$PUSH_REFS" ]; then
    ms_say "  scope: none (every pushed commit passed the rows gate on its own tree)"
    ms_say "pre-push: validation passed."
    ms_chain "$@"
fi

if ms_nuked; then
    ms_say "  nuked workspace: skipping source checks"
    ARGS=(--lint-only --strict --doc-only)
elif [ -z "$FULL_REASON" ] && [ -z "$CHANGED_CRATES" ] && [ -n "$PUSH_REPO_ONLY" ] && [ -z "$PUSH_NOT_REGISTRY" ]; then
    # No `--doc-only`: the engine skips every source-only lint under it, repo lints included, and the repo lints
    # that read the registry (a citation of a superseded row, a catalogue ignore naming a ticket) are source-only.
    # The flag is checked against whatever is staged when the push runs, not against the pushed commits, so it
    # would also vouch for nothing about them.
    ms_say "  scope: repo lints only (the push changes nothing a crate's lints read)"
    ARGS=(--lint-only --strict --scope infra --deps-unchanged)
elif [ -n "$FULL_REASON" ] || [ -z "$CHANGED_CRATES" ]; then
    ms_say "  scope: full project (${{FULL_REASON:-no crate changes}})"
    ARGS=(--lint-only --strict)
else
    ms_say "  scope: $CHANGED_CRATES"
    ARGS=(--lint-only --strict --scope "$CHANGED_CRATES")
fi

if ! ms_gate pre-push "${{ARGS[@]}}"; then
    exit 1
fi

ms_say "pre-push: validation passed."
ms_chain "$@"
"##
    )
}

// ──────────────────────────────────────────────────────────────────────
// Utilities
// ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod byline_hook_tests {
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use super::*;

    fn scratch(_tag: &str) -> tempfile::TempDir {
        mockspace_manifest::scratch::tempdir().unwrap()
    }

    /// Write `content` as an executable hook and run it (args, stdin, cwd, PATH
    /// all controllable). Returns the exit code.
    fn run_script(
        content: &str,
        args: &[&Path],
        stdin: &str,
        cwd: Option<&Path>,
        path_env: Option<&str>,
    ) -> i32 {
        let dir_guard = scratch("hook");
        let dir = dir_guard.path().to_path_buf();
        let hook = dir.join("hook.sh");
        crate::test_exec::write_executable(&hook, content);
        let mut cmd = Command::new(&hook);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(c) = cwd {
            cmd.current_dir(c);
        }
        if let Some(p) = path_env {
            cmd.env("PATH", p);
        }
        let mut child = cmd.spawn().unwrap();
        // A hook that exits without reading its stdin closes the pipe under the
        // write; that is the hook's answer, and its exit code is the result.
        let mut stdin_pipe = child.stdin.take().unwrap();
        match stdin_pipe.write_all(stdin.as_bytes()) {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => panic!("{e}"),
            _ => {},
        }
        drop(stdin_pipe);
        let code = child.wait().unwrap().code().unwrap_or(-1);
        let _ = std::fs::remove_dir_all(&dir);
        code
    }

    /// A hook that exits without reading its stdin is not a failure of the runner.
    /// The write to the closed pipe is refused, and `unwrap` on it raced the exit
    /// code: with input larger than the pipe holds, the test died on `BrokenPipe`
    /// whenever the hook was quicker than the write.
    #[test]
    fn a_hook_that_exits_without_reading_its_stdin_still_returns_its_code() {
        let big = "x".repeat(4 << 20);
        for _ in 0 .. 5 {
            let code = run_script("#!/bin/sh\nexit 3\n", &[], &big, None, None);
            assert_eq!(code, 3);
        }
    }

    /// A PATH with git + coreutils but WITHOUT the cargo bin, so the durable
    /// pre-push prelude takes the no-launcher branch deterministically.
    fn launcher_free_path() -> String {
        let out = Command::new("sh")
            .arg("-c")
            .arg("command -v git")
            .output()
            .unwrap();
        let gitpath = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let gitdir = Path::new(&gitpath)
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        format!("{gitdir}:/usr/local/bin:/usr/bin:/bin")
    }

    /// A temp git repo with one commit carrying `msg`. Returns (dir, head_sha).
    fn repo_with_commit(msg: &str) -> (tempfile::TempDir, PathBuf, String) {
        let dir_guard = scratch("repo");
        let dir = dir_guard.path().to_path_buf();
        let git = |args: &[&str]| {
            Command::new("git")
                .current_dir(&dir)
                .args(args)
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .output()
                .unwrap()
        };
        git(&["init", "-q", "-b", "main"]);
        std::fs::write(dir.join("f.txt"), "x").unwrap();
        git(&["add", "."]);
        let mf = dir.join("MSG");
        std::fs::write(&mf, msg).unwrap();
        git(&["commit", "-q", "--no-verify", "-F", mf.to_str().unwrap()]);
        let out = git(&["rev-parse", "HEAD"]);
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (dir_guard, dir, sha)
    }

    /// Run the durable pre-push hook against a repo whose HEAD carries `msg`,
    /// as a new-branch push (remote-sha all zeros). Returns the exit code.
    fn run_durable_pre_push(msg: &str) -> i32 {
        let (_g, repo, sha) = repo_with_commit(msg);
        let zero = "0".repeat(40);
        let stdin = format!("refs/heads/main {sha} refs/heads/main {zero}\n");
        let code = run_script(
            &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
            &[],
            &stdin,
            Some(&repo),
            Some(&launcher_free_path()),
        );
        let _ = std::fs::remove_dir_all(&repo);
        code
    }

    // The hook's contract is now that it delegates to the configured message
    // lints. What those lints decide is their own concern and is tested where
    // they live, in the pack; duplicating policy assertions here would recreate
    // the very drift this change removed.

    /// Run the generated commit-msg hook with `launcher` first on PATH.
    ///
    /// `launcher` is a stub script standing in for `mock`, so the hook's own
    /// behaviour is observable without building or invoking the real engine.
    fn run_commit_msg_with_launcher(msg: &str, stub: Option<&str>) -> i32 {
        let dir_guard = scratch("msg");
        let dir = dir_guard.path().to_path_buf();
        let msgfile = dir.join("COMMIT_EDITMSG");
        std::fs::write(&msgfile, msg).unwrap();

        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        if let Some(body) = stub {
            let mock = bin.join("mock");
            crate::test_exec::write_executable(&mock, body);
        }
        // Only the stub dir plus the bare minimum, so a real `mock` installed on
        // this machine cannot leak into the test.
        let path = format!("{}:/usr/bin:/bin", bin.display());
        let code = run_script(
            &gen_commit_msg(&dir.join("no-user-hook")),
            &[&msgfile],
            "",
            None,
            Some(&path),
        );
        let _ = std::fs::remove_dir_all(&dir);
        code
    }

    #[test]
    fn the_commit_msg_hook_hands_the_message_to_the_launcher() {
        // The stub records its arguments and passes, so this asserts the exact
        // command shape the engine is invoked with.
        let dir_guard = scratch("args");
        let dir = dir_guard.path().to_path_buf();
        let out = dir.join("args.txt");
        let stub = format!(
            "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" > {}\nexit 0\n",
            out.display()
        );
        assert_eq!(run_commit_msg_with_launcher("feat: x", Some(&stub)), 0);
        let recorded = std::fs::read_to_string(&out).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(recorded.contains("check-message"), "got: {recorded}");
        assert!(
            recorded.contains("--domain commit-message"),
            "got: {recorded}"
        );
        assert!(recorded.contains("--gate commit"), "got: {recorded}");
        assert!(recorded.contains("--file"), "got: {recorded}");
    }

    #[test]
    fn the_commit_msg_hook_fails_when_the_lints_reject() {
        let stub = "#!/usr/bin/env bash\nexit 1\n";
        assert_eq!(run_commit_msg_with_launcher("feat: x", Some(stub)), 1);
    }

    #[test]
    fn the_commit_msg_hook_fails_closed_with_no_launcher() {
        // Guessing a weaker policy here would contradict the configured one, so
        // the gate refuses and says how to install the launcher instead. Same
        // treatment every other anomalous state gets.
        assert_eq!(run_commit_msg_with_launcher("feat: x", None), 1);
    }

    #[test]
    fn an_empty_or_missing_message_file_is_not_the_hooks_business() {
        // git calls commit-msg with a path; if there is nothing there, there is
        // nothing to lint, and erroring would block on git's own behaviour.
        let dir_guard = scratch("nofile");
        let dir = dir_guard.path().to_path_buf();
        let missing = dir.join("does-not-exist");
        let code = run_script(
            &gen_commit_msg(&dir.join("no-user-hook")),
            &[&missing],
            "",
            None,
            Some("/usr/bin:/bin"),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(code, 0);
    }

    // The durable gate's own contract: discover, then delegate or block. It
    // carries no policy of its own, so none of these assert on byline content.

    #[test]
    fn durable_ignores_a_repo_it_does_not_govern() {
        // No mockspace.toml. The gate must not block, or it would hijack every
        // unrelated repo on the machine that ever had core.hooksPath set.
        assert_eq!(run_durable_pre_push("fix: normal commit"), 0);
    }

    /// A repo with a `mockspace.toml`, optionally with an executable generated
    /// hook stub, run through the durable pre-push. Returns the exit code.
    fn durable_in_project(config: &str, stub: Option<&str>) -> i32 {
        let (_g, repo, sha) = repo_with_commit("fix: whatever");
        std::fs::write(repo.join("mockspace.toml"), config).unwrap();
        if let Some(body) = stub {
            let hooks = repo.join("mock/target/hooks");
            std::fs::create_dir_all(&hooks).unwrap();
            let path = hooks.join("pre-push");
            crate::test_exec::write_executable(&path, body);
        }
        let zero = "0".repeat(40);
        let stdin = format!("refs/heads/main {sha} refs/heads/main {zero}\n");
        let code = run_script(
            &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
            &[],
            &stdin,
            Some(&repo),
            Some(&launcher_free_path()),
        );
        let _ = std::fs::remove_dir_all(&repo);
        code
    }

    #[test]
    fn durable_delegates_to_the_generated_hook_when_initialised() {
        // A stub exiting 42 proves the delegation actually happened rather than
        // the durable hook deciding for itself.
        let code = durable_in_project(
            "mock_dir = \"mock\"\n",
            Some("#!/usr/bin/env bash\nexit 42\n"),
        );
        assert_eq!(code, 42, "durable pre-push did not delegate");
    }

    #[test]
    fn durable_blocks_an_uninitialised_project_at_all_scope() {
        let code = durable_in_project(
            "mock_dir = \"mock\"\nuninitialised_blocks = \"all\"\n",
            None,
        );
        assert_eq!(code, 1, "expected a block at 'all' scope");
    }

    #[test]
    fn durable_passes_an_uninitialised_project_outside_the_surface() {
        // Default `surface` scope with nothing staged under mock/: the gate
        // governs the design surface, so unrelated work passes.
        let code = durable_in_project("mock_dir = \"mock\"\n", None);
        assert_eq!(code, 0, "surface scope must not block work outside it");
    }

    /// The repository's own hook, under `.git/hooks/<name>`: records its
    /// arguments and its stdin to `own.log` at the repo root, then exits `code`.
    fn plant_own_hook(repo: &Path, name: &str, code: i32) -> PathBuf {
        let hooks = repo.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        let path = hooks.join(name);
        crate::test_exec::write_executable(
            &path,
            format!(
                "#!/usr/bin/env bash\nlog=\"$(git rev-parse --show-toplevel)/own.log\"\n\
                 printf 'args:%s\\n' \"$*\" >> \"$log\"\ncat >> \"$log\"\nexit {code}\n"
            ),
        );
        path
    }

    fn own_log(repo: &Path) -> Option<String> {
        std::fs::read_to_string(repo.join("own.log")).ok()
    }

    fn refs_line(sha: &str) -> String {
        format!("refs/heads/main {sha} refs/heads/main {}\n", "0".repeat(40))
    }

    /// The durable pre-push over a repo carrying an own hook that exits 42,
    /// with `config` as its `mockspace.toml` where given and `generated` as an
    /// executable generated hook where given. Returns the exit code and the
    /// own hook's log, if it ran.
    fn durable_with_own_hook(
        config: Option<&str>,
        generated: Option<&str>,
    ) -> (i32, Option<String>) {
        let (_g, repo, sha) = repo_with_commit("fix: whatever");
        if let Some(c) = config {
            std::fs::write(repo.join("mockspace.toml"), c).unwrap();
        }
        if let Some(body) = generated {
            let hooks = repo.join("mock/target/hooks");
            std::fs::create_dir_all(&hooks).unwrap();
            let path = hooks.join("pre-push");
            crate::test_exec::write_executable(&path, body);
        }
        plant_own_hook(&repo, "pre-push", 42);
        let code = run_script(
            &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
            &[],
            &refs_line(&sha),
            Some(&repo),
            Some(&launcher_free_path()),
        );
        let log = own_log(&repo);
        let _ = std::fs::remove_dir_all(&repo);
        (code, log)
    }

    #[test]
    fn durable_chains_to_the_repositorys_own_hook_where_it_governs_nothing() {
        // No mockspace.toml, so the gate has nothing to say; the hook under
        // .git/hooks, which git never reads while core.hooksPath points at the
        // gate, still runs, on the same refs, and its exit is the push's.
        let (code, log) = durable_with_own_hook(None, None);
        assert_eq!(code, 42, "the own hook's exit status is the hook's");
        let log = log.expect("the own hook ran");
        assert!(
            log.contains("refs/heads/main"),
            "the refs reached it: {log}"
        );
    }

    #[test]
    fn durable_chains_after_passing_an_uninitialised_project_outside_the_surface() {
        let (code, log) = durable_with_own_hook(Some("mock_dir = \"mock\"\n"), None);
        assert_eq!(code, 42);
        assert!(log.is_some_and(|l| l.contains("refs/heads/main")));
    }

    #[test]
    fn durable_never_chains_past_a_block() {
        let (code, log) = durable_with_own_hook(
            Some("mock_dir = \"mock\"\nuninitialised_blocks = \"all\"\n"),
            None,
        );
        assert_eq!(code, 1, "the block stands");
        assert!(log.is_none(), "nothing runs past a refusal");
    }

    #[test]
    fn durable_chains_from_a_linked_worktree_to_the_clones_own_hook() {
        // Every agent here works from a worktree, whose own git dir has no
        // hooks; the clone's does, and that is where the chain has to look.
        let (_g, clone, sha) = repo_with_commit("fix: whatever");
        plant_own_hook(&clone, "pre-push", 42);
        let wt_guard = scratch("wt");
        let wt = wt_guard.path().to_path_buf();
        let _ = std::fs::remove_dir(&wt);
        let out = Command::new("git")
            .args(["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "side"])
            .current_dir(&clone)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let code = run_script(
            &mockspace_manifest::gate::durable_hook("pre-push", HOOK_VERSION),
            &[],
            &refs_line(&sha),
            Some(&wt),
            Some(&launcher_free_path()),
        );
        assert_eq!(code, 42, "the clone's own hook ran from the worktree");
        // the hook runs with the worktree as its working directory, so its
        // log lands there: what is shared is the hook, not the tree
        assert!(own_log(&wt).is_some_and(|l| l.contains("refs/heads/main")));
        assert!(own_log(&clone).is_none());
        let _ = std::fs::remove_dir_all(&wt);
        let _ = std::fs::remove_dir_all(&clone);
    }

    #[test]
    fn the_generated_commit_msg_chains_on_its_two_early_passes() {
        // no message file, or a path that is not one: passes that used to be
        // bare exits, and the own hook runs on them too
        let (_g, repo, _) = repo_with_commit("fix: whatever");
        let own = plant_own_hook(&repo, "commit-msg", 42);
        let hook = gen_commit_msg(&own);
        assert_eq!(
            run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
            42
        );
        let missing = repo.join("no-such-file");
        assert_eq!(
            run_script(
                &hook,
                &[&missing],
                "",
                Some(&repo),
                Some(&launcher_free_path())
            ),
            42
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn durable_leaves_the_chain_to_the_generated_hook_when_initialised() {
        // The generated hook chains at its own tail; a stub that does not is
        // how the durable gate is shown not to chain a second time.
        let (code, log) = durable_with_own_hook(
            Some("mock_dir = \"mock\"\n"),
            Some("#!/usr/bin/env bash\nexit 0\n"),
        );
        assert_eq!(code, 0);
        assert!(log.is_none(), "the delegate owns the chain");
    }

    #[test]
    fn the_generated_pre_commit_chains_on_the_pass_with_nothing_staged() {
        // The early pass, which used to be a bare exit, is where a commit with
        // nothing on the design surface leaves; the own hook runs there too.
        let (_g, repo, _) = repo_with_commit("fix: whatever");
        let own = plant_own_hook(&repo, "pre-commit", 42);
        let hook = gen_pre_commit("mock", &HookLayout::of(&["crates"]), &own);
        let code = run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path()));
        assert_eq!(code, 42, "the own hook's exit is the commit's");
        assert!(
            own_log(&repo).is_some_and(|l| l.starts_with("args:\n")),
            "no arguments, none forwarded"
        );
        // and an own hook that passes leaves the commit passing
        plant_own_hook(&repo, "pre-commit", 0);
        let _ = std::fs::remove_file(repo.join("own.log"));
        assert_eq!(
            run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
            0
        );
        assert!(own_log(&repo).is_some());
        // and none at all is the pass as it was
        let _ = std::fs::remove_file(&own);
        assert_eq!(
            run_script(&hook, &[], "", Some(&repo), Some(&launcher_free_path())),
            0
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    /// A PATH whose `mock` and `cargo` are stubs: the launcher swallows the
    /// batch it is handed, and `cargo mock` appends `gate` to the own log so the
    /// order of the gate and the own hook can be read off one file.
    fn stubbed_path(repo: &Path) -> String {
        let bin = repo.join("stub-bin");
        std::fs::create_dir_all(&bin).unwrap();
        for (name, body) in [
            ("mock", "#!/usr/bin/env bash\ncat >/dev/null\nexit 0\n"),
            (
                "cargo",
                "#!/usr/bin/env bash\necho gate >> \"$(git rev-parse --show-toplevel)/own.log\"\nexit 0\n",
            ),
        ] {
            let p = bin.join(name);
            crate::test_exec::write_executable(&p, body);
        }
        format!("{}:{}", bin.display(), launcher_free_path())
    }

    #[test]
    fn the_generated_pre_push_hands_the_captured_refs_to_the_own_hook_after_the_gate() {
        // The own hook ran first once, ahead of this hook's capture of stdin,
        // so a hook that reads the refs, which a release gate does, took them
        // from the scan. Now the scan captures, the gate runs, and the own hook
        // gets the same refs replayed.
        let (_g, repo, sha) = repo_with_commit("fix: whatever");
        std::fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
        let own = plant_own_hook(&repo, "pre-push", 0);
        let hook = gen_pre_push("mock", &HookLayout::of(&["crates"]), &own);
        let path = stubbed_path(&repo);
        let code = run_script(&hook, &[], &refs_line(&sha), Some(&repo), Some(&path));
        let log = own_log(&repo).unwrap_or_default();
        assert_eq!(code, 0, "{log}");
        let gate = log.find("gate\n").expect("the gate ran");
        let own_at = log.find("args:").expect("the own hook ran");
        assert!(gate < own_at, "the gate runs before the own hook: {log}");
        assert!(
            log[own_at ..].contains(&format!("refs/heads/main {sha}")),
            "the refs were replayed: {log}"
        );
        // and the own hook's refusal is the push's
        plant_own_hook(&repo, "pre-push", 42);
        assert_eq!(
            run_script(&hook, &[], &refs_line(&sha), Some(&repo), Some(&path)),
            42
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn the_generated_commit_msg_hands_the_message_file_to_the_own_hook_after_the_lints() {
        let (_g, repo, _) = repo_with_commit("fix: whatever");
        let msgfile = repo.join("COMMIT_EDITMSG");
        std::fs::write(&msgfile, "fix: a message\n").unwrap();
        let own = plant_own_hook(&repo, "commit-msg", 42);
        let hook = gen_commit_msg(&own);
        let path = stubbed_path(&repo);
        let code = run_script(&hook, &[&msgfile], "", Some(&repo), Some(&path));
        assert_eq!(code, 42);
        let log = own_log(&repo).unwrap_or_default();
        assert!(
            log.contains(&format!("args:{}", msgfile.display())),
            "{log}"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn the_generated_pre_push_hook_pipes_messages_to_the_launcher() {
        // Asserted on the generated text rather than by running it: the body
        // needs a real repo with pushable refs, which the durable tests cover.
        let h = gen_pre_push("mock", &HookLayout::of(&["crates"]), std::path::Path::new("/dev/null"));
        assert!(h.contains("check-message"));
        assert!(h.contains("--domain commit-message"));
        assert!(h.contains("--gate push"));
        // fails closed rather than guessing a policy
        assert!(h.contains("no mockspace launcher on PATH"));
        assert!(
            !h.contains("co-authored-by"),
            "policy must not be baked into the hook"
        );
    }

    #[test]
    fn a_push_of_nothing_but_the_stores_data_ref_is_not_gated() {
        // With no launcher on PATH the gate fails closed, so an exit of 0 here is the hook
        // standing down and nothing else.
        let (_g, repo, sha) = repo_with_commit("data: mock\n");
        let zero = "0".repeat(40);
        let data = "refs/heads/mock/research";
        let hook = gen_pre_push("mock", &HookLayout::of(&["crates"]), std::path::Path::new("/dev/null"));
        let run = |marker: Option<&str>, stdin: &str| {
            let script = match marker {
                Some(m) => hook.replacen('\n', &format!("\nexport {}={m}\n", mockspace_store::DATA_REF_ENV), 1),
                None => hook.clone(),
            };
            run_script(&script, &[], stdin, Some(&repo), Some(&launcher_free_path()))
        };
        let only_data = format!("{sha} {sha} {data} {zero}\n");
        assert_eq!(run(Some(data), &only_data), 0, "the store's own push was gated");
        // the controls: the same push unmarked, a branch beside the data ref, another ref named
        assert_ne!(run(None, &only_data), 0, "an unmarked push of that ref passed ungated");
        let with_branch = format!("{only_data}refs/heads/main {sha} refs/heads/main {zero}\n");
        assert_ne!(run(Some(data), &with_branch), 0, "a branch pushed beside the data ref passed ungated");
        assert_ne!(run(Some("refs/heads/mock/other"), &only_data), 0);
        assert_ne!(run(Some(data), ""), 0, "a push of no ref passed ungated");
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn the_pre_push_scan_emits_one_record_per_commit_including_an_empty_message() {
        // Behavioural, not textual. The previous version of this test asserted
        // substrings of the generated script, so it passed on a script whose
        // pipeline never ran, failed on a strictly better implementation, and
        // would not have caught the blob shape returning under another variable
        // name. This runs the real body against a real repo and reads what the
        // launcher actually receives.
        //
        // The empty-message commit is the point: `empty-subject` is the only
        // finding a permissive commit-style config can produce, so a gate that
        // drops empty records checks nothing at all.
        let dir_guard = scratch("prepush_records");
        let dir = dir_guard.path().to_path_buf();
        let out = dir.join("stdin.bin");
        let bin_guard = scratch("prepush_bin");
        let bin = bin_guard.path().to_path_buf();
        let stub = bin.join("mock");
        crate::test_exec::write_executable(
            &stub,
            format!("#!/usr/bin/env bash\ncat > {}\nexit 0\n", out.display()),
        );

        let (_g, repo, _sha) = repo_with_commit("feat: first subject\n");
        let git = |args: &[&str]| {
            Command::new("git")
                .current_dir(&repo)
                .args(args)
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .output()
                .unwrap()
        };
        git(&["commit", "-q", "--no-verify", "--allow-empty", "-m", "fix: second subject"]);
        git(&[
            "commit",
            "-q",
            "--no-verify",
            "--allow-empty",
            "--allow-empty-message",
            "-m",
            "",
        ]);
        let head = String::from_utf8_lossy(&git(&["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();

        // A new branch: remote sha all zeros, so the body takes the widening
        // path and scans everything not already on a remote.
        let prepush_stdin = format!("refs/heads/main {head} refs/heads/main {}", "0".repeat(40));
        let script = format!(
            "#!/usr/bin/env bash\nset -u\nPREPUSH_STDIN=$(cat)\n{}",
            message_prepush_scan_body()
        );
        let path_env = format!("{}:{}", bin.display(), launcher_free_path());
        let code = run_script(&script, &[], &prepush_stdin, Some(&repo), Some(&path_env));

        let got = std::fs::read(&out).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&bin);
        let _ = std::fs::remove_dir_all(&repo);

        assert_eq!(code, 0, "the stub passes, so the gate must pass");

        let text = String::from_utf8_lossy(&got);
        let records: Vec<&str> = text.split('\0').filter(|r| !r.is_empty()).collect();
        assert_eq!(
            records.len(),
            3,
            "one record per commit, empty message included. got: {text:?}"
        );

        let bodies: Vec<&str> = records
            .iter()
            .map(|r| r.split_once('\x1f').expect("every record is labelled").1)
            .collect();
        assert!(
            bodies.iter().any(|b| b.starts_with("feat: first subject")),
            "got: {bodies:?}"
        );
        assert!(
            bodies.iter().any(|b| b.starts_with("fix: second subject")),
            "got: {bodies:?}"
        );
        assert!(
            bodies.iter().any(|b| b.trim().is_empty()),
            "the empty message must reach the launcher. got: {bodies:?}"
        );
    }

    /// A launcher stub standing in for the push-tier policy: it refuses any
    /// batch carrying a record that contains `BADMSG`.
    fn policy_stub_path() -> (tempfile::TempDir, PathBuf, String) {
        let bin_guard = scratch("policy_bin");
        let bin = bin_guard.path().to_path_buf();
        let stub = bin.join("mock");
        crate::test_exec::write_executable(
            &stub,
            "#!/usr/bin/env bash\nif cat | tr '\\0' '\\n' | grep -q BADMSG; then exit 1; fi\nexit 0\n",
        );
        let path = format!("{}:{}", bin.display(), launcher_free_path());
        (bin_guard, bin, path)
    }

    /// A clone with a bare `origin`, trunk `main` carrying a published commit
    /// whose message the policy rejects, and `feature` already pushed and then
    /// merged with the trunk. Returns (clone, remote, old feature tip on the
    /// remote, local feature tip).
    fn feature_that_merged_a_bad_published_trunk_commit() -> (tempfile::TempDir, tempfile::TempDir, PathBuf, PathBuf, String, String) {
        let remote_guard = scratch("remote");
        let remote = remote_guard.path().to_path_buf();
        let clone_guard = scratch("clone");
        let clone = clone_guard.path().to_path_buf();
        let env = |c: &mut Command| {
            c.env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t");
        };
        let git_in = |dir: &Path, args: &[&str]| -> String {
            let mut c = Command::new("git");
            c.current_dir(dir).args(args);
            env(&mut c);
            let out = c.output().unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        git_in(&remote, &["init", "-q", "--bare", "-b", "main"]);
        git_in(&clone, &["init", "-q", "-b", "main"]);
        git_in(&clone, &["remote", "add", "origin", remote.to_str().unwrap()]);
        git_in(&clone, &["commit", "-q", "--allow-empty", "-m", "chore: root"]);
        git_in(&clone, &["push", "-q", "origin", "main"]);
        git_in(&clone, &["switch", "-q", "-c", "feature"]);
        git_in(&clone, &["commit", "-q", "--allow-empty", "-m", "feat: first"]);
        git_in(&clone, &["push", "-q", "origin", "feature"]);
        let pushed = git_in(&clone, &["rev-parse", "HEAD"]);
        git_in(&clone, &["switch", "-q", "main"]);
        git_in(&clone, &["commit", "-q", "--allow-empty", "-m", "BADMSG trunk"]);
        git_in(&clone, &["push", "-q", "origin", "main"]);
        git_in(&clone, &["switch", "-q", "feature"]);
        git_in(&clone, &["merge", "-q", "--no-ff", "-m", "chore: merge main", "main"]);
        let tip = git_in(&clone, &["rev-parse", "HEAD"]);
        (clone_guard, remote_guard, clone, remote, pushed, tip)
    }

    #[test]
    fn a_published_trunk_commit_merged_into_a_pushed_branch_is_not_rescanned() {
        // The trunk commit failing the policy is already on the remote, so no
        // push can change it. Re-validating it blocked every push of every
        // branch that merged the trunk. Runs the real body against a real
        // clone and remote, with a stub launcher applying the policy.
        let (_cg, _rg, clone, remote, pushed, tip) = feature_that_merged_a_bad_published_trunk_commit();
        let (_bg, bin, path) = policy_stub_path();
        let script = format!(
            "#!/usr/bin/env bash\nset -u\nPREPUSH_STDIN=$(cat)\n{}",
            message_prepush_scan_body()
        );
        let line = format!("refs/heads/feature {tip} refs/heads/feature {pushed}");
        let code = run_script(&script, &[], &line, Some(&clone), Some(&path));
        assert_eq!(code, 0, "only the merge commit is new to the remote");

        // the negative: a new unpublished commit with a bad message is still caught
        let mut c = Command::new("git");
        c.current_dir(&clone)
            .args(["commit", "-q", "--allow-empty", "-m", "BADMSG new"])
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t");
        assert!(c.output().unwrap().status.success());
        let new_tip = String::from_utf8_lossy(
            &Command::new("git")
                .current_dir(&clone)
                .args(["rev-parse", "HEAD"])
                .output()
                .unwrap()
                .stdout,
        )
        .trim()
        .to_string();
        let line = format!("refs/heads/feature {new_tip} refs/heads/feature {pushed}");
        let code = run_script(&script, &[], &line, Some(&clone), Some(&path));
        assert_eq!(code, 1, "a commit this push publishes for the first time is still validated");

        for d in [&clone, &remote, &bin] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

#[cfg(test)]
mod generated_pre_commit_tests {
    use std::process::Command;

    use super::*;

    /// A real git repository with the generated hook in it, run for real.
    ///
    /// Asserting on the generated text would pass for a script that never runs,
    /// which is the defect being fixed: the hook was syntactically fine and
    /// exited 0 before reaching anything.
    fn run_hook(stage: &[(&str, &str)], mock_rel: &str) -> String {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(root)
                .output()
                .expect("git runs")
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@example.invalid"]);
        git(&["config", "user.name", "t"]);
        for (path, body) in stage {
            let p = root.join(path);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&p, body).unwrap();
            git(&["add", path]);
        }
        let hook = root.join("hook.sh");
        fs::write(
            &hook,
            gen_pre_commit(mock_rel, &HookLayout::of(&["crates"]), &root.join("no-user-hook")),
        )
        .unwrap();
        let out = Command::new("bash")
            .arg(&hook)
            .current_dir(root)
            // the hook runs `cargo mock`, which writes the durable hooks under the
            // home it is given, and this test is not about them
            .env("HOME", root)
            .env_remove("XDG_CONFIG_HOME")
            .env("MOCKSPACE_VERBOSE", "1")
            .output()
            .expect("bash runs");
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    }

    /// The discriminator: the line the hook prints once it has decided to run.
    const ENTERED: &str = "mockspace changes detected";

    #[test]
    fn a_staged_config_at_the_repository_root_enters_the_gate() {
        let out = run_hook(&[("mockspace.toml", "project_name = \"x\"\n")], "mock");
        assert!(
            out.contains(ENTERED),
            "`mockspace.toml` at the repository root is the design surface once \
             relocated, and a commit changing a field type there invalidates \
             every registry row at once. The hook matched only paths under the \
             mock directory, so this was the one commit that ran no validation. \
             Hook said:\n{out}"
        );
    }

    #[test]
    fn a_staged_config_inside_the_mock_directory_enters_the_gate() {
        let out = run_hook(&[("mock/mockspace.toml", "project_name = \"x\"\n")], "mock");
        assert!(out.contains(ENTERED), "hook said:\n{out}");
    }

    /// The control. Without it the two above are equally consistent with a hook
    /// that enters the gate for every commit, which guards nothing and would
    /// make every unrelated commit pay for a build.
    #[test]
    fn a_commit_touching_nothing_of_the_surface_exits_early() {
        let out = run_hook(&[("src/unrelated.rs", "fn main() {}\n")], "mock");
        assert!(
            !out.contains(ENTERED),
            "work outside the design surface passes untouched, or the two arms \
             above establish nothing. Hook said:\n{out}"
        );
    }

    /// What the hook printed about the mode it chose.
    const DOC_ONLY: &str = "(doc-only)";

    /// The same staged tree, and what each side of the flag says about it.
    ///
    /// The hook claims `--doc-only` and the engine verifies the claim, so the
    /// two answer the same question and have to answer it the same way. They
    /// did not: the hook asked which `.rs` files sit under a source directory
    /// and the engine asked which `.rs` files exist anywhere under the mock
    /// tree, so a staged probe made the two disagree and no commit could
    /// satisfy both. They ask the same question now, and every arm below
    /// asserts that rather than asserting either answer on its own.
    fn both_sides(stage: &[(&str, &str)]) -> (bool, bool) {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(root)
                .output()
                .expect("git runs")
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@example.invalid"]);
        git(&["config", "user.name", "t"]);
        for (path, body) in stage {
            let p = root.join(path);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&p, body).unwrap();
            git(&["add", path]);
        }
        let hook = root.join("hook.sh");
        fs::write(
            &hook,
            gen_pre_commit("mock", &HookLayout::of(&["crates"]), &root.join("no-user-hook")),
        )
        .unwrap();
        let out = Command::new("bash")
            .arg(&hook)
            .current_dir(root)
            .env("MOCKSPACE_VERBOSE", "1")
            .output()
            .expect("bash runs");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let hook_claims_doc_only = printed.contains(DOC_ONLY);
        let mock = root.join("mock");
        let layout =
            mockspace_lint_rules::src_layout::SrcLayout::new(&mock, &[mock.join("crates")]);
        let engine_allows_doc_only =
            crate::entry::escape_hatch::verify_doc_only(root, "mock", &layout).is_none();
        (hook_claims_doc_only, engine_allows_doc_only)
    }

    #[test]
    fn a_probe_staged_beside_a_doc_change_is_still_doc_only() {
        // The case that refused a merge with nothing wrong with it. Merging a
        // trunk into a branch stages every probe the trunk added, so a round
        // whose own change is one design template could not commit its merge.
        //
        // A probe is not source to either phase gate: both ask `SrcLayout`, and
        // `research/` is not a declared source directory. So the commit is
        // doc-only and both sides say so.
        let (hook, engine) = both_sides(&[
            ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
            ("mock/research/p01/probe.rs", "fn p() {}\n"),
        ]);
        assert!(hook, "a probe is not source to any gate, so the flag holds");
        assert_eq!(
            hook, engine,
            "the hook claims the flag and the engine verifies the claim, so the \
             two answer the same question about the same tree"
        );
    }

    #[test]
    fn a_tool_staged_beside_a_doc_change_is_still_doc_only() {
        // The same reading one directory over. `tools/` is not a declared source
        // directory either. `lints/` is a shared input and runs everything, which
        // the arms in `hooks_src_dirs_tests` pin.
        let (hook, engine) = both_sides(&[
            ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
            ("mock/tools/a-tool/src/lib.rs", "fn t() {}\n"),
        ]);
        assert!(hook, "a tool is not source to any gate");
        assert_eq!(hook, engine, "the two sides disagree about the same tree");
    }

    /// The control that stops the two above from passing against a flag that is
    /// claimed for everything, which would skip source lints on staged source
    /// and is the one thing it must never do.
    #[test]
    fn crate_source_staged_is_not_doc_only() {
        let (hook, engine) = both_sides(&[
            ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
            ("mock/crates/foo/src/lib.rs", "fn x() {}\n"),
        ]);
        assert!(!hook, "source under a declared source directory is source");
        assert_eq!(hook, engine, "the two sides disagree about the same tree");
    }

    /// And the other end: a doc change alone is what the flag exists for.
    #[test]
    fn a_doc_change_alone_is_doc_only() {
        let (hook, engine) = both_sides(&[("mock/crates/foo/DESIGN.md.tmpl", "x\n")]);
        assert!(hook, "the flag exists for exactly this commit");
        assert_eq!(hook, engine, "the two sides disagree about the same tree");
    }

    /// The hook and the engine agree on a declared source directory other than
    /// `crates`.
    ///
    /// `src_dirs` defaults to `crates`, and every repository here leaves it
    /// alone, so a hook that wrote `crates/` as a literal and the engine's
    /// declared layout asked one question in practice. They stopped agreeing the
    /// moment a project declared another source directory: the hook claimed
    /// `--doc-only` over source under it and the guard refused, the deadlock the
    /// default case had already lost. The hook is now generated from the
    /// declaration, so both read the same list.
    ///
    /// `changelist_lock` and `changelist_required` both carry arms over
    /// `["crates", "libs"]`, so the shape is real rather than hypothetical.
    #[test]
    fn the_hook_and_the_engine_agree_on_a_declared_source_directory_outside_crates() {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(root)
                .output()
                .expect("git runs")
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@example.invalid"]);
        git(&["config", "user.name", "t"]);
        for (path, body) in [
            ("mock/crates/foo/DESIGN.md.tmpl", "x\n"),
            ("mock/libs/bar/src/lib.rs", "fn b() {}\n"),
        ] {
            let p = root.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, body).unwrap();
            git(&["add", path]);
        }
        let hook = root.join("hook.sh");
        fs::write(
            &hook,
            gen_pre_commit("mock", &HookLayout::of(&["crates", "libs"]), &root.join("no-user-hook")),
        )
        .unwrap();
        let out = Command::new("bash")
            .arg(&hook)
            .current_dir(root)
            .env("MOCKSPACE_VERBOSE", "1")
            .output()
            .expect("bash runs");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            printed.contains("crates: bar,foo"),
            "the hook found both crates through the declared directories, and \
             an early exit prints nothing: {printed}"
        );
        let hook_claims_doc_only = printed.contains(DOC_ONLY);

        // The project declares both, which is what makes `mock/libs/bar/src`
        // source and what the hook has no way to learn.
        let mock = root.join("mock");
        let layout = mockspace_lint_rules::src_layout::SrcLayout::new(&mock, &[
            mock.join("crates"),
            mock.join("libs"),
        ]);
        let engine_allows_doc_only =
            crate::entry::escape_hatch::verify_doc_only(root, "mock", &layout).is_none();

        assert_eq!(
            hook_claims_doc_only, engine_allows_doc_only,
            "the hook claims the flag and the guard verifies the claim, so the two \
             answer the same question about the same tree"
        );
    }

    /// Source under a declared directory and nothing under `crates/` is scoped
    /// to its own crate.
    ///
    /// `CHANGED_CRATES` is built from the declaration, so the crate is found, the
    /// hook does not take the `infrastructure-only` branch, and the crate lints
    /// run over the source that was staged. Scoping it to `infra` would not fail
    /// anything: green is what that looks like, so the arm asserts the crate
    /// named and the branch not taken.
    #[test]
    fn source_under_a_declared_directory_alone_is_scoped_to_its_crate() {
        let tmp = mockspace_manifest::scratch::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(root)
                .output()
                .expect("git runs")
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@example.invalid"]);
        git(&["config", "user.name", "t"]);
        // Nothing under `crates/`, which is the whole of the case. Anything
        // under `mock/` puts the hook past its own early exit, so one source
        // file is the entire fixture.
        for (path, body) in [("mock/libs/bar/src/lib.rs", "fn b() {}\n")] {
            let p = root.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, body).unwrap();
            git(&["add", path]);
        }
        let hook = root.join("hook.sh");
        fs::write(
            &hook,
            gen_pre_commit("mock", &HookLayout::of(&["crates", "libs"]), &root.join("no-user-hook")),
        )
        .unwrap();
        let out = Command::new("bash")
            .arg(&hook)
            .current_dir(root)
            .env("MOCKSPACE_VERBOSE", "1")
            .output()
            .expect("bash runs");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );

        assert!(
            printed.contains("crates: bar"),
            "the hook found the crate through the declared directory, and an early \
             exit prints nothing: {printed}"
        );
        assert!(
            !printed.contains("infrastructure-only"),
            "staged source scoped to `infra`, so no crate lint ran over it: {printed}"
        );
    }
}
