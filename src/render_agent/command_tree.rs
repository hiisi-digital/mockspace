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
//! `jq` where it has one. It defines:
//!
//! - `_command_steps <command>`: the steps of a command, each a line `D<tab><dir>` with the directory
//!   it runs in, `?` where only the shell can tell, and a line `W<tab><word>` for each of its words;
//! - `_command_paths <mock dir>`: the paths under the mock directory that `$COMMAND` writes, each
//!   absolute, or `?<tab><word>` for one whose directory only the shell can tell;
//! - `_commit_dirs <verbs>`: the directory of each step of `$COMMAND` that runs `git` with one of the
//!   verbs, an alternation;
//! - `_tree_holding <path>`: the root of the working tree that holds a path, there or not;
//! - `_own_tree <path> <mock dir>`: the same where it is a working tree of the repository the hook was
//!   generated for and has the mock directory, and that repository's own root otherwise;
//! - `_commit_trees <verbs> <mock dir>`: that tree for each of `_commit_dirs`, each once.

/// The fragment, with no placeholder of its own.
pub(super) const COMMAND_TREE: &str = r##"# --- Which tree the call works in ---
# The directory the command starts in: the one the payload names, else the hook's own.
__CALL_DIR=$(printf '%s' "$__INPUT" | jq -r '.cwd // ""' 2>/dev/null || echo "")
[ -n "$__CALL_DIR" ] || __CALL_DIR=$(pwd)

# Split as the shell splits: quotes, escapes, comments, here-documents, separators and groups. A `cd` or `pushd` moves what follows it, up to the end of its group; `git -C` moves its own step.
_command_steps() {
    printf '%s\n' "$1" | __FROM="$__CALL_DIR" LC_ALL=C awk '
        function join_dir(base, to) {
            if (to ~ /[$`]/ || to == "-") return "?"
            if (to == "~" || to ~ /^~\//) return ENVIRON["HOME"] substr(to, 2)
            if (to ~ /^\//) return to
            if (base == "?" || to ~ /^~/) return "?"
            return base "/" to
        }
        function word_done() {
            if (has) words[++count] = word
            word = ""; has = 0
        }
        function step_done(    k, at, j, verb) {
            word_done()
            k = 1
            while (k <= count && (words[k] ~ /^[A-Za-z_][A-Za-z0-9_]*=/ || words[k] ~ /^([{]|!|if|then|else|elif|do|while|until|time|env|command|exec|builtin|nohup|sudo)$/)) k++
            verb = words[k]
            if (k <= count && (verb == "cd" || verb == "pushd")) {
                j = k + 1
                while (j <= count && words[j] ~ /^-./) j++
                if (j <= count && words[j] !~ /^[<>|]$/) dir = join_dir(dir, words[j])
                else dir = (verb == "cd") ? ENVIRON["HOME"] : "?"
            } else if (k <= count && verb == "popd") {
                dir = "?"
            } else if (k <= count) {
                at = dir
                if (verb == "git") {
                    for (j = k + 1; j <= count && words[j] ~ /^-/; j++) {
                        if (words[j] == "-C" || words[j] == "--work-tree") at = join_dir(at, words[++j])
                        else if (words[j] ~ /^--work-tree=/) at = join_dir(at, substr(words[j], 13))
                        else if (words[j] == "-c" || words[j] == "--git-dir") j++
                    }
                }
                print "D\t" at
                for (j = k; j <= count; j++) print "W\t" words[j]
            }
            count = 0
        }
        function heredoc_mark(i,    c, strip, mark) {
            strip = 0; mark = ""
            if (substr(text, i, 1) == "-") { strip = 1; i++ }
            while (substr(text, i, 1) ~ /[ \t]/) i++
            for (; i <= size; i++) {
                c = substr(text, i, 1)
                if (c ~ /[ \t\n;&|<>()]/) break
                if (c != "\047" && c != "\"" && c != "\\") mark = mark c
            }
            marks[++waiting] = mark; strips[waiting] = strip
            return i - 1
        }
        function skip_heredocs(i,    m, end, line) {
            for (m = 1; m <= waiting; m++) {
                while (i < size) {
                    end = index(substr(text, i + 1), "\n")
                    line = substr(text, i + 1, end - 1)
                    i += end
                    if (strips[m]) sub(/^\t+/, "", line)
                    if (line == marks[m]) break
                }
            }
            waiting = 0
            return i
        }
        { text = text $0 "\n" }
        END {
            size = length(text); dir = ENVIRON["__FROM"]
            for (i = 1; i <= size; i++) {
                c = substr(text, i, 1); next_c = substr(text, i + 1, 1)
                if (quote != "") {
                    if (c == quote) quote = ""
                    else if (quote == "\"" && c == "\\" && next_c ~ /["\\$`\n]/) { i++; if (next_c != "\n") word = word next_c }
                    else if (i < size) word = word (c ~ /[\t\n]/ ? " " : c)
                }
                else if (c == "\\") { i++; if (next_c != "\n") { word = word next_c; has = 1 } }
                else if (c == "\047" || c == "\"") { quote = c; has = 1 }
                else if (c == " " || c == "\t") word_done()
                else if (c == "#" && !has) { while (i < size && substr(text, i + 1, 1) != "\n") i++ }
                else if (c == "\n") { step_done(); if (waiting) i = skip_heredocs(i) }
                else if (c == ";") step_done()
                else if (c == "&" && next_c == ">") word_done()
                else if (c == "&") { if (next_c == "&") i++; step_done() }
                else if (c == "|" && next_c == "|") { i++; step_done() }
                else if (c == "|") { word_done(); words[++count] = "|"; if (next_c == "&") i++ }
                else if (c == "(") { step_done(); held[++depth] = dir }
                else if (c == ")") { step_done(); if (depth) dir = held[depth--] }
                else if (c == "<" && next_c == "<" && substr(text, i + 2, 1) != "<") { word_done(); i = heredoc_mark(i + 2) }
                else if (c == "<" || c == ">") {
                    if (word ~ /^[0-9]+$/) { word = ""; has = 0 }
                    word_done(); words[++count] = c
                    while (substr(text, i + 1, 1) ~ /[<>&|]/) i++
                }
                else { word = word c; has = 1 }
            }
            step_done()
        }'
}

# A path counts where the word, or the word read from where its step runs, holds the mock directory's name. Steps that write are read first; a command whose writing step names no such path is judged by every word that does, as one whose paths are fed to the writer.
_command_paths() {
    _command_steps "$COMMAND" | __MOCK="$1" awk -F '\t' '
        function under_mock(path) { return index("/" path "/", "/" mock "/") }
        function whole(word) {
            if (substr("/" word, 1, under_mock(word)) ~ /[$`]/) return "?\t" word
            if (word ~ /^\//) return word
            if (word ~ /^~\//) return ENVIRON["HOME"] substr(word, 2)
            return (dir == "?") ? "?\t" word : dir "/" word
        }
        function flush(    j, last, writes, copy, arg, path) {
            last = count; writes = 0; copy = 0
            for (j = 1; j <= count; j++) {
                if (words[j] ~ /^(for|xargs|tee|mv|cp|rm|dd|install)$/) writes = 1
                if ((words[j] == "sed" || words[j] == "perl") && words[j + 1] ~ /^-i/) writes = 1
            }
            if (words[1] == "cp" || words[1] == "install") {
                copy = 1; last = 0
                for (j = 2; j <= count; j++) {
                    if (words[j] ~ /^(-t|--target-directory)/ || words[j] == "|") { copy = 0; break }
                    if (words[j] == "<" || words[j] == ">") j++
                    else last = j
                }
            }
            for (j = 1; j <= count; j++) {
                if (words[j] ~ /^[<>|]$/) continue
                arg = words[j]; sub(/^[A-Za-z_-]+=/, "", arg); path = whole(arg)
                if (under_mock(arg)) named[++n] = path
                else if (j > 1 && arg !~ /^-/ && under_mock(path)) path = "\t" (j == last) "\t" path
                else continue
                if (writes && (!copy || j == last || words[j - 1] == ">")) written[++w] = path
            }
            count = 0
        }
        BEGIN { mock = ENVIRON["__MOCK"] }
        $1 == "D" { flush(); dir = $2 }
        $1 == "W" { words[++count] = $2 }
        END {
            flush()
            for (j = 1; j <= w; j++) print written[j]
            if (!w) for (j = 1; j <= n; j++) print named[j]
        }' \
        | while IFS= read -r __path; do
            # A word that only its directory puts under the mock directory is a path where it is there, or could be made there: an expression or a pattern among the words is neither.
            case "$__path" in
                "$__TAB"[01]"$__TAB"*)
                    __bare=${__path#"$__TAB"[01]"$__TAB"}
                    [ -e "$__bare" ] \
                        || { [ "${__path#"$__TAB"1}" != "$__path" ] && [ -d "$(dirname "$__bare")" ]; } \
                        || continue
                    __path=$__bare ;;
            esac
            printf '%s\n' "$__path"
        done
}
__TAB=$(printf '\t')

_commit_dirs() {
    _command_steps "$COMMAND" | __VERBS="^($1)\$" awk -F '\t' '
        BEGIN { verbs = ENVIRON["__VERBS"] }
        $1 == "D" { dir = $2; at = 0; found = 0; skip = 0 }
        $1 == "W" {
            at++
            if (at == 1) { git = ($2 == "git"); next }
            if (!git || found) next
            if (skip) { skip = 0; next }
            if ($2 ~ /^(-C|-c|--git-dir|--work-tree)$/) { skip = 1; next }
            if ($2 ~ /^-/) next
            found = 1
            if ($2 ~ verbs) print dir
        }'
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
        if [ "$d" = "?" ]; then printf '%s\n' "$__HOOK_REPO_ROOT"; else _own_tree "$d/." "$2"; fi
    done <<< "$dirs" | awk '!seen[$0]++'
}
# --- End which tree ---
"##;
