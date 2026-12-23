//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::*;

/// Generate the check-message.sh hook: route every authored message a tool is
/// about to produce through the configured message lints.
///
/// # The hole this closes
///
/// The predecessor matched `git commit` inside `tool_input.command` and nothing
/// else. Three consequences, all of which let real violations through for months:
///
/// 1. It fired for `Bash` only. When first-class `git-commit`-style MCP tools
///    arrived, they were not `Bash`, so the hook never ran and every commit made
///    through one was unchecked.
/// 2. It never looked at `gh pr create`, so pull-request bodies were never
///    checked by anything. A forge body does not pass through git either, so no
///    git hook covered them; there was no layer at all.
/// 3. It extracted trailers with `grep -oiE 'co-authored-by:[^"]*'`, whose
///    `[^"]` stops at the first double quote, so a heredoc or single-quoted body
///    was mis-read.
///
/// So this hook matches **every** tool, decides relevance from the tool name and
/// the whole serialised input rather than from one field, and reads any file
/// passed by `-F` or `--body-file` so a message handed over indirectly is still
/// inspected. Policy itself lives in the lints; this only decides what to submit
/// and under which domain.
///
/// # What it cannot see
///
/// Who a commit will be by. A tool call carries the message, and the author and
/// committer are settled later by git, from configuration and environment that
/// this hook does not read, so the lints are handed none here. The `commit-msg`
/// and `pre-push` git hooks read them from git itself, and they are where an
/// agent identity is refused.
pub(crate) fn builtin_check_message(cfg: &Config) -> String {
    let mock_rel = cfg
        .mock_dir
        .strip_prefix(&cfg.repo_root)
        .unwrap_or(&cfg.mock_dir)
        .to_string_lossy()
        .to_string();
    let _ = mock_rel;
    let launcher_lookup = super::helpers::find_launcher(&format!(
        "the message gate cannot run: no mockspace launcher on PATH. Policy is configured in {mock_rel}/agent/config.toml and enforced by the engine, so guessing a weaker rule here would contradict it. Install with: cargo install cargo-mock"
    ));
    let message_guard = message_guard_chain(cfg.agent.message_guard.as_deref());
    let command_tree = super::command_tree::command_tree();
    let command_message = super::command_message::COMMAND_MESSAGE;
    let unread = super::unread::refuses("message check");
    format!(
        r##"#!/usr/bin/env bash
# @matchers: *
# Built-in mockspace hook: submit authored messages to the configured lints.
#
# Matches EVERY tool on purpose. A git-commit or pull-request MCP tool is not
# Bash, and the Bash-only predecessor is exactly why bylines and adverts went
# unnoticed. Relevance is decided below, from the tool name and the whole input.
set -uo pipefail
{{{{HOOK_HELPERS}}}}
{unread}
__INPUT=$(cat) || _unread "its input does not come through"

# Fail closed without jq: with empty fields the gate would allow everything.
command -v jq >/dev/null 2>&1 \
    || deny "the message gate cannot run: jq is not on PATH. It refuses rather than passing what it cannot read; install jq and retry."

{message_guard}
[[ "$__INPUT" == *[![:space:]]* ]] || _unread "it came with no input"
TOOL_NAME=$(printf '%s\n' "$__INPUT" | jq -r '.tool_name // ""' 2>/dev/null) || _unread "jq does not read the tool in it"
COMMAND=$(_extract "command") || _unread "jq does not read the command in it"
FILE_PATH=""

# The entire tool input, serialised: a heredoc, a single-quoted body, `--body` and an MCP tool's fields are all visible to one check.
INPUT_ALL=$(printf '%s\n' "$__INPUT" | jq -r '.tool_input | tostring' 2>/dev/null) || _unread "jq does not read its input"

{command_tree}
{command_message}
# What the reader finds is asked beside each pattern below, so a command either of them finds is checked.
_STEPS=$(_message_steps) || _unread "awk does not read the command" "$_STEPS"
# Only this repo's business. A command naming a repository (`git -C <path>`, `--git-dir <path>`) beats the cwd. Every root comparison is made as written and as resolved (`pwd -P`), since a root under a symlink is ordinary.
_root_resolved=$(cd "$__HOOK_REPO_ROOT" 2>/dev/null && pwd -P) || _root_resolved=""
[ -n "$_root_resolved" ] || _root_resolved="$__HOOK_REPO_ROOT"

_is_this_repo() {{
    local tree
    case "$1" in
        "$__HOOK_REPO_ROOT"|"$__HOOK_REPO_ROOT"/*) return 0 ;;
        "$_root_resolved"|"$_root_resolved"/*) return 0 ;;
    esac
    # A linked worktree is this repository in another directory.
    case "$1" in
        /*) tree=$(_own_tree "$1/." "{mock_rel}") || _unread "git does not say which tree $1 is" "$tree"
            [ "$tree" != "$__HOOK_REPO_ROOT" ] ;;
        *) return 1 ;;
    esac
}}

# Merge control authors no message: `git merge --abort`, `--quit`, and the `--abort|--quit|--skip` forms of revert, cherry-pick and am (`--show-current-patch` for am) are cut from the command before the verb tests, so `git merge --abort && git commit -m x` keeps its commit.
# `--continue` is not control: it concludes with a commit and stays linted. The flag must end the word.
_CONTROL_FORM='(^|[^[:alnum:]_-])git[[:space:]]+(-C[[:space:]]+[^[:space:]]+[[:space:]]+)?(merge[[:space:]]+--(abort|quit)|revert[[:space:]]+--(abort|quit|skip)|cherry-pick[[:space:]]+--(abort|quit|skip)|am[[:space:]]+--(abort|quit|skip|show-current-patch))([[:space:]]|$|[)"'"'"';&|])'
COMMAND_AUTHORING=$(printf '%s\n' "$COMMAND" | sed -E "s/$_CONTROL_FORM/\1 /g" 2>/dev/null) || _unread "sed does not read the command"

_names_this_repo=0
_names_other_repo=0
_bare_git_message=0
if [ -n "$COMMAND" ]; then
    # A git message verb with no repository in front of it runs wherever the shell is, so an explicit path elsewhere says nothing about it.
    if _matches "$COMMAND_AUTHORING" -E '\bgit[[:space:]]+(commit|commit-tree|tag|notes|merge|revert|cherry-pick|am)([^[:alnum:]_-]|$)' \
        || _matches "$_STEPS" -E "^V$__TAB[^$__TAB]*$__TAB\$"; then
        _bare_git_message=1
    fi
    _named=$(printf '%s\n' "$COMMAND" | awk '
        {{
            while (match($0, /(-C|--git-dir)[= ]+[^ "\047]+/)) {{
                path = substr($0, RSTART, RLENGTH); $0 = substr($0, RSTART + RLENGTH)
                sub(/^(-C|--git-dir)[= ]+/, "", path); print path
            }}
        }}') || _unread "awk does not read the command"
    _placed=$(printf '%s\n' "$_STEPS" | awk -F '\t' '
        $1 == "V" && $3 {{ n = split($2, dirs, "\034"); for (i = 1; i <= n; i++) print dirs[i] }}') || _unread "awk does not read the command"
    _ifs=$IFS; IFS=$__NL; set -f
    for _p in $_named$__NL$_placed; do
        IFS=$_ifs; set +f
        case "$_p" in
            -*|"") continue ;;
            # One only the shell can tell may be this repository, so the commit in it is checked.
            "?"*) _bare_git_message=1; continue ;;
        esac
        # A relative `-C` resolves against the cwd; one that resolves to nothing is compared as written.
        # `-C` is also taken by grep, make and tar; the unqualified-git test above keeps that harmless.
        _abs=$(cd "$_p" 2>/dev/null && pwd -P) || _abs=""
        [ -n "$_abs" ] || _abs="$_p"
        # One that is not there yet may be a worktree the command puts there, and so may an empty one where a step adds one. One a step makes a repository of its own is not.
        if [ ! -d "$_p" ]; then
            _matches "$_STEPS" -x 'I' || {{ _bare_git_message=1; continue; }}
        elif _matches "$_STEPS" -x 'T' && ! git -C "$_p" rev-parse --git-dir >/dev/null 2>&1; then
            _bare_git_message=1; continue
        fi
        if _is_this_repo "$_abs" || _is_this_repo "$_p"; then
            _names_this_repo=1
        else
            case "$_abs" in
                /*) _names_other_repo=1 ;;
            esac
        fi
    done
    IFS=$_ifs; set +f
fi

_in_scope=1
if [ "$_names_this_repo" = "1" ]; then
    _in_scope=0
elif _here=$(pwd -P) || _unread "the directory it runs in is not there"; _is_this_repo "$_here" || _is_this_repo "$PWD"; then
    _in_scope=0
fi
if [ "$_in_scope" != "0" ] && [ -n "$COMMAND" ]; then
    case "$COMMAND" in *"$__HOOK_REPO_ROOT"*) _in_scope=0 ;; esac
fi
if [ "$_in_scope" != "0" ] && [ -n "$INPUT_ALL" ]; then
    case "$INPUT_ALL" in *"$__HOOK_REPO_ROOT"*) _in_scope=0 ;; esac
fi
[ "$_in_scope" = "0" ] || allow

# ---------------------------------------------------------------------------
# Which surface is this, if any?
# ---------------------------------------------------------------------------
DOMAIN=""
_lower_tool=$(printf '%s' "$TOOL_NAME" | tr '[:upper:]' '[:lower:]') || _unread "tr does not read the tool in it"

# Forge tools by name shape (`pr-`, `-pr`, `-pr-`, pull request, merge request), covering MCP naming without a list of servers.
case "$_lower_tool" in
    # `pr` as a whole word in the name, however the server spells its
    # separators: create_pr, pr-create, createPullRequest, merge_request.
    *pr-*|*-pr|*_pr|*pr_*|*-pr-*|*_pr_*|*pull?request*|*pullrequest*|*merge?request*)
        DOMAIN="pull-request-body" ;;
esac

# Git tools that author a message.
if [ -z "$DOMAIN" ]; then
    case "$_lower_tool" in
        *commit*|*git?push*|*git_push*) DOMAIN="commit-message" ;;
    esac
fi

# Shell commands, checked after tool names. A forge command is a message only where its verb writes one; `gh api` with any field is a message unless the method is `GET`. Flags may stand between the program and its verb.
_FLAGS='([[:space:]]+-[^[:space:]]+([[:space:]]+[^-[:space:]][^[:space:]]*)?)*'
_FORGE_WRITE='\bgh'"$_FLAGS"'[[:space:]]+(pr[[:space:]]+(create|edit|comment|review|merge|close)|issue[[:space:]]+(create|edit|comment|close)|release[[:space:]]+(create|edit)|gist[[:space:]]+(create|edit))\b'
_GLAB_WRITE='\bglab'"$_FLAGS"'[[:space:]]+(mr[[:space:]]+(create|update|note|merge|close)|issue[[:space:]]+(create|update|note|close)|release[[:space:]]+(create|update))\b'
# One chained command at a time, so a `GET` cannot excuse a write in the next.
_forge_api_write() {{
    local cmds seg
    cmds=${{COMMAND//&&/$'\n'}}
    cmds=${{cmds//||/$'\n'}}
    cmds=${{cmds//;/$'\n'}}
    cmds=${{cmds//|/$'\n'}}
    local IFS=$__NL found=1
    set -f
    for seg in $cmds; do
        _matches "$seg" -E '\bgh'"$_FLAGS"'[[:space:]]+api\b' || continue
        _matches "$seg" -E -- '(^|[[:space:]])(-f|-F|--field|--raw-field|--input)([[:space:]=]|$)' || continue
        _matches "$seg" -iE -- '(-X|--method)[[:space:]=]*GET\b' && continue
        found=0; break
    done
    set +f
    return "$found"
}}
if [ -z "$DOMAIN" ] && [ -n "$COMMAND" ]; then
    if _matches "$COMMAND" -E "$_FORGE_WRITE" \
       || _matches "$COMMAND" -E "$_GLAB_WRITE" \
       || _forge_api_write; then
        DOMAIN="pull-request-body"
    elif _matches "$COMMAND_AUTHORING" -E '\bgit[[:space:]]+(-C[[:space:]]+[^[:space:]]+[[:space:]]+)?(commit|commit-tree|tag|notes|merge|revert|cherry-pick|am)([^[:alnum:]_-]|$)' \
        || _matches "$_STEPS" '^V'; then
        DOMAIN="commit-message"
    fi
fi

# Nothing that authors a durable message: not this hook's concern.
[ -z "$DOMAIN" ] && allow

# The repository a command names decides a commit message only here, after the domain is known: `-C` also belongs to tar and make, and a forge body is about the forge, not a worktree.
if [ "$DOMAIN" = "commit-message" ] \
   && [ "$_names_this_repo" != "1" ] \
   && [ "$_names_other_repo" = "1" ] \
   && [ "$_bare_git_message" != "1" ]; then
    allow
fi

# ---------------------------------------------------------------------------
# Gather the text to inspect
# ---------------------------------------------------------------------------
SUBMIT="$INPUT_ALL"

# A message handed over by file (`-F`, `--file`, `--body-file`) is still a message. A relative path is read from the directory of each step that is handed one, and from the hook's own where no step is.
_MESSAGE_DIRS=$(_command_steps "$COMMAND" | awk -F '\t' '
    $1 == "D" || $1 == "C" {{ dir = $2 }}
    $1 == "W" && $2 ~ /^(-F|--file|--body-file)(=|$)/ && !seen[dir]++ {{
        n = split(dir, dirs, "\034"); for (i = 1; i <= n; i++) if (dirs[i] !~ /^[?]/) print dirs[i]
    }}') || _unread "awk does not read the command"
[ -n "$_MESSAGE_DIRS" ] || _MESSAGE_DIRS=$PWD
_read_message_file() {{
    local d path text IFS=$__NL
    set -f
    for d in $_MESSAGE_DIRS; do
        case "$1" in /*) path=$1 ;; *) path=$d/$1 ;; esac
        if [ -f "$path" ]; then
            text=$(cat "$path" 2>/dev/null) || _unread "the message file $path is not read"
            printf '\n%s\n' "$text"
        fi
    done
}}
_read_referenced_files() {{
    local files f
    files=$(printf '%s\n' "$1" | awk '
        {{
            while (match($0, /(--body-file|--file|-F)[= ]+[^ "\047]+/)) {{
                path = substr($0, RSTART, RLENGTH); $0 = substr($0, RSTART + RLENGTH)
                sub(/^(--body-file|--file|-F)[= ]+/, "", path); print path
            }}
        }}') || _unread "awk does not read which files it names"
    for f in $files; do
        case "$f" in
            -*) continue ;;                 # another flag, not a path
        esac
        # In a shell of its own, which keeps the settings of its loop.
        f=$(_read_message_file "$f" && printf x) || _unread "a message file is not read" "$f"
        printf '%s' "${{f%x}}"
    done
}}
for _text in "$COMMAND" "$INPUT_ALL"; do
    _read=$(_read_referenced_files "$_text") || _unread "a message file is not read" "$_read"
    SUBMIT="$SUBMIT$_read"
done
# The files the reader finds, each from the directories of its own step.
_ifs=$IFS; IFS=$__NL; set -f
for _step in $_STEPS; do
    IFS=$_ifs; set +f
    case "$_step" in "F$__TAB"*) ;; *) continue ;; esac
    _step=${{_step#"F$__TAB"}}
    _dirs=${{_step%%"$__TAB"*}}; _file=${{_step#*"$__TAB"}}
    _MESSAGE_DIRS=""
    while [ -n "$_dirs" ]; do
        case "$_dirs" in "?"*) ;; *) _MESSAGE_DIRS="$_MESSAGE_DIRS${{_dirs%%$'\034'*}}$__NL" ;; esac
        case "$_dirs" in *$'\034'*) _dirs=${{_dirs#*$'\034'}} ;; *) _dirs="" ;; esac
    done
    [ -n "$_MESSAGE_DIRS" ] || _MESSAGE_DIRS=$PWD
    case "$_file" in "~/"*) _file=$HOME/${{_file#"~/"}} ;; esac
    _read=$(_read_message_file "$_file") || _unread "a message file is not read" "$_read"
    SUBMIT="$SUBMIT$_read"
done
IFS=$_ifs; set +f

# Nothing substantive to check.
[[ "$SUBMIT" == *[![:space:]]* ]] || allow

# ---------------------------------------------------------------------------
# Verdict, with a short-lived cache
# ---------------------------------------------------------------------------
# The same message is seen twice within seconds (here, then the commit-msg git hook); the cache makes the second free.
_CACHE_DIR="${{TMPDIR:-/tmp}}/mockspace-message-cache"
_CACHE_TTL=30
mkdir -p "$_CACHE_DIR" 2>/dev/null || true

_cached_verdict() {{
    [ -f "$_CACHE_FILE" ] || return 1
    local now mtime age v
    now=$(date +%s)
    # stat is not portable between GNU and BSD; try both spellings.
    mtime=$(stat -f %m "$_CACHE_FILE" 2>/dev/null || stat -c %Y "$_CACHE_FILE" 2>/dev/null || echo 0)
    age=$((now - mtime))
    [ "$age" -ge 0 ] && [ "$age" -le "$_CACHE_TTL" ] || return 1
    v=$(cat "$_CACHE_FILE" 2>/dev/null || echo "")
    # Only the two verdicts we write are valid; anything else is a corrupt or
    # partially written entry and is treated as a miss.
    case "$v" in
        pass|fail) printf '%s' "$v"; return 0 ;;
        *) return 1 ;;
    esac
}}

# A commit is judged by the policy of the tree it is made in, one verdict a tree. A forge body is made in none.
_TREES="$__HOOK_REPO_ROOT"
if [ "$DOMAIN" = "commit-message" ]; then
    _TREES=$(_commit_trees 'commit|commit-tree|tag|notes|merge|revert|cherry-pick|am' "{mock_rel}") || _unread "git does not say which tree it is committed in" "$_TREES"
fi
[ -n "$_TREES" ] || _unread "no tree is found that it is committed in"
_ifs=$IFS; IFS=$__NL; set -f
for _TREE in $_TREES; do
IFS=$_ifs; set +f
# Keyed on repo, policy, domain and text, so repos with different policy never share a verdict.
_KEY=$({{ printf '%s\0%s\0%s\0' "$_TREE" "$DOMAIN" "$SUBMIT"; cat "$_TREE/{mock_rel}/agent/config.toml" 2>/dev/null || true; }} | cksum | tr -d ' ')
_CACHE_FILE="$_CACHE_DIR/$_KEY"

if _V=$(_cached_verdict); then
    if [ "$_V" = "pass" ]; then continue; fi
    deny "message policy rejected this ${{DOMAIN}} (cached within ${{_CACHE_TTL}}s). Run the command again after fixing it to re-check."
fi

{launcher_lookup}

# Run from the tree's root: the engine finds its policy and pin from its cwd.
[ -d "$_TREE" ] \
    || deny "the message gate cannot run: its repository $_TREE is not there. Regenerate the hooks with cargo mock from where the repository now is."
_OUT=$(cd "$_TREE" 2>/dev/null && printf '%s\n' "$SUBMIT" \
    | "$launcher" check-message --domain "$DOMAIN" --gate commit \
        --command "$COMMAND" --tool "$TOOL_NAME" 2>&1)
_RC=$?

if [ "$_RC" -eq 0 ]; then
    printf 'pass' > "$_CACHE_FILE" 2>/dev/null || true
    continue
fi

printf 'fail' > "$_CACHE_FILE" 2>/dev/null || true
# Raw: `deny` escapes it.
_REASON=$_OUT
deny "message policy rejected this ${{DOMAIN}}. $_REASON"
done
allow
"##
    )
}

/// Generate the mockspace-write-guard.sh hook content.
pub(crate) fn builtin_write_guard(cfg: &Config) -> String {
    let mock_rel = cfg
        .mock_dir
        .strip_prefix(&cfg.repo_root)
        .unwrap_or(&cfg.mock_dir)
        .to_string_lossy()
        .to_string();
    let src_grep = super::helpers::ere_group(&super::helpers::src_dirs_from_mock(cfg));
    let ask_phase_gate =
        super::helpers::ask_check_edit("changelist-required", "changelist-required", "REPO_ROOT");
    let phase_detection = super::guard_phase::phase_detection();
    let name_flags = super::guard_phase::name_flags();
    // a declaration that cannot be read holds nothing here, and the untracking is refused
    let ref_lines = crate::data_refs::held_lines(cfg)
        .unwrap_or_default()
        .iter()
        .map(|l| format!("-x {}", crate::shell_word::sh_word(l)))
        .collect::<Vec<_>>()
        .join(" ");
    let kind_patterns = super::guard_phase::kind_patterns();
    let command_tree = super::command_tree::command_tree();
    let unread = super::unread::refuses("write guard");
    let head = mockspace_manifest::head::HEAD_SHELL;
    format!(
        r##"#!/usr/bin/env bash
# Built-in mockspace hook: phase gate enforcement
# Mirrors the lint rules: changelist_doc_gate, changelist_required,
# changelist_lock, changelist_immutability.
set -uo pipefail
{{{{HOOK_HELPERS}}}}
{unread}
__INPUT=$(cat) || _unread "its input does not come through"
MOCK_ROOT="{mock_rel}"
[[ "$__INPUT" == *[![:space:]]* ]] || _unread "it came with no input"
FILE_PATH=$(_extract file_path) || _unread "jq does not read the path in it"
COMMAND=$(_extract command) || _unread "jq does not read the command in it"
# A path without a doubled slash, a `.` on its way or a `./` it begins with, in `__PLAIN`. One it ends in stays, and so does a `..`.
_plainly() {{
    __PLAIN=$1
    while [[ "$__PLAIN" == *//* ]]; do __PLAIN=${{__PLAIN//\/\//\/}}; done
    while [[ "$__PLAIN" == */./* ]]; do __PLAIN=${{__PLAIN//\/.\//\/}}; done
    while [[ "$__PLAIN" == ./?* ]]; do __PLAIN=${{__PLAIN#./}}; done
}}
# A path from the root with each `..` taken together with the directory before it, in `__TAKEN`.
_step_back() {{
    local part IFS=/
    __TAKEN=""
    set -f
    for part in $1; do
        case "$part" in "") ;; ..) __TAKEN=${{__TAKEN%/*}} ;; *) __TAKEN="$__TAKEN/$part" ;; esac
    done
    set +f
}}
# The rules read a path by its spelling. One that steps back leads elsewhere than it is spelled where a directory on the way is a link, so it is judged both ways.
__TAKEN=""
_plainly "$FILE_PATH"; FILE_PATH=$__PLAIN
case "$FILE_PATH/" in /../* | /*/../*) _step_back "$FILE_PATH" ;; esac
case "$__TAKEN" in "$__HOOK_REPO_ROOT"/*) ;; *) __TAKEN=""; _scope_or_allow ;; esac
{command_tree}
# --- Determine the paths to judge ---
TARGETS=""
if [[ -n "$FILE_PATH" ]]; then
    TARGETS="$FILE_PATH${{__TAKEN:+$__NL$__TAKEN}}"
elif [[ -n "$COMMAND" ]]; then
    # The reader says what a command writes, by its programs and their options.
    TARGETS=$(_command_paths "$MOCK_ROOT") || _unread "awk does not read what the command writes" "$TARGETS"
    [[ -n "$TARGETS" ]] || allow
fi
# --- Detect phase ---
# The tree that holds a path, with its phase, read again only where the tree is another. A path in no tree at all is judged by the repository this hook was generated for, then by the cwd's.
# Every git query runs with `-C "$REPO_ROOT"`, so phase detection is cwd-independent.
# The queries and the table below are written from the phase table and the name grammar of the lint crate.
REPO_ROOT=""
PHASE=""
__TREE_DIR=""
# The phase of each tree read so far, a line for each.
__PHASES="$__NL"
_read_tree_of() {{
    local dir tree
    dir=${{1%/}}; dir=${{dir%/*}}
    [[ "$dir" != "$__TREE_DIR" ]] || return 0
    __TREE_DIR="$dir"
    tree=$(_tree_holding "$1") || _unread "git does not say which tree holds $1" "$tree"
    [[ -n "$tree" ]] || tree=$(_git_top "$__HOOK_REPO_ROOT") || _unread "git does not say which tree $__HOOK_REPO_ROOT is" "$tree"
    [[ -n "$tree" ]] || tree=$(_git_top .) || _unread "git does not say which tree it starts in" "$tree"
    [[ "$tree" != "$REPO_ROOT" ]] || return 0
    REPO_ROOT="$tree"
    [[ -n "$REPO_ROOT" ]] || return 0
    case "$__PHASES" in
        *"$__NL$tree$__TAB"*)
            PHASE=${{__PHASES#*"$__NL$tree$__TAB"}}
            PHASE=${{PHASE%%"$__NL"*}}
            return 0 ;;
    esac
{phase_detection}    __PHASES="$__PHASES$tree$__TAB$PHASE$__NL"
}}
# Whether git tracks a path, which may be a pattern over the files of the rounds.
_tracked() {{
    git -C "$REPO_ROOT" ls-files --error-unmatch "$1" >/dev/null 2>&1
    case $? in 0) return 0 ;; 1) return 1 ;; esac
    _unread "git does not say whether it tracks $1"
}}
{head}# Whether HEAD holds a path of a tree. A branch with no commit holds none.
_in_head() {{
    local held said=0
    ms_head "$1" || said=$?
    case $said in 0) ;; 1) return 1 ;; *) _unread "git does not say what HEAD is" ;; esac
    held=$(git -C "$1" ls-tree --name-only HEAD -- "$2" 2>/dev/null) || _unread "git does not say whether HEAD holds $2"
    [[ -n "$held" ]]
}}
# One path's verdict in the tree read, in the words of `allow` and `deny`. Both end the shell they run in, so each path is judged in a shell of its own.
_judge() {{
_plainly "$1"; TARGET=$__PLAIN
# Not targeting the mock subdir? Allow (scope-to-repo already passed).
if [[ -z "$TARGET" || "$TARGET" != *"$MOCK_ROOT"* ]]; then
    allow
fi
REL_PATH=${{TARGET##*"$MOCK_ROOT"/}}
# --- Always allowed: agent templates ---
if _is "$REL_PATH" '^agent/'; then
    allow
fi
# --- Always allowed: root-level mockspace templates ---
if _is "$REL_PATH" '^[^/]+\.md\.tmpl$'; then
    allow
fi
if [[ -z "$REPO_ROOT" ]]; then
    allow
fi
# --- A merge's conflict is resolved whatever the phase ---
# A merge conflict in a design template or a source file leaves markers the phase would refuse to remove. While a merge is in progress, a Write or Edit to a path git lists as unmerged passes in any phase; the match is on the whole path, and a Bash command is never let through.
if [[ -n "$FILE_PATH" ]] && git -C "$REPO_ROOT" rev-parse -q --verify MERGE_HEAD >/dev/null 2>&1; then
    UNMERGED_REL="${{MOCK_ROOT}}/${{REL_PATH}}"
    if [[ -n "$(git -C "$REPO_ROOT" ls-files -u -z -- ":(literal)$UNMERGED_REL" 2>/dev/null \
        | tr "\0" "\n" | cut -f2 | grep -Fx -- "$UNMERGED_REL")" ]]; then
        allow
    fi
fi
# --- Removing a file git does not track passes whatever the phase ---
# Such a removal only returns the tree to its committed state, which is what a lint asks of a stray file. Only a plain `rm` (or `rm -f`) passes, and only when it carries no shell syntax and every path is an existing file that its own repository does not track and HEAD does not hold; a tracked path, a glob, a directory, a missing path and every other command keep the phase rule.
__RM_META='\073\046\174\074\076\044\140\052\077\133\135\050\051\173\175\042\047\134\176\012'
if [[ -z "$FILE_PATH" ]] && [[ "$(printf '%s' "$COMMAND" | tr -d "$__RM_META")" == "$COMMAND" ]]; then
    read -ra __RM_WORDS <<< "$COMMAND"
    if [[ "${{__RM_WORDS[0]:-}}" == "rm" ]]; then
        __RM_ALL_UNTRACKED=true
        __RM_COUNT=0
        for __w in "${{__RM_WORDS[@]:1}}"; do
            [[ "$__w" == "-f" ]] && continue
            [[ "$__w" == -* ]] && __RM_ALL_UNTRACKED=false && break
            __RM_COUNT=$((__RM_COUNT + 1))
            # A relative path is read against the cwd the payload names, the one the command runs in.
            [[ "$__w" == /* ]] || __w="$__CALL_DIR/$__w"
            [[ -f "$__w" ]] || {{ __RM_ALL_UNTRACKED=false; break; }}
            __RM_DIR=$(cd "${{__w%/*}}/" 2>/dev/null && pwd -P) || {{ __RM_ALL_UNTRACKED=false; break; }}
            __RM_TOP=$(git -C "$__RM_DIR" rev-parse --show-toplevel 2>/dev/null || echo "")
            if [[ -z "$__RM_TOP" ]]; then __RM_ALL_UNTRACKED=false; break; fi
            __RM_TOP=$(cd "$__RM_TOP" 2>/dev/null && pwd -P || echo "")
            __RM_REL=${{__RM_DIR#"$__RM_TOP"}}/${{__w##*/}}
            __RM_REL=${{__RM_REL#/}}
            # Positive evidence only: git lists the path as untracked, and HEAD does not hold it. A failing query proves nothing.
            __RM_OTHERS=$(git -C "$__RM_TOP" ls-files --others -z -- ":(literal)$__RM_REL" 2>/dev/null | tr '\0' '\n')
            if [[ "$__RM_OTHERS" != "$__RM_REL" ]] || _in_head "$__RM_TOP" "$__RM_REL"; then
                __RM_ALL_UNTRACKED=false
                break
            fi
        done
        if $__RM_ALL_UNTRACKED && [[ $__RM_COUNT -gt 0 ]]; then
            allow
        fi
    fi
fi
# Whether this edit to a committed file only adds to it. A Write has to begin
# with the whole committed text; an Edit, and every edit of a MultiEdit, has to
# keep its old string at the start of its new one, which inserts after it and
# removes nothing. Anything else, a command included, is a rewrite.
topic_edit_only_adds() {{
    local held tool
    held=$(git -C "$REPO_ROOT" show "HEAD:$1" 2>/dev/null && printf x) || _unread "git does not give what HEAD holds of $1"
    held=${{held%x}}
    tool=$(printf '%s' "$__INPUT" | jq -r '.tool_name // ""' 2>/dev/null) || _unread "jq does not read the tool in it"
    case "$tool" in
        Write)
            printf '%s' "$__INPUT" | jq -e --arg held "$held" \
                '.tool_input.content // "" | startswith($held)' >/dev/null 2>&1 ;;
        Edit|MultiEdit)
            # The edits are played over the file as it stands, the way the
            # tool plays them, and what comes out has to start with what the
            # commit holds. An anchor the tool would refuse as ambiguous is
            # refused here too, so the two cannot disagree about where it lands.
            [[ -f "$REPO_ROOT/$1" ]] || return 1
            printf '%s' "$__INPUT" | jq -e --arg held "$held" --rawfile cur "$REPO_ROOT/$1" '
                (if .tool_name == "Edit" then [.tool_input] else (.tool_input.edits // []) end) as $e
                | if ($e | length) == 0 then false else
                    (reduce $e[] as $x ({{s: $cur, ok: true}};
                        ($x.old_string // "") as $o
                        | ($x.new_string // "") as $n
                        | if $o == "" then .ok = false else
                            ((.s | split($o) | length) - 1) as $k
                            | if $k == 1 or ($k > 0 and ($x.replace_all // false))
                              then .s = (.s | split($o) | join($n))
                              else .ok = false end
                          end))
                    | .ok and (.s | startswith($held))
                  end' >/dev/null 2>&1 ;;
        *) return 1 ;;
    esac
    case $? in 0) return 0 ;; 1) return 1 ;; esac
    _unread "jq does not hold the edit against what HEAD holds of $1"
}}
# --- Design round files ---
if _is "$REL_PATH" '^design_rounds/'; then
    FULL_GIT_PATH="${{MOCK_ROOT}}/${{REL_PATH}}"
    FULL_GIT_PATH=${{FULL_GIT_PATH%/.}}
    BASENAME=${{REL_PATH%/}}; BASENAME=${{BASENAME##*/}}
    if [[ "$BASENAME" == "README.md" ]]; then
        allow
    fi
    if _is "$REL_PATH" '^design_rounds/[^/]+/'; then
        FLAT_PATH=${{REL_PATH#design_rounds/}}; FLAT_PATH=design_rounds/${{FLAT_PATH#*/}}
        deny "BLOCKED: '${{REL_PATH}}' targets a round-archive subdirectory.\\n\\nSubdirectories under design_rounds/ are ARCHIVED closed rounds; they are frozen forever.\\nActive rounds always live FLAT at design_rounds/ root (see design-round skill, File layout section).\\n\\nIf you meant to edit an active round file, the correct path is probably:\\n  ${{FLAT_PATH}}\\n\\nIf that active file does not yet exist, create it at the flat path above.\\nNever mkdir under design_rounds/ for active work; cargo mock close is the only process that creates subdirectories.\\n\\nCurrent phase: ${{PHASE}}"
    fi
    IS_CHANGELIST=false
    IS_DOC_CHANGELIST=false
    IS_SRC_CHANGELIST=false
    IS_LOCKED=false
    IS_DEPRECATED=false
{name_flags}    if _tracked "$FULL_GIT_PATH"; then
        if $IS_CHANGELIST && $IS_LOCKED; then
            deny "BLOCKED: locked changelist '${{BASENAME}}' is FROZEN.\\n\\nCurrent phase: ${{PHASE}}\\nLint: changelist-immutability (HARD_ERROR)"
        fi
        if $IS_CHANGELIST && $IS_DEPRECATED; then
            deny "BLOCKED: deprecated changelist '${{BASENAME}}' is FROZEN.\\n\\nCurrent phase: ${{PHASE}}\\nLint: changelist-immutability (HARD_ERROR)"
        fi
        if $IS_DOC_CHANGELIST && ! $IS_LOCKED && ! $IS_DEPRECATED; then
            if [[ "$PHASE" == "DOC" ]]; then allow; fi
            deny "BLOCKED: cannot edit doc changelist '${{BASENAME}}' -- not in DOC phase.\\n\\nPhase: ${{PHASE}}.\\nLint: changelist-immutability (HARD_ERROR)"
        fi
        if $IS_SRC_CHANGELIST && ! $IS_LOCKED && ! $IS_DEPRECATED; then
            if [[ "$PHASE" == "IMPL" ]]; then allow; fi
            deny "BLOCKED: cannot edit source changelist '${{BASENAME}}' -- not in IMPL phase.\\n\\nPhase: ${{PHASE}}.\\nLint: changelist-immutability (HARD_ERROR)"
        fi
        # A pattern written to is every tracked file it matches, and a round holds what it has.
        if [[ -n "$__PATTERN" ]]; then
            deny "BLOCKED: '${{REL_PATH}}' matches files the rounds hold, which are committed and FROZEN.\\n\\nName the one file this is about.\\n\\nCurrent phase: ${{PHASE}}"
        fi
        # Committed means in HEAD, not in the index. Frozen against rewriting, not accretion: an edit keeping every committed byte in place goes on to the phase check.
        if ! $IS_CHANGELIST && _in_head "$REPO_ROOT" "$FULL_GIT_PATH"; then
            if ! topic_edit_only_adds "$FULL_GIT_PATH"; then
                deny "BLOCKED: topic '${{BASENAME}}' is committed and FROZEN.\\n\\nWhat a commit holds is not rewritten; append below it instead.\\n\\nCurrent phase: ${{PHASE}}"
            fi
        fi
    fi
    if ! $IS_CHANGELIST; then
        if [[ "$PHASE" != "TOPIC" ]]; then
            deny "BLOCKED: cannot create topic '${{BASENAME}}' -- not in TOPIC phase.\\n\\nPhase: ${{PHASE}}."
        fi
        allow
    fi
    # A round has one changelist of each kind. The phase reads tracked files, so a first one only in the working tree leaves the phase unchanged and a second would pass the checks.
    if $IS_CHANGELIST && ! $IS_LOCKED && ! $IS_DEPRECATED; then
        CL_KIND=doc
        if $IS_SRC_CHANGELIST; then CL_KIND=src; fi
{kind_patterns}        OTHER_CL=""; LOCKED_CL=""
        __ROUNDS_DIR="${{REPO_ROOT}}/${{MOCK_ROOT}}/design_rounds"
        if [[ -d "$__ROUNDS_DIR" ]]; then
            [[ -r "$__ROUNDS_DIR" ]] || _unread "the directory of the rounds cannot be listed"
            set +f
            for __file in "$__ROUNDS_DIR"/*; do
                __file=${{__file##*/}}
                if [[ -z "$OTHER_CL" && "$__file" != "$BASENAME" ]] && _is "$__file" "$CL_ACTIVE_RE"; then OTHER_CL=$__file; fi
                if _is "$__file" "$CL_LOCKED_RE"; then LOCKED_CL=$__file; fi
            done
        fi
        if [[ -n "$OTHER_CL" && -n "$LOCKED_CL" ]]; then
            deny "BLOCKED: cannot create ${{CL_KIND}} changelist '${{BASENAME}}' -- '${{OTHER_CL}}' sits unlocked beside a locked ${{CL_KIND}} changelist.\\n\\nThat is a stray, and it is frozen from here. Run \`cargo mock deprecate\` to retire it (a bare title only), then write to the locked round's record or reopen the round with \`cargo mock unlock\`.\\n\\nPhase: ${{PHASE}}."
        fi
        if [[ -n "$OTHER_CL" ]]; then
            deny "BLOCKED: cannot create ${{CL_KIND}} changelist '${{BASENAME}}' -- '${{OTHER_CL}}' is already this round's.\\n\\nA round has one changelist of each kind, and a second beside it is what changelist-seal refuses at the lock.\\nWrite to '${{OTHER_CL}}' instead.\\n\\nPhase: ${{PHASE}}."
        fi
    fi
    if $IS_DOC_CHANGELIST && ! $IS_LOCKED && ! $IS_DEPRECATED; then
        if [[ "$PHASE" != "TOPIC" ]]; then
            deny "BLOCKED: cannot create doc changelist '${{BASENAME}}' -- one already exists or phase is wrong.\\n\\nPhase: ${{PHASE}}."
        fi
        allow
    fi
    if $IS_SRC_CHANGELIST && ! $IS_LOCKED && ! $IS_DEPRECATED; then
        if [[ "$PHASE" != "DRAFT" ]]; then
            deny "BLOCKED: cannot create source changelist '${{BASENAME}}' -- not in DRAFT phase.\\n\\nPhase: ${{PHASE}}."
        fi
        allow
    fi
    if $IS_LOCKED || $IS_DEPRECATED; then allow; fi
    allow
fi
# --- Crate files are phase-gated ---
if _is "$REL_PATH" '^{src_grep}/'; then
    if _is "$REL_PATH" '(^|/)SHAME\.md\.tmpl$'; then allow; fi
    if _is "$REL_PATH" '\.(md\.tmpl|md)$'; then
        if [[ "$PHASE" != "DOC" ]]; then
            deny "BLOCKED: cannot edit '${{REL_PATH}}' -- not in DOC phase.\\n\\nPhase: ${{PHASE}}.\\nLint: changelist-doc-gate (HARD_ERROR)"
        fi
        allow
    fi
    if _is "$REL_PATH" '\.rs$'; then
        if [[ "$PHASE" == "IMPL" ]]; then allow; fi
        # Outside IMPL the gate still passes a file declaring nothing, which is how a round's
        # doc phase adds a crate: its manifest and a lib.rs of documentation. The verdict is
        # the lint's, from `mock check-edit`. A command writing the file carries no text to ask
        # about, so it keeps the phase rule. The phase above is read from what git tracks and
        # the lint reads it from the directory, as the commit gate does, so an untracked source
        # changelist opens IMPL for the lint before it does here.
        _OUT=""
        if [[ -n "$FILE_PATH" ]]; then
{ask_phase_gate}            if [ "$_RC" -eq 0 ]; then allow; fi
        fi
        deny "BLOCKED: cannot edit '${{REL_PATH}}' -- not in IMPL phase.\\n\\nPhase: ${{PHASE}}.\\nLint: changelist-required (HARD_ERROR)\\n\\n${{_OUT}}"
    fi
    if [[ "$PHASE" == "TOPIC" ]] || [[ "$PHASE" == "CLOSED" ]]; then
        deny "BLOCKED: cannot edit '${{REL_PATH}}' -- no changelist exists or round is complete.\\n\\nPhase: ${{PHASE}}."
    fi
    allow
fi
# --- Root Cargo.toml ---
if _is "$REL_PATH" '^Cargo\.toml$'; then
    if [[ "$PHASE" == "TOPIC" ]] || [[ "$PHASE" == "CLOSED" ]]; then
        deny "BLOCKED: cannot edit '${{REL_PATH}}' -- no changelist exists or round is complete.\\n\\nPhase: ${{PHASE}}."
    fi
    allow
fi
allow
}}
# Leaves the refusal of a path in `__REFUSAL`, empty where it passes. A judgement that ended in no answer is neither.
_verdict_on() {{
    _read_tree_of "$1"
    __REFUSAL=$(_judge "$1") || _unread "$1 is not judged to the end" "$__REFUSAL"
    case "$__REFUSAL" in
        *'"permissionDecision":"deny"'*) return 1 ;;
    esac
    __REFUSAL=""
}}
# The working trees a path may be in where only the shell can tell: the repository's own, and the one the call starts in.
_every_tree() {{
    local own list="" tree trees="$__NL" IFS="$__NL"
    own=$(_git_common "$__HOOK_REPO_ROOT") || _unread "git does not say whose tree $__HOOK_REPO_ROOT is" "$own"
    if [[ -n "$own" ]]; then
        list=$(git -C "$__HOOK_REPO_ROOT" worktree list --porcelain 2>/dev/null) || _unread "git does not list the working trees"
    fi
    set -f
    for tree in $list "worktree $__CALL_TOP"; do
        case "$tree" in "worktree "?*) tree=${{tree#worktree }} ;; *) continue ;; esac
        case "$trees" in *"$__NL$tree$__NL"*) continue ;; esac
        trees="$trees$tree$__NL"
        if [[ -d "$tree/$MOCK_ROOT" ]]; then printf '%s\n' "$tree"; fi
    done
}}
# Taking a file off the index leaves the file. What a declared data ref holds is none of the branch's, so a branch that tracks it all the same loses nothing where it stops. The patterns are the ones the refs are declared with, and no other ignore rule is asked: a file of the branch's own may match one.
_REF_LINES=({ref_lines})
_is_none_of_the_branchs() {{
    local tree tracked held
    [[ ${{#_REF_LINES[@]}} -gt 0 ]] || return 1
    tree=$(_tree_holding "$1/.") || _unread "git does not say which tree holds $1" "$tree"
    [[ -n "$tree" ]] || return 1
    tracked=$(git -C "$tree" --literal-pathspecs ls-files -z -- "$1" 2>/dev/null | tr -cd "\0" | wc -c) || _unread "git does not say what it tracks of $1"
    held=$(git -C "$tree" --literal-pathspecs ls-files -z -c -i "${{_REF_LINES[@]}}" -- "$1" 2>/dev/null | tr -cd "\0" | wc -c) || _unread "git does not say what it tracks of $1"
    [[ "$tracked" -gt 0 && "$tracked" -eq "$held" ]]
}}
# The first refusal is the answer. The paths are listed with no file to read them from: a full disk refuses one, and a loop that does not run passes them all.
__TREES=""
__GAVE_WAY=""
__IFS=$IFS
IFS=$__NL; set -f
for __target in $TARGETS; do
    IFS=$__IFS; set +f
    # A pattern the command writes to is marked, since one it only reads is no write.
    __PATTERN=""
    # What the command only reads is no write. Refused, it gives way to every other path the text names; let by, they are not asked.
    case "$__target" in
        "~"*) _verdict_on "${{__target#\~}}" || __GAVE_WAY=yes; continue ;;
        "+"*) [[ -n "$__GAVE_WAY" ]] || continue; __target=${{__target#+}} ;;
    esac
    case "$__target" in "="*)
        __target=${{__target#=}}
        if _is_none_of_the_branchs "$__target"; then continue; fi ;;
    esac
    case "$__target" in "!"*) __PATTERN=yes; __target=${{__target#!}} ;; esac
    case "$__target" in
        "?"*) ;;
        *)
            _verdict_on "$__target" || {{ __ANSWERED=1; printf '%s\n' "$__REFUSAL"; exit 0; }}
            continue ;;
    esac
    __under=${{__target##*"$MOCK_ROOT/"}}
    __refused=""
    __passed=""
    [[ -n "$__TREES" ]] || __TREES=$(_every_tree) || _unread "git does not list the working trees" "$__TREES"
    [[ -n "$__TREES" ]] || __TREES=$__HOOK_REPO_ROOT
    IFS=$__NL; set -f
    for __tree in $__TREES; do
        IFS=$__IFS; set +f
        if _verdict_on "$__tree/$MOCK_ROOT/$__under"; then
            __passed=yes
        else
            __refused="$__REFUSAL"
        fi
        [[ -z "$__passed" || -z "$__refused" ]] || break
    done
    IFS=$__IFS; set +f
    [[ -n "$__refused" ]] || continue
    if [[ -n "$__passed" ]]; then
        deny "BLOCKED: '$MOCK_ROOT/$__under' may be written in one working tree of this repository and not in another, and only the shell can tell which one this command means.\\n\\nGive the absolute path, or write the directory out in the \`cd\`, and run it again."
    fi
    __ANSWERED=1
    printf '%s\n' "$__refused"
    exit 0
done
allow
"##
    )
}

/// Generate the mockspace-reminder.sh hook content.
pub(crate) fn builtin_reminder(cfg: &Config) -> String {
    let mock_rel = cfg
        .mock_dir
        .strip_prefix(&cfg.repo_root)
        .unwrap_or(&cfg.mock_dir)
        .to_string_lossy()
        .to_string();
    format!(
        r##"#!/usr/bin/env bash
# Built-in mockspace hook: print mockspace rules reminder before tool use
# Non-blocking. Only fires when the tool targets mockspace paths.
set -uo pipefail
__INPUT=$(cat)
{{{{HOOK_HELPERS}}}}
FILE_PATH=$(_extract file_path)
COMMAND=$(_extract command)
_scope_or_allow
IS_MOCKSPACE=false
if [[ -n "$FILE_PATH" ]] && echo "$FILE_PATH" | grep -q "{mock_rel}"; then
    IS_MOCKSPACE=true
fi
if [[ -n "$COMMAND" ]] && echo "$COMMAND" | grep -q "{mock_rel}"; then
    IS_MOCKSPACE=true
fi
if [[ "$IS_MOCKSPACE" != "true" ]]; then
    allow
fi
# The same line on every call is noise a session reads again each time, so it is said once per
# session, and again after an hour, which is also how a compacted session (it keeps its id) hears
# it once more. A host that sends no session id gets it on every call, as before.
SESSION_ID=$(echo "$__INPUT" | jq -r '.session_id // ""' 2>/dev/null || echo "")
if [[ "$SESSION_ID" =~ ^[A-Za-z0-9_-]+$ ]]; then
    SAID_DIR="${{TMPDIR:-/tmp}}/mockspace-reminder"
    mkdir -p "$SAID_DIR" 2>/dev/null || true
    find "$SAID_DIR" -type f -mmin +1440 -delete 2>/dev/null || true
    if [[ -n "$(find "$SAID_DIR/$SESSION_ID" -mmin -60 2>/dev/null)" ]]; then
        allow
    fi
    : > "$SAID_DIR/$SESSION_ID" 2>/dev/null || true
fi
context "MOCKSPACE: design round TOPIC -> DOC -> DRAFT -> IMPL -> CLOSED. Check the phase with 'cargo mock check' before editing. Transitions: 'cargo mock lock', 'deprecate', 'unlock', 'close'."
"##
    )
}

/// The durable agent-side gate. Fires on Bash; for a git commit or push,
/// it refuses to let the agent proceed unless the mockspace validation
/// machinery is intact (the generated validator exists and core.hooksPath
/// is wired to it). If broken by a `target/` clean it self-heals by running
/// the launcher, and blocks hard if that fails. Native mockspace, so it
/// travels with `.claude/hooks/` and survives independently of git config.
///
/// It used to run `cargo check` in the mock workspace, on the reasoning that
/// `build.rs` re-ran the bootstrap and re-activated the gate. That bootstrap
/// is gone and `bootstrap_from_buildscript` is now a tombstone that fails the
/// build with migration steps, so the step could not restore anything and
/// cost a full check on every broken-gate path. A bare `cargo mock` is what
/// writes the validator and points `core.hooksPath`, and it is what the deny
/// message already tells the user to run.
pub(crate) fn builtin_mockspace_gate() -> String {
    r##"#!/usr/bin/env bash
# Built-in mockspace hook: block agent git commit/push when the gate is broken
set -uo pipefail
{{HOOK_HELPERS}}
{{UNREAD}}
__INPUT=$(cat) || _unread "its input does not come through"
[[ "$__INPUT" == *[![:space:]]* ]] || _unread "it came with no input"
FILE_PATH=""
COMMAND=$(_extract "command") || _unread "jq does not read the command in it"
_scope_or_allow

[ -n "$COMMAND" ] || allow
{{COMMAND_TREE}}
# Only gate git commit / git push; everything else passes through. Anchor
# the verb to the git subcommand position (allowing a leading `-C <dir>`)
# so read-only commands like `git log --grep=commit` or `git help commit`
# are not mistaken for a write. The reader is asked beside the patterns, since it
# finds the verb whatever options stand before it and whatever the path is.
dirs=$(_commit_dirs 'commit|push') || _unread "awk does not read the command" "$dirs"
if [ -z "$dirs" ] \
   && ! _matches "$COMMAND" -E '\bgit[[:space:]]+(commit|push)([^[:alnum:]_-]|$)' \
   && ! _matches "$COMMAND" -E '\bgit[[:space:]]+-C[[:space:]]+[^[:space:]]+[[:space:]]+(commit|push)([^[:alnum:]_-]|$)'; then
    allow
fi

mockdir=$(git -C "$__HOOK_REPO_ROOT" config --local mockspace.mockdir 2>/dev/null)
[ $? -le 1 ] || _unread "git does not read the configuration of $__HOOK_REPO_ROOT"
[ -z "$mockdir" ] && mockdir="mock"

_gate_intact() {
    [ -x "$validator" ] || return 1
    local hp
    hp=$(git -C "$root" config --local core.hooksPath 2>/dev/null || true)
    # git-shook holds the key: the gate is intact where it is registered there
    # as an entry. Asked before the glob below, since a clone whose own path
    # contains "mockspace" would otherwise pass on the spelling of git-shook's
    # directory with nothing registered
    local common
    common=$(_git_common "$root") || _unread "git does not say whose tree $root is" "$common"
    if [ -n "$common" ] && [ "$hp" = "$common/shook/hooks" ]; then
        [ -f "$common/shook/entries/pre-commit/{{SHOOK_ENTRY}}" ]
        return
    fi
    case "$hp" in
        *mockspace*|*target/hooks*) return 0 ;;
    esac
    return 1
}

# Git runs the validator of the tree a commit is made in, so each such tree is read, and repaired, for itself.
trees=$(_commit_trees 'commit|push' "$mockdir") || _unread "git does not say which tree it is made in" "$trees"
[ -n "$trees" ] || _unread "no tree is found that it is made in"
_ifs=$IFS; IFS=$__NL; set -f
for root in $trees; do
IFS=$_ifs; set +f
validator="$root/$mockdir/target/hooks/pre-commit"
if _gate_intact; then continue; fi

# Gate broken: validator cleaned away, or neither core.hooksPath wired to
# mockspace nor the gate registered as an entry where git-shook holds the key.
#
# Try the narrow repair first. `activate` sets the gate up and wires it: the hooks,
# the validator, the merge drivers in this clone's configuration, and the lines of
# `.gitignore` the gate needs where they are missing. That is all it writes in the
# tree, which matters because this runs while a commit is in flight. Only where it
# is not enough do we fall back to a full run, which also regenerates docs and
# agent rules.
( cd "$root" && cargo mock activate ) </dev/null >/dev/null 2>&1 || true
if _gate_intact; then continue; fi
( cd "$root" && cargo mock ) </dev/null >/dev/null 2>&1 || true
if _gate_intact; then continue; fi

deny "mockspace gate is broken and self-heal failed: the git validator at $validator is missing, or core.hooksPath is not wired to mockspace (or, where git-shook holds it, the gate is not registered with it). Agent commits and pushes are blocked. Run 'cargo mock' from $root, then retry."
done
allow
"##
    .replace("{{UNREAD}}", &super::unread::refuses("commit gate"))
    .replace("{{COMMAND_TREE}}", &super::command_tree::command_tree())
    .replace("{{SHOOK_ENTRY}}", crate::bootstrap::SHOOK_ENTRY)
}

/// Generate the no-yagni-guard.sh hook content.
pub(crate) fn builtin_no_yagni() -> String {
    r##"#!/usr/bin/env bash
# Built-in mockspace hook: flag YAGNI reasoning in commit messages
set -uo pipefail
__INPUT=$(cat)
{{HOOK_HELPERS}}
{{UNREAD}}
FILE_PATH=""
COMMAND=$(_extract "command")
_scope_or_allow
# Only check git commit commands
[ -n "$COMMAND" ] || allow
{{COMMAND_TREE}}
if ! _matches "$COMMAND" "git commit" && [ -z "$(_commit_dirs commit)" ]; then allow; fi
# Check for YAGNI-like keywords in the commit message
YAGNI_PATTERNS="yagni|premature|over-engineer|overkill|good enough for now|not needed yet|too early|unnecessary complexity|keep it simple"
if _matches "$COMMAND" -iE "$YAGNI_PATTERNS"; then
    context "WARNING: YAGNI-flavored reasoning in the commit message. This project designs for the ideal: extensible, trait-based, registered. Reconsider the message."
fi
allow
"##
    .replace("{{UNREAD}}", &super::unread::advises())
    .replace("{{COMMAND_TREE}}", &super::command_tree::command_tree())
}

#[cfg(test)]
mod check_message_tests {
    use std::io::Write;
    use std::process::{Command, Stdio};

    use super::*;

    fn cfg_for(name: &str) -> Config {
        let mut c = Config::from_dir(std::path::Path::new("/nonexistent-mock-dir"));
        c.project_name = name.to_string();
        c
    }

    /// The hook script, with the shared helpers substituted as the renderer does.
    fn hook_script(repo_root: &std::path::Path) -> String {
        let mut cfg = cfg_for("fodder");
        cfg.repo_root = repo_root.to_path_buf();
        cfg.mock_dir = repo_root.join("mock");
        let raw = builtin_check_message(&cfg);
        raw.replace("{{HOOK_HELPERS}}", crate::render_agent::CLAUDE_HOOK_HELPERS)
            .replace("{{REPO_ROOT}}", &repo_root.display().to_string())
    }

    /// Run the hook with a given tool payload. Returns (exit code, stdout).
    fn run(repo_root: &std::path::Path, payload: &str, launcher: Option<&str>) -> (i32, String) {
        run_env(repo_root, payload, launcher, true)
    }

    fn run_env(
        repo_root: &std::path::Path,
        payload: &str,
        launcher: Option<&str>,
        with_jq: bool,
    ) -> (i32, String) {
        let dir = repo_root.join(format!("h{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("hook.sh");
        crate::test_exec::write_executable(&script, hook_script(repo_root));
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        if let Some(body) = launcher {
            let m = bin.join("mock");
            crate::test_exec::write_executable(&m, body);
        }
        // A cache dir per invocation, so one test's verdict never leaks into
        // another's. The cache is a real behaviour and must not couple tests.
        let cache = dir.join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        // A PATH holding the stub dir plus only what the hook genuinely needs
        // (jq, coreutils). The inherited PATH must NOT be used: it contains the
        // real `mock`, which would make the no-launcher case unreachable and let
        // a test invoke the actual engine.
        let jq_dir = Command::new("sh")
            .arg("-c")
            .arg("command -v jq")
            .output()
            .ok()
            .and_then(|o| {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                std::path::Path::new(&s)
                    .parent()
                    .map(|p| p.display().to_string())
            })
            .unwrap_or_default();
        // Without jq the PATH holds only the stub dir plus a shim carrying the
        // one external the script touches before its jq guard, so the guard is
        // genuinely exercised even on systems that keep jq in /usr/bin.
        let path = if with_jq {
            format!("{}:{jq_dir}:/usr/bin:/bin", bin.display())
        } else {
            let shim = dir.join("shim");
            std::fs::create_dir_all(&shim).unwrap();
            #[cfg(unix)]
            for tool in ["bash", "sh", "cat", "printf"] {
                let real = Command::new("sh")
                    .arg("-c")
                    .arg(format!("command -v {tool}"))
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                    .unwrap_or_default();
                if !real.is_empty() {
                    let _ = std::os::unix::fs::symlink(&real, shim.join(tool));
                }
            }
            format!("{}:{}", bin.display(), shim.display())
        };
        let mut child = Command::new(&script)
            .current_dir(repo_root)
            .env("PATH", path)
            .env("TMPDIR", &cache)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).to_string(),
        )
    }

    fn scratch() -> tempfile::TempDir {
        mockspace_manifest::scratch::tempdir().unwrap()
    }

    const PASS: &str = "#!/usr/bin/env bash\nexit 0\n";
    const FAIL: &str = "#!/usr/bin/env bash\necho 'x message-attribution: nope'\nexit 1\n";

    fn denied(out: &str) -> bool {
        out.contains("\"permissionDecision\":\"deny\"")
    }

    #[test]
    fn the_generated_hook_is_valid_bash() {
        // A syntax error here fails open: the hook errors, the tool proceeds, and
        // nothing is checked. That is worse than having no hook, because it looks
        // installed.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let script = hook_script(&root);
        let f = root.join("s.sh");
        std::fs::write(&f, &script).unwrap();
        let out = Command::new("bash").arg("-n").arg(&f).output().unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            out.status.success(),
            "bash -n rejected the hook:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn it_matches_every_tool_not_just_bash() {
        // The one-line cause of the whole bug: scoped to Bash, an MCP git tool
        // was never intercepted.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        assert!(hook_script(&root).contains("# @matchers: *"));
        let _ = std::fs::remove_dir_all(&root);
    }

    // --- one case per row of the defence matrix ---

    #[test]
    fn a_bash_git_commit_is_submitted() {
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git commit -m 'feat: x'"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(denied(&out), "a bash git commit must be checked: {out}");
    }

    #[test]
    fn a_bash_gh_pr_create_is_submitted() {
        // Never covered by anything before: a forge body does not pass through
        // git, so no git hook could ever see one.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && gh pr create --body 'x'"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(denied(&out), "a gh pr create must be checked: {out}");
    }

    #[test]
    fn an_mcp_git_commit_tool_is_submitted() {
        // The regression that let months of bylines through.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"mcp__git__git_commit","tool_input":{{"message":"feat: x","repo":"{}"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            denied(&out),
            "an MCP git-commit tool must be checked: {out}"
        );
    }

    #[test]
    fn an_mcp_pull_request_tool_is_submitted_by_name_shape() {
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        for tool in
            ["mcp__forge__create_pr", "mcp__forge__pr-create", "mcp__gh__create_pull_request"]
        {
            let payload = format!(
                r#"{{"tool_name":"{tool}","tool_input":{{"body":"x","cwd":"{}"}}}}"#,
                root.display()
            );
            let (_, out) = run(&root, &payload, Some(FAIL));
            assert!(denied(&out), "{tool} must be checked: {out}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn without_jq_the_gate_denies_rather_than_allowing_everything() {
        // Every field the gate reads comes from jq. With jq missing the old
        // shape read every field as empty, DOMAIN stayed empty, and the gate
        // allowed everything: success reported, nothing enforced. It must
        // refuse instead, and say why.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git commit -m x"}}}}"#,
            root.display()
        );
        let (_, out) = run_env(&root, &payload, Some(FAIL), false);
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            denied(&out),
            "a jq-less environment must deny, not pass everything: {out}"
        );
        assert!(
            out.contains("jq"),
            "the refusal names the missing tool: {out}"
        );
    }

    #[test]
    fn a_heredoc_body_is_visible_because_the_whole_input_is_scanned() {
        // The predecessor's `[^"]*` extraction stopped at the first quote, so a
        // heredoc hid the trailer entirely.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git commit -F - <<'EOF'\nfeat: x\n\nCo-Authored-By: Claude <a@b>\nEOF"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(denied(&out), "a heredoc body must be checked: {out}");
    }

    #[test]
    fn a_body_passed_by_file_is_read_and_submitted() {
        // Writing the body to a file and passing `--body-file` was a complete
        // bypass, since the predecessor only ever looked at the command string.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let body = root.join("body.md");
        std::fs::write(&body, "## Summary\n\nGenerated with [Claude Code](x)\n").unwrap();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && gh pr create --body-file {}"}}}}"#,
            root.display(),
            body.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(denied(&out), "a --body-file body must be read: {out}");
    }

    // --- the allow paths, so the hook is not simply denying everything ---

    #[test]
    fn an_unrelated_tool_is_left_alone() {
        // Matching every tool only works if irrelevant ones pass untouched;
        // otherwise the hook would block all work.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Read","tool_input":{{"file_path":"{}/x.rs"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!denied(&out), "an unrelated tool must not be denied: {out}");
    }

    #[test]
    fn an_unrelated_bash_command_is_left_alone() {
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git status"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(FAIL));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!denied(&out), "git status must not be denied: {out}");
    }

    #[test]
    fn a_passing_verdict_allows_the_tool() {
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git commit -m 'feat: x'"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, Some(PASS));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!denied(&out), "a passing verdict must allow: {out}");
    }

    #[test]
    fn it_fails_closed_with_no_launcher() {
        // Consistent with every other anomalous state: refuse and say how to fix
        // it, rather than guessing a weaker policy.
        let root_guard = scratch();
        let root = root_guard.path().to_path_buf();
        let payload = format!(
            r#"{{"tool_name":"Bash","tool_input":{{"command":"cd {} && git commit -m 'feat: x'"}}}}"#,
            root.display()
        );
        let (_, out) = run(&root, &payload, None);
        let _ = std::fs::remove_dir_all(&root);
        assert!(denied(&out), "no launcher must fail closed: {out}");
        assert!(
            out.contains("cargo install cargo-mock"),
            "and say how: {out}"
        );
    }
}
