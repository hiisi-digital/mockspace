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
//! The reader is not a shell and misreads what it does not know. It is therefore used to place a
//! path and to add paths, never to say that a command writes nothing: `_command_paths` always gives
//! the first path the command names, and the first one a plain search of the text finds where no word
//! the reader placed holds it. The source of a copy and the message of a commit are the two it leaves.
//!
//! The fragment needs `jq`, the hook helpers and `__INPUT`, and is put after the hook's own check for
//! `jq` where it has one. It defines:
//!
//! - `_command_steps <command>`: the simple commands of a command, each a line `D<tab><dir>` with the
//!   directory it runs in, then a line for each word: `A` for an assignment, `N` for the target of a
//!   move, `W` for the program and its arguments. Each has the word, and after a tab the word as it
//!   is spelled, variables unread. The text of a here-document is a line `H` with the directory of the
//!   command it is given to, 1 where that is a commit, and the text. A line `P` before a command says that it is fed by the one
//!   before it. A directory only the shell can tell starts with `?`;
//! - `_command_paths <mock dir>`: the paths under the mock directory to judge in `$COMMAND`, each
//!   absolute, or `?` and the path as far as it is known;
//! - `_commit_dirs <verbs>`: the directory of each `git` in `$COMMAND` run with one of the verbs, an
//!   alternation;
//! - `_tree_holding <path>`: the root of the working tree that holds a path, there or not;
//! - `_own_tree <path> <mock dir>`: the same where it is a working tree of the repository the hook was
//!   generated for and has the mock directory, and that repository's own root otherwise;
//! - `_commit_trees <verbs> <mock dir>`: that tree for each of `_commit_dirs`, each once.

/// The fragment, with no placeholder of its own.
pub(super) const COMMAND_TREE: &str = r##"# --- Which tree the call works in ---
# The directory the command starts in: the one the payload names, else the hook's own.
__CALL_DIR=$(printf '%s' "$__INPUT" | jq -r '.cwd // ""' 2>/dev/null || echo "")
[ -n "$__CALL_DIR" ] || __CALL_DIR=$(pwd)
__CALL_TOP=$(git -C "$__CALL_DIR" rev-parse --show-toplevel 2>/dev/null || echo "")

# Split as the shell splits. A frame is a group or a substitution: it has its own words and quotes, and its moves end with it.
_command_steps() {
    printf '%s\n' "$1" | __FROM="$__CALL_DIR" __TOP="$__CALL_TOP" LC_ALL=C awk '
        function unknown(path) { return path ~ /^[?]/ }
        # A move by `cd` reads `..` off the path as written, the way the shell does.
        function tidy(path,    parts, n, i, out, top) {
            n = split(path, parts, "/"); top = 0
            for (i = 1; i <= n; i++) {
                if (parts[i] == "" || parts[i] == ".") continue
                if (parts[i] == ".." && top > 0) { top--; continue }
                if (parts[i] != "..") out[++top] = parts[i]
            }
            path = ""
            for (i = 1; i <= top; i++) path = path "/" out[i]
            return (path == "") ? "/" : path
        }
        function join_dir(base, to) {
            if (to == "~" || to ~ /^~\//) return ENVIRON["HOME"] substr(to, 2)
            if (to ~ /^\// && to !~ /[$`]/) return to
            if (to ~ /[$`]/ || to ~ /^~/) return "?" ((to ~ /^\//) ? "" : "/") to
            return base "/" to
        }
        function move(to) { was = dir; dir = unknown(to) ? to : tidy(to) }
        function word_done() {
            if (has) { words[++count] = word; spelt[count] = raw }
            word = ""; raw = ""; has = 0
        }
        function assign(text,    at) { at = index(text, "="); vars[substr(text, 1, at - 1)] = substr(text, at + 1) }
        function command_done(    k, j, at, verb, bare) {
            word_done()
            if (!count) return
            for (j = 1; j <= count; j++) ran[depth] = ran[depth] " " words[j]
            ran[depth] = ran[depth] ";"
            k = 1; bare = 1
            while (k <= count) {
                if (words[k] ~ /^[A-Za-z_][A-Za-z0-9_]*=/) k++
                else if (words[k] ~ /^([{]|!|if|then|else|elif|do|while|until|time|command|exec|builtin|nohup|export|local|declare|readonly|typeset)$/) k++
                else if (words[k] ~ /^(env|sudo|nice|timeout|stdbuf|setsid)$/) {
                    verb = words[k++]; bare = 0
                    while (k <= count && words[k] ~ /^-/) { if (words[k] ~ /^(-n|-u|-s|-k)$/) k++; k++ }
                    if (verb == "timeout") k++
                }
                else break
            }
            if (piped) print "P"
            print "D\t" dir
            for (j = 1; j < k && j <= count; j++) if (words[j] ~ /^[A-Za-z_][A-Za-z0-9_]*=/) {
                print "A\t" words[j] "\t" spelt[j]
                if (k > count && bare) assign(words[j])
            }
            if (k <= count) {
                verb = words[k]; sub(/^.*\//, "", verb); at = dir
                if (verb == "case") cases[depth]++
                if (verb == "esac" && cases[depth]) cases[depth]--
                if (verb == "for" || verb == "read") delete vars[words[k + 1]]
                # A loop over one item is that item.
                if (verb == "for" && count == k + 3 && words[k + 3] !~ /[$`*?\[]/) vars[words[k + 1]] = words[k + 3]
                if (verb == "cd" || verb == "pushd") {
                    j = k + 1
                    while (j <= count && words[j] ~ /^-./) j++
                    if (j > count || words[j] ~ /^[<>]$/) { if (verb == "cd") move(ENVIRON["HOME"]); else move("?") }
                    else {
                        if (verb == "pushd") pushed[++pushes] = dir
                        print "N\t" words[j] "\t" spelt[j]
                        if (words[j] == "-") move(was == "" ? "?" : was)
                        else move(join_dir(dir, words[j]))
                    }
                }
                else if (verb == "popd") move(pushes ? pushed[pushes--] : "?")
                else {
                    if (verb == "git") {
                        for (j = k + 1; j <= count && words[j] ~ /^-/; j++) {
                            if (words[j] == "-C" || words[j] == "--work-tree") at = join_dir(at, words[++j])
                            else if (words[j] ~ /^--work-tree=/) at = join_dir(at, substr(words[j], 13))
                            else if (words[j] == "-c" || words[j] == "--git-dir") j++
                        }
                        if (at != dir) print "D\t" at
                    }
                    for (j = k; j <= count; j++) print "W\t" words[j] "\t" spelt[j]
                }
            }
            count = 0
        }
        # Every part of a pipeline runs in a shell of its own, so a move in one ends with it.
        function pipe_on() { command_done(); dir = begun; piped = 1 }
        function step_done() { command_done(); if (piped) dir = begun; piped = 0; begun = dir }
        function open_frame(kind,    j) {
            if (kind == "(") step_done()
            depth++
            kinds[depth] = kind; quotes[depth] = quote; held[depth] = word; spelled[depth] = raw; full[depth] = has; counts[depth] = count
            for (j = 1; j <= count; j++) { saved[depth, j] = words[j]; saved_raw[depth, j] = spelt[j] }
            dirs[depth] = dir; begins[depth] = begun; lists[depth] = listed; pipes[depth] = piped; stacks[depth] = pushes; cases[depth] = 0; ran[depth] = ""
            quote = ""; word = ""; raw = ""; has = 0; count = 0; piped = 0; begun = dir; listed = dir
        }
        # What a substitution prints, where the reader has it: the directory, and the root of the tree the call starts in.
        function printed(    said) {
            said = ran[depth]; sub(/ > \/dev\/null;$/, ";", said)
            if (said == " pwd;" && !unknown(dir)) return dir
            if (said == " git rev-parse --show-toplevel;" && dir == ENVIRON["__FROM"] && ENVIRON["__TOP"] != "") return ENVIRON["__TOP"]
            return "$()"
        }
        function close_frame(    j, said) {
            step_done(); said = printed()
            quote = quotes[depth]; word = held[depth]; raw = spelled[depth]; has = full[depth]; count = counts[depth]
            for (j = 1; j <= count; j++) { words[j] = saved[depth, j]; spelt[j] = saved_raw[depth, j] }
            dir = dirs[depth]; begun = begins[depth]; listed = lists[depth]; piped = pipes[depth]; pushes = stacks[depth]
            # One the text ends in is no substitution, and leaves the word before it as it was.
            if (kinds[depth] != "(" && i <= size) { word = word said; raw = raw "$()"; has = 1 }
            depth--
        }
        function add(text) { word = word text; raw = raw text; has = 1 }
        # A variable set earlier in the command is read; any other stays as it is spelled.
        function dollar(i,    next_c, name, end, value, parts, n, j, spelling) {
            next_c = substr(text, i + 1, 1)
            if (next_c == "(") {
                if (substr(text, i + 2, 1) == "(") {
                    end = index(substr(text, i), "))")
                    if (end) { add("$(())"); return i + end }
                }
                open_frame("$("); return i + 1
            }
            if (next_c == "\047" && quote == "") { quote = "$"; has = 1; return i + 1 }
            if (next_c == "{") {
                end = index(substr(text, i), "}")
                if (!end) { add("$"); return i }
                name = substr(text, i + 2, end - 3); end = i + end - 1
            } else {
                for (end = i; substr(text, end + 1, 1) ~ /[A-Za-z0-9_]/; end++) { }
                name = substr(text, i + 1, end - i)
            }
            spelling = substr(text, i, end - i + 1); has = 1
            if (name == "PWD" && !unknown(dir)) value = dir
            else if (name in vars) value = vars[name]
            else { add(spelling); return end }
            if (quote == "" && value ~ / /) {
                n = split(value, parts, " ")
                for (j = 1; j <= n; j++) { word = word parts[j]; raw = raw spelling; has = 1; if (j < n) word_done() }
            } else { word = word value; raw = raw spelling }
            return end
        }
        # Whether the text read now goes to a commit: the command being read is one, or a command whose substitution this is.
        function in_commit(    d, j, git) {
            git = 0
            for (j = 1; j <= count; j++) { if (words[j] ~ /^(.*\/)?git$/) git = 1; else if (git && words[j] == "commit") return 1 }
            for (d = depth; d > 0 && kinds[d] != "("; d--) {
                git = 0
                for (j = 1; j <= counts[d]; j++) { if (saved[d, j] ~ /^(.*\/)?git$/) git = 1; else if (git && saved[d, j] == "commit") return 1 }
            }
            return 0
        }
        # A here-document belongs to the command it is given to, and its text runs or is read where that command does.
        function heredoc_mark(i,    c, strip, mark) {
            strip = 0; mark = ""
            if (substr(text, i, 1) == "-") { strip = 1; i++ }
            while (substr(text, i, 1) ~ /[ \t]/) i++
            for (; i <= size; i++) {
                c = substr(text, i, 1)
                if (c ~ /[ \t\n;&|<>()]/) break
                if (c != "\047" && c != "\"" && c != "\\") mark = mark c
            }
            marks[++waiting] = mark; strips[waiting] = strip; owners[waiting] = dir "\t" in_commit()
            return i - 1
        }
        function skip_heredocs(i,    m, end, line, body) {
            for (m = 1; m <= waiting; m++) {
                body = ""
                while (i < size) {
                    end = index(substr(text, i + 1), "\n")
                    line = substr(text, i + 1, end - 1)
                    i += end
                    if (strips[m]) sub(/^\t+/, "", line)
                    if (line == marks[m]) break
                    gsub(/\t/, " ", line); body = body " " line
                }
                print "H\t" owners[m] "\t" body
            }
            waiting = 0
            return i
        }
        { text = text $0 "\n" }
        END {
            size = length(text); dir = ENVIRON["__FROM"]; begun = dir; listed = dir
            for (i = 1; i <= size; i++) {
                c = substr(text, i, 1); next_c = substr(text, i + 1, 1)
                if (quote == "\047") { if (c == quote) quote = ""; else if (i < size) add(c ~ /[\t\n]/ ? " " : c) }
                else if (quote == "$") {
                    if (c == "\047") quote = ""
                    else if (c == "\\") { i++; add(next_c) }
                    else if (i < size) add(c ~ /[\t\n]/ ? " " : c)
                }
                else if (c == "$") i = dollar(i)
                else if (c == "`") { if (depth && kinds[depth] == "`") close_frame(); else open_frame("`") }
                else if (quote == "\"") {
                    if (c == quote) quote = ""
                    else if (c == "\\" && next_c ~ /["\\$`\n]/) { i++; if (next_c != "\n") add(next_c) }
                    else if (i < size) add(c ~ /[\t\n]/ ? " " : c)
                }
                else if (c == "\\") { i++; if (next_c != "\n") add(next_c) }
                else if (c == "\047" || c == "\"") { quote = c; has = 1 }
                else if (c == " " || c == "\t") word_done()
                else if (c == "#" && !has) { while (i < size && substr(text, i + 1, 1) != "\n") i++ }
                else if (c == "\n") { step_done(); listed = dir; if (waiting) i = skip_heredocs(i) }
                else if (c == ";") { step_done(); listed = dir }
                else if (c == "&" && next_c == ">") word_done()
                else if (c == "&" && next_c == "&") { i++; step_done() }
                # A list sent to the background runs in a shell of its own.
                else if (c == "&") { step_done(); dir = listed; begun = dir }
                else if (c == "|" && next_c == "|") { i++; step_done() }
                else if (c == "|") { pipe_on(); if (next_c == "&") i++ }
                else if (c == "(" && next_c == "(" && !count && !has && index(substr(text, i), "))")) i += index(substr(text, i), "))")
                else if (c == "(") open_frame("(")
                else if (c == ")") {
                    command_done()
                    if (depth && !cases[depth]) close_frame(); else step_done()
                }
                else if (c == "<" && next_c == "<" && substr(text, i + 2, 1) != "<") { word_done(); i = heredoc_mark(i + 2) }
                else if (c == "<" || c == ">") {
                    if (word ~ /^[0-9]+$/) { word = ""; raw = ""; has = 0 }
                    word_done()
                    # A descriptor joined to another names no file.
                    if (match(substr(text, i + 1, 9), /^&[0-9-]+/)) { i += RLENGTH; continue }
                    words[++count] = c; spelt[count] = c
                    while (substr(text, i + 1, 1) ~ /[<>&|]/) i++
                }
                else add(c)
            }
            while (depth) close_frame()
            step_done()
        }'
}

_command_paths() {
    # The path in the first word of the text that holds the mock directory's name, cut where a quote or a bracket ends it.
    __FOUND=$(printf '%s\n' "$COMMAND" | grep -oE "[^ ]*$1[^ ]*" | head -n 1 \
        | grep -oE "[^[:space:]\"'()\`;&|<>=:,{}]*$1/[^[:space:]\"'()\`;&|<>,]*" | head -n 1 || true)
    _command_steps "$COMMAND" | __MOCK="$1" __FOUND="$__FOUND" __FROM="$__CALL_DIR" awk -F '\t' '
        function under_mock(path) { return index("/" path "/", "/" mock "/") }
        # A path is unknown where its front, down to the mock directory, is.
        function whole(word, from,    path) {
            path = (word ~ /^\//) ? word : (word ~ /^~\//) ? ENVIRON["HOME"] substr(word, 2) : from "/" word
            if (path !~ /^[?]/ && substr("/" path, 1, under_mock(path)) ~ /[$`]/) path = "?" path
            return path
        }
        function wrote(word,    path) {
            path = whole(word, dir)
            if (!under_mock(path)) return
            if (!(path in given)) { given[path] = 1; written[++w] = path }
        }
        # The first path under the mock directory inside a text, cut where a quote or a bracket ends it.
        function buried(text) {
            return match(text, "[^ \"\047()`;&|<>=:,{}]*" mock "/[^ \"\047()`;&|<>,]*") ? substr(text, RSTART, RLENGTH) : ""
        }
        # Named, written or not: the first such path of the command is judged whatever the command does with it. A word of several, a script for one, names the first of them. The path the plain search found is placed where the word that holds it names it, and is left to the end where no word does.
        function names(word, spelling, unjudged,    parts, n, i, path, hit) {
            hit = found != "" && !placed && index(spelling, found)
            if (hit) from_dir = dir
            if (unjudged) { if (hit) placed = 1; return }
            path = whole(word, dir)
            if (word ~ / / && word !~ /^[~\/]/ && !(path in given)) {
                n = split(word, parts, " ")
                for (i = 1; i <= n && !under_mock(parts[i]); i++) { }
                word = (i > n) ? buried(word) : parts[i]
                path = whole(word, dir)
                if (!index(word, found)) hit = 0
            }
            if (!under_mock(word)) { word = buried(word); path = whole(word, dir) }
            if (!under_mock(word)) return
            if (hit) placed = 1
            if (first == "") first = path
        }
        function flush(    v, from, j, arg, last, target, in_place, script, skip, sources, writer) {
            if (!count) return
            v = words[1]; sub(/^.*\//, "", v); from = 2; writer = 0; last = 0; target = ""; in_place = 0; script = 0; split("", sources)
            if (v == "git") {
                while (from <= count && words[from] ~ /^-/) { if (words[from] ~ /^(-C|-c|--git-dir|--work-tree)$/) from++; from++ }
                if (words[from] ~ /^(mv|rm|commit)$/) v = words[from++]
            }
            if (v == "xargs") for (j = 2; j <= count; j++) if (words[j] ~ /^(tee|mv|rm|cp|install|sed|perl)$/) { for (j = 1; j <= fed; j++) wrote(feeding[j]); break }
            if (v == "for") for (j = 2; j <= count; j++) if (under_mock(words[j])) wrote(words[j])
            if (v ~ /^(tee|mv|rm)$/) writer = 1
            if (v == "sed" || v == "perl") {
                script = 1
                for (j = from; j <= count; j++) {
                    if (words[j] ~ /^-[A-Za-z0-9]*i/ || words[j] ~ /^--in-place/) in_place = 1
                    if (words[j] ~ /^(-[A-Za-z0-9]*[ef]|--expression.*|--file.*)$/) script = 0
                }
            }
            skip = 0
            for (j = from; j <= count; j++) {
                arg = words[j]
                if (arg == ">") { wrote(words[++j]); continue }
                if (arg == "<") { j++; continue }
                if (skip) { skip = 0; continue }
                if (v == "cp" || v == "install") {
                    if (arg ~ /^-[A-Za-z]*t$/ || arg == "--target-directory") { target = words[++j]; continue }
                    if (arg ~ /^--target-directory=/) { target = substr(arg, 20); continue }
                    if (arg ~ /^-[A-Za-su-z]*t./) { sub(/^-[A-Za-su-z]*t/, "", arg); target = arg; continue }
                    # The value of an option is neither end of the copy.
                    if (arg ~ /^(-[A-Za-z]*S|--suffix)$/) { j++; continue }
                    if (v == "install" && arg ~ /^(-[A-Za-z]*[mog]|--mode|--owner|--group)$/) { j++; continue }
                    if (arg !~ /^-/) { if (last) sources[last] = 1; last = j }
                }
                else if (v == "dd") { if (arg ~ /^of=/) wrote(substr(arg, 4)) }
                else if (in_place) {
                    if (arg ~ /^-[A-Za-z0-9]*[ef]$/ || arg ~ /^--(expression|file)$/) skip = 1
                    else if (arg ~ /^-/ || arg == "") continue
                    else if (script) script = 0
                    else wrote(arg)
                }
                else if (writer && arg !~ /^-/) wrote(arg)
            }
            if (target != "") { wrote(target); if (last) sources[last] = 1 } else if (last) wrote(words[last])
            fed = 0
            for (j = 1; j <= count; j++) {
                arg = words[j]; feeding[++fed] = arg
                sub(/^[A-Za-z_-]+=/, "", arg)
                # A message is no path, whatever it names.
                names(arg, spelt[j], (j in sources) || v == "commit")
            }
            count = 0
        }
        BEGIN { mock = ENVIRON["__MOCK"]; found = ENVIRON["__FOUND"]; from_dir = ENVIRON["__FROM"]; sub(/^-+/, "", found) }
        $1 == "P" { flush() }
        $1 == "D" { flush(); dir = $2 }
        $1 == "A" { sub(/^[A-Za-z0-9_]+=/, "", $2); names($2, $3, 0) }
        $1 == "N" { names($2, $3, 0) }
        $1 == "H" { flush(); dir = $2; names($4, $4, $3) }
        $1 == "W" { words[++count] = $2; spelt[count] = $3 }
        END {
            flush()
            if (found != "" && !placed) { path = whole(found, from_dir); if (under_mock(found)) print path }
            if (first != "" && !(first in given)) print first
            for (j = 1; j <= w; j++) print written[j]
        }'
}

_commit_dirs() {
    _command_steps "$COMMAND" | __VERBS="^($1)\$" awk -F '\t' '
        BEGIN { verbs = ENVIRON["__VERBS"] }
        $1 == "D" { dir = $2; at = 0; found = 0; skip = 0 }
        $1 == "W" {
            at++
            if (at == 1) { git = ($2 ~ /^(.*\/)?git$/); next }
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
        case "$d" in
            "?"*) printf '%s\n' "$__HOOK_REPO_ROOT" ;;
            *) _own_tree "$d/." "$2" ;;
        esac
    done <<< "$dirs" | awk '!seen[$0]++'
}
# --- End which tree ---
"##;
