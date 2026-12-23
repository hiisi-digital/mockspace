//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that reads a command into its steps and the directories each may run in.
//!
//! The reader is not a shell and misreads what it does not know. It is therefore used to place a
//! path and to add paths, never to say that a command writes nothing it was seen to write before.
//!
//! `_command_steps <command>` prints the simple commands of a command. Each begins with a line
//! `D<tab><dirs>`, the directories it may run in, the likeliest first, with the byte 034 between
//! them. There is more than one where only the shell can tell whether a move before it was made: a
//! `cd` in a branch, in the body of a function, after `&&` or `||`, or into a directory that is not
//! there. A directory only the shell can name starts with `?`. It ends with 4 where a `CDPATH` leads to
//! more places than are judged, and [`super::command_tree`]'s `_read_through` says so. Then come
//!
//! - `C<tab><dirs>`, for a `git` that names its directory itself, which is where it works;
//! - a line for each word: `A` for an assignment, `N` for the target of a move, `W` for the program
//!   and its arguments, each with the word and, after a tab, the word as it is spelled, variables
//!   unread;
//! - `R<tab><sign><tab><word><tab><spelling>` for a redirect that names a file, `>` where it is
//!   written and `<` where it is read.
//!
//! A variable may hold several values for the same reasons a command may run in several places. A
//! command that reads one is printed once for each value.
//!
//! A line `P` before a command says that it is fed by the one before it. The text of a here-document
//! is a line `H` with the directories of the command it is given to, 1 where that is a commit, and
//! the text.

/// The fragment. It needs `__CALL_DIR` and `__CALL_TOP`.
pub(super) const COMMAND_STEPS: &str = r##"# Split as the shell splits. A frame is a group or a substitution: it has its own words and quotes, and its moves end with it. A block is what a keyword or a brace opens: its moves outlive it, where it ran.
_command_steps() {
    printf '%s\n' "$1" | __FROM="$__CALL_DIR" __TOP="$__CALL_TOP" __CDPATH="$__CALL_CDPATH" LC_ALL=C awk '
        function unknown(path) { return path ~ /^[?]/ }
        # The directories a command may run in are one text, the likeliest first.
        function union(a, b,    parts, n, i) {
            n = split(b, parts, OR)
            for (i = 1; i <= n; i++) if (index(OR a OR, OR parts[i] OR) == 0) a = (a == "") ? parts[i] : a OR parts[i]
            return a
        }
        # A move by `cd` reads `..` off the path as written, the way the shell does.
        function tidy(path,    parts, n, i, out, top) {
            if (unknown(path)) return path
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
        function join_dir(base, to,    parts, n, i, all) {
            if (to == "~" || to ~ /^~\//) return ENVIRON["HOME"] substr(to, 2)
            if (to ~ /^\// && to !~ /[$`]/) return to
            if (to ~ /[$`]/ || to ~ /^~/) return "?" ((to ~ /^\//) ? "" : "/") to
            n = split(base, parts, OR); all = ""
            for (i = 1; i <= n; i++) all = union(all, parts[i] "/" to)
            return all
        }
        function move(to,    parts, n, i) {
            was = dir; n = split(to, parts, OR); dir = ""
            for (i = 1; i <= n; i++) dir = union(dir, tidy(parts[i]))
        }
        # Where a relative target leads by way of `CDPATH`: to the plain place, which stays the first, and into each directory of the list that is there. One that is not there is passed over by the shell, unless the command may have made it. `LIST` holds the values it may have.
        function by_list(base, to, list,    ways, w, n, parts, p, i, all, more, m, at) {
            all = join_dir(base, to)
            if (list == "" || to ~ /^([\/~]|[.][.]?(\/|$))/) return all
            w = split(list, ways, OR)
            for (i = 1; i <= w; i++) {
                if (ways[i] == RAW) { all = union(all, "?/" to); continue }
                n = split(ways[i], parts, ":")
                for (p = 1; p <= n; p++) if (parts[p] != "") {
                    m = split(join_dir(join_dir(base, parts[p]), to), more, OR)
                    for (at = 1; at <= m; at++) if (makes || unknown(more[at]) || is_there(tidy(more[at]))) all = union(all, tidy(more[at]))
                }
            }
            # A list with directories of its own beside the plain place leads to more places with each move.
            if (split(all, more, OR) > PLACES) exit 4
            return all
        }
        # The list as the command at `k` has it: its own assignment before the one of the shell.
        function list_at(k,    j, value) {
            value = vars[LIST]
            for (j = 1; j < k; j++) if (words[j] ~ /^CDPATH[+]?=/) value = (words[j] ~ /^CDPATH=/) ? substr(words[j], 8) : RAW
            return (value ~ /[$`]/) ? RAW : value
        }
        # One that does not run has said nothing.
        function is_there(path,    said, quoted) {
            if (path in there) return there[path]
            quoted = path; gsub(/\047/, "\047\\\047\047", quoted); said = system("[ -d \047" quoted "\047 ]")
            if (said != 0 && said != 1) exit 3
            return there[path] = (said == 0)
        }
        # What a word that asks where the shell stands may say. One place is that place. Of several it says each the reader can name, and what only the shell can tell beside them, so a path from it is judged as an unknown one too.
        function stood_in(from,    parts, n, i, all) {
            n = split(from, parts, OR); all = ""
            for (i = 1; i <= n; i++) if (!unknown(parts[i])) all = union(all, parts[i])
            return (n > 1 && all != "") ? all OR RAW : all
        }
        # A `cd` moves nothing where the command before it decides whether it runs, or where its directory is not there. One the command makes first is not there yet either, so both places stay.
        function may_stay(before,    parts, n, i) {
            if (joined) doubt = union(doubt, before)
            if (joined || strict) return
            n = split(dir, parts, OR)
            for (i = 1; i <= n; i++) if (!unknown(parts[i]) && !is_there(parts[i])) { doubt = union(doubt, before); return }
        }
        function word_done() {
            if (has) { words[++count] = word; spelt[count] = raw }
            word = ""; raw = ""; has = 0
        }
        # A variable holds each value it may have, the likeliest first, and RAW where only the shell has it. It is kept over branches and lists the way the directory is.
        function value_of(name) { return (name in vars) ? vars[name] : RAW }
        # `latest` is what was set last in the text, on any way the shell goes on from.
        function set_var(name, value) {
            if (name == "CDPATH") set_var(LIST, value)
            if (value != RAW) latest[name] = value
            if (joined || piped) unsure[blocks, name] = union(unsure[blocks, name], value_of(name))
            vars[name] = value
        }
        function assign(text, again,    at, name, value) {
            at = index(text, "="); name = substr(text, 1, at - 1); value = substr(text, at + 1)
            if (name ~ /[+]$/) { sub(/[+]$/, "", name); value = (value_of(name) ~ ("[" RAW OR "]")) ? RAW : value_of(name) value }
            if (again) { vars[name] = union(vars[name], value); if (name == "CDPATH") vars[LIST] = union(vars[LIST], value) }
            else set_var(name, value)
        }
        function settle_vars(sure,    name) {
            for (name in vars) if ((blocks, name) in unsure) { if (!sure) vars[name] = union(vars[name], unsure[blocks, name]); delete unsure[blocks, name] }
        }
        # What was set last is as it was where a branch or a frame began, once that one leaves the shell or ends.
        function hold_latest(    name) { for (name in vars) if (name in latest) b_latest[blocks, name] = latest[name]; else delete b_latest[blocks, name] }
        function drop_latest(    name) { for (name in vars) if ((blocks, name) in b_latest) latest[name] = b_latest[blocks, name]; else delete latest[name] }
        function hold_vars(    name) { for (name in vars) { b_vars[blocks, name] = vars[name]; delete b_after[blocks, name]; delete unsure[blocks, name] } }
        function was_in(name) { return ((blocks, name) in b_vars) ? b_vars[blocks, name] : RAW }
        function drop_vars(    name) { for (name in vars) delete b_vars[blocks, name] }
        function fresh_list() { joined = 0; orred = 0; quits = 0; dies = 0; doubt = ""; listed = dir; begun = dir }
        # Where the shell stands once a list of `&&` and `||` is over. `sure` is where it stands if the list succeeded.
        function list_done() {
            settle_vars(orred && quits)
            if (orred) {
                if (quits) { dir = kept; doubt = ""; dies = 0 }
                else dir = (dir == other) ? kept : union(dir, kept)
            }
            sure = dir; dir = union(dir, doubt)
            if (dies && !joined) left = 1
            fresh_list()
        }
        function open_block(kind) {
            blocks++
            b_kind[blocks] = kind; b_dir[blocks] = dir; b_listed[blocks] = listed; b_begun[blocks] = begun; b_piped[blocks] = piped
            b_joined[blocks] = joined; b_orred[blocks] = orred; b_quits[blocks] = quits; b_dies[blocks] = dies; b_doubt[blocks] = doubt
            b_kept[blocks] = kept; b_other[blocks] = other; b_left[blocks] = left
            b_ends[blocks] = ""; b_else[blocks] = dir
            piped = 0; left = 0; fresh_list()
            hold_vars(); hold_latest()
        }
        function drop_block() {
            listed = b_listed[blocks]; begun = b_begun[blocks]; piped = b_piped[blocks]
            joined = b_joined[blocks]; orred = b_orred[blocks]; quits = b_quits[blocks]; dies = b_dies[blocks]; doubt = b_doubt[blocks]
            kept = b_kept[blocks]; other = b_other[blocks]; left = b_left[blocks]
            blocks--
        }
        # A branch that leaves the shell takes its moves and its variables with it.
        function branch_done(to,    name) {
            if (!left) b_ends[blocks] = union(b_ends[blocks], dir)
            for (name in vars) { if (!left) b_after[blocks, name] = union(b_after[blocks, name], vars[name]); vars[name] = was_in(name) }
            if (left) drop_latest(); else hold_latest()
            left = 0; dir = to; fresh_list()
        }
        # A `return` ends a function where the shell stands, and a `break` or `continue` ends a turn of a loop there.
        function ends_at(kind,    b, name) {
            for (b = blocks; b && b_kind[b] != "frame" && b_kind[b] != kind; b--) { }
            if (!b || b_kind[b] != kind) return 0
            b_ends[b] = union(b_ends[b], dir)
            for (name in vars) b_after[b, name] = union(b_after[b, name], vars[name])
            return 1
        }
        function close_block(kind,    from, gone, name) {
            if (!blocks || b_kind[blocks] !~ kind) return
            list_done(); from = b_dir[blocks]
            if (b_kind[blocks] == "{") { gone = left; for (name in vars) vars[name] = union(vars[name], was_in(name)) }
            else {
                branch_done(dir)
                if (b_kind[blocks] != "if") b_ends[blocks] = union(b_ends[blocks], from)
                if (b_else[blocks] != "") b_ends[blocks] = union(b_ends[blocks], b_else[blocks])
                gone = (b_ends[blocks] == ""); dir = gone ? from : b_ends[blocks]
                for (name in vars) {
                    if ((blocks, name) in b_after) vars[name] = b_after[blocks, name]
                    if (b_kind[blocks] != "if" || b_else[blocks] != "") vars[name] = union(vars[name], was_in(name))
                }
            }
            drop_vars(); drop_block()
            if (gone && !piped) { quits = 1; dies = 1 }
            if (joined && dir != from) doubt = union(doubt, from)
        }
        # What a word that opens or parts a block does to the directory.
        function keyword(word) {
            if (word == "{") { open_block(naming ? "fn" : "{"); naming = 0 }
            else if (word == "if") open_block("if")
            else if (word ~ /^(while|until)$/) open_block("loop")
            else if (blocks && word ~ /^(then|do)$/) { b_else[blocks] = dir; dir = sure; fresh_list() }
            else if (blocks && word == "elif") branch_done(b_else[blocks])
            else if (blocks && word == "else") { branch_done(b_else[blocks]); b_else[blocks] = "" }
        }
        # A command with a variable of several values is one command for each of them.
        function command_done(    n, j, most, ways, name, read, was_words, was_spelt, was_count) {
            word_done()
            if (!count) return
            most = 1; read = 0
            for (j = 1; j <= count; j++) {
                was_words[j] = words[j]; was_spelt[j] = spelt[j]
                if (words[j] ~ MANY) for (name in vars) if (!(name in pick) && (index(words[j], MARK name MARK) || index(words[j], SPLIT name SPLIT))) { pick[name] = gsub(OR, OR, vars[name]) + 1; most *= pick[name]; read = 1 }
            }
            was_count = count
            # Every way to choose one value of each, up to a limit. Past it come the ways that take the nth value of every variable with as many of them, as the arms of one `case` set them, with each value of those that have another number, up to twice the limit; then the one where each has what was set last, the one where it has the last of the values it may still have, and the one where only the shell has them.
            crossed = 1; split("", every)
            for (name in pick) if (!(pick[name] in every)) { every[pick[name]] = crossed; crossed *= pick[name] }
            if (crossed > 2 * WAYS) crossed = 2 * WAYS
            ways = (most > WAYS) ? WAYS + crossed + 3 : most
            for (n = 0; n < ways; n++) {
                if (read) {
                    count = 0
                    for (j = 1; j <= was_count; j++) put_words(was_words[j], was_spelt[j], n)
                }
                if (count) run_command(n > 0)
            }
            count = 0; split("", pick)
        }
        # The word with one value of each variable in it, by the nth of the ways to choose them. One out of quotes is split as the shell splits it.
        function put_words(word, spelling, n,    parts, held, name, i, value, values, splits, total) {
            splits = index(word, SPLIT); i = n
            for (name in pick) {
                split(vars[name], values, OR)
                held = pick[name]
                if (n < WAYS) { value = values[i % held + 1]; i = int(i / held) }
                else if (n < WAYS + crossed) value = values[int((n - WAYS) / every[held]) % held + 1]
                else if (n == WAYS + crossed && (name in latest)) value = latest[name]
                else value = (n > WAYS + crossed + 1) ? RAW : (values[held] == RAW && held > 1) ? values[held - 1] : values[held]
                if (value == RAW) value = "$" name
                word = swapped(swapped(word, MARK name MARK, value), SPLIT name SPLIT, value)
            }
            if (!splits || word !~ / /) { words[++count] = word; spelt[count] = spelling; return }
            total = split(word, parts, " ")
            for (i = 1; i <= total; i++) { words[++count] = parts[i]; spelt[count] = spelling }
        }
        function swapped(text, from, to,    at, out) {
            out = ""
            while ((at = index(text, from))) { out = out substr(text, 1, at - 1) to; text = substr(text, at + length(from)) }
            return out text
        }
        function run_command(again,    k, j, at, verb, bare, fed) {
            if (!again) {
                for (j = 1; j <= count; j++) ran[depth] = ran[depth] " " words[j]
                ran[depth] = ran[depth] ";"
                goes_on = 0
            }
            k = 1; bare = 1; fed = piped
            while (k <= count) {
                if (words[k] ~ /^[A-Za-z_][A-Za-z0-9_]*[+]?=/) k++
                else if (words[k] ~ /^[<>]$/) k += 2
                else if (words[k] ~ /^([{]|!|if|then|else|elif|do|while|until|time|command|exec|builtin|nohup|export|local|declare|readonly|typeset)$/) { if (!again) keyword(words[k]); k++ }
                else if (words[k] == "function") { naming = 1; k += 2 }
                else if (words[k] ~ /^(env|sudo|nice|timeout|stdbuf|setsid)$/) {
                    verb = words[k++]; bare = 0
                    while (k <= count && words[k] ~ /^-/) { if (words[k] ~ /^(-n|-u|-s|-k)$/) k++; k++ }
                    if (verb == "timeout") k++
                }
                else break
            }
            if (again) dir = stood; else stood = dir
            if (words[k] ~ /^(.*\/)?(mkdir|git|cp|mv|ln|tar|unzip|rsync|install|cargo)$/) makes = 1
            verb = (k <= count) ? words[k] : ""; sub(/^.*\//, "", verb); at = dir
            if (verb != "") naming = 0
            # What a block is given is opened where the block starts.
            if (blocks && verb ~ /^([}]|fi|done|esac)$/) at = b_dir[blocks]
            if (fed && !again) print "P"
            if (again) print "O"
            print "D\t" at
            for (j = 1; j < k && j <= count; j++) {
                if (words[j] ~ /^[<>]$/) { said(words[j], j + 1); j++; continue }
                if (words[j] !~ /^[A-Za-z_][A-Za-z0-9_]*[+]?=/) continue
                print "A\t" words[j] "\t" spelt[j]
                if (k > count && bare) assign(words[j], again)
            }
            if (k <= count) {
                if (!again) change_shell(k, verb, fed)
                if (verb == "cd" || verb == "pushd") {
                    j = k + 1; at = dir
                    while (j <= count && words[j] ~ /^-./) j++
                    if (j > count || words[j] ~ /^[<>]$/) { if (verb == "cd") move(ENVIRON["HOME"]); else move("?") }
                    else {
                        if (verb == "pushd") pushed[++pushes] = dir
                        print "N\t" words[j] "\t" spelt[j]
                        if (words[j] == "-") move(was == "" ? "?" : was)
                        else move(by_list(dir, words[j], list_at(k)))
                    }
                    may_stay(at)
                    if (again) dir = union(moved, dir); moved = dir
                    for (; j <= count; j++) if (words[j] ~ /^[<>]$/) said(words[j], ++j)
                }
                else if (verb == "popd") {
                    if (!again) { at = dir; move(pushes ? pushed[pushes--] : "?"); may_stay(at) }
                    for (j = k + 1; j <= count; j++) if (words[j] ~ /^[<>]$/) said(words[j], ++j)
                }
                else {
                    if (verb == "git") {
                        for (j = k + 1; j <= count && words[j] ~ /^-/; j++) {
                            if (words[j] == "-C" || words[j] == "--work-tree") at = join_dir(at, words[++j])
                            else if (words[j] ~ /^--work-tree=/) at = join_dir(at, substr(words[j], 13))
                            else if (words[j] ~ /^(-c|--git-dir|--namespace|--config-env|--super-prefix|--attr-source)$/) j++
                        }
                        if (at != dir) print "C\t" at
                    }
                    for (j = k; j <= count; j++) if (words[j] ~ /^[<>]$/) said(words[j], ++j); else print "W\t" words[j] "\t" spelt[j]
                }
            }
        }
        # What a command does to the blocks, the variables and the list it stands in.
        function change_shell(k, verb, fed,    j, name) {
            if (verb == "}") close_block("^([{]|fn)$")
            if (verb == "fi") close_block("^if$")
            if (verb == "done") close_block("^loop$")
            if (verb == "case") { cases[depth]++; open_block("case") }
            if (verb == "esac" && cases[depth]) { cases[depth]--; close_block("^case$") }
            # The shell goes past a `return` outside a function and a `break` outside a loop.
            if (!fed && (verb == "exit" || (verb == "return" && ends_at("fn")) || (verb ~ /^(break|continue)$/ && ends_at("loop")))) {
                quits = 1; dies = (verb ~ /^(exit|return)$/)
            }
            if (verb == "set" && words[k + 1] ~ /^-[a-z]*e/) strict = 1
            if (verb == "for" || verb == "select") set_var(words[k + 1], RAW)
            if (verb ~ /^(read|unset|mapfile|readarray|getopts)$/) for (j = k + 1; j <= count; j++) if (words[j] ~ /^[A-Za-z_][A-Za-z0-9_]*$/) { set_var(words[j], RAW); if (verb == "unset" && words[j] == "CDPATH") set_var(LIST, "") }
            # A loop over one item is that item.
            if (verb == "for" && count == k + 3 && words[k + 3] !~ /[$`*?\[]/) vars[words[k + 1]] = words[k + 3]
            if (verb == "for" || verb == "select") open_block("loop")
            # What another file or a text says is run here, and may set any variable. That it sets the list a `cd` looks in is not supposed.
            if (verb ~ /^(eval|source|[.])$/) for (name in vars) if (name != LIST) vars[name] = union(vars[name], RAW)
            if (verb == "printf" && words[k + 1] == "-v") set_var(words[k + 2], RAW)
        }
        # One into a substitution names no file.
        function said(sign, j) { if (j <= count && words[j] !~ /^[<>]$/) print "R\t" sign "\t" words[j] "\t" spelt[j] }
        # Every part of a pipeline runs in a shell of its own, so a move or an exit in one ends with it.
        function pipe_on(    q, d) { q = quits; d = dies; command_done(); quits = q; dies = d; dir = begun; piped = 1; goes_on = 1 }
        function step_done() { command_done(); if (piped) dir = begun; piped = 0; begun = dir }
        # What follows `&&` runs where the left side stands, and what follows `||` there or where the list began.
        function and_or(is_or) {
            step_done(); goes_on = 1; joined = 1
            # What stands after `|| exit 1 &&` runs only where the shell did not leave.
            if (quits && !is_or) { if (orred) { dir = kept; begun = dir }; quits = 0; dies = 0; orred = 0; doubt = "" }
            if (!is_or) return
            kept = !orred ? dir : (dir == other) ? kept : union(kept, dir)
            orred = 1; quits = 0; dies = 0; dir = union(dir, listed); other = dir; begun = dir
        }
        function open_frame(kind,    j) {
            if (kind == "(") step_done()
            naming = 0; open_block("frame")
            depth++
            kinds[depth] = kind; quotes[depth] = quote; held[depth] = word; spelled[depth] = raw; full[depth] = has; counts[depth] = count
            for (j = 1; j <= count; j++) { saved[depth, j] = words[j]; saved_raw[depth, j] = spelt[j] }
            bases[depth] = blocks; stacks[depth] = pushes; cases[depth] = 0; ran[depth] = ""
            quote = ""; word = ""; raw = ""; has = 0; count = 0
        }
        # What a substitution prints, where the reader has it: the directory, and the root of the tree the call starts in.
        function printed(    did) {
            did = ran[depth]; sub(/ > \/dev\/null;$/, ";", did)
            if (did == " pwd;" && stood_in(dir) != "") return index(stood_in(dir), OR) ? PLACED : stood_in(dir)
            if (did == " git rev-parse --show-toplevel;" && dir == ENVIRON["__FROM"] && ENVIRON["__TOP"] != "") return ENVIRON["__TOP"]
            return "$()"
        }
        function close_frame(    j, prints, name, stands) {
            step_done(); prints = printed(); stands = stood_in(dir)
            quote = quotes[depth]; word = held[depth]; raw = spelled[depth]; has = full[depth]; count = counts[depth]
            for (j = 1; j <= count; j++) { words[j] = saved[depth, j]; spelt[j] = saved_raw[depth, j] }
            blocks = bases[depth]; dir = b_dir[blocks]; drop_latest(); for (name in vars) vars[name] = was_in(name); drop_vars(); drop_block(); pushes = stacks[depth]
            # One of several places is a variable of several values, read as any other.
            if (prints == PLACED) { name = PLACED ++placed; vars[name] = stands; prints = (quote == "" ? SPLIT name SPLIT : MARK name MARK) }
            # One the text ends in is no substitution, and leaves the word before it as it was.
            if (kinds[depth] != "(" && i <= size) { word = word prints; raw = raw "$()"; has = 1 }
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
            if (name == "PWD" && stood_in(dir) != "") { value = stood_in(dir); if (index(value, OR)) vars[name] = value }
            else if (value_of(name) != RAW) value = vars[name]
            else { add(spelling); return end }
            if (index(value, OR)) { word = word (quote == "" ? SPLIT name SPLIT : MARK name MARK); raw = raw spelling; return end }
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
        # `name()` before a body, which only a call runs.
        function names_function(    j) {
            if (!match(substr(text, i, 9), /^\([ \t]*\)/) || (has ? word : words[count]) !~ /^[A-Za-z_][A-Za-z0-9_:.-]*$/) return 0
            if (has) word_done()
            # Only a keyword may stand before the name.
            for (j = 1; j < count; j++) if (words[j] !~ /^([{]|!|then|else|do|function)$/) return 0
            count--; if (count && words[count] == "function") count--
            command_done(); naming = 1; i += RLENGTH - 1
            return 1
        }
        BEGIN { depth = 0; blocks = 0; WAYS = 256; OR = "\034"; RAW = "\002"; SPLIT = "\003"; MARK = "\004"; MANY = "[" SPLIT MARK "]"; LIST = "\005"; PLACED = "\006"; PLACES = 32; vars[LIST] = ENVIRON["__CDPATH"] }
        { text = text $0 "\n" }
        END {
            size = length(text); dir = ENVIRON["__FROM"]; fresh_list()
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
                else if (c == "\n") {
                    # A list goes on past the end of a line that ends in its operator.
                    word_done(); if (count || !goes_on) { step_done(); list_done() }
                    if (waiting) i = skip_heredocs(i)
                }
                else if (c == ";" && next_c ~ /[;&]/) { i++; step_done(); list_done(); if (blocks && b_kind[blocks] == "case") branch_done(b_dir[blocks]) }
                else if (c == ";") { step_done(); list_done() }
                else if (c == "&" && next_c == ">") word_done()
                else if (c == "&" && next_c == "&") { i++; and_or(0) }
                # A list sent to the background runs in a shell of its own.
                else if (c == "&") { step_done(); dir = listed; fresh_list() }
                else if (c == "|" && next_c == "|") { i++; and_or(1) }
                else if (c == "|") { pipe_on(); if (next_c == "&") i++ }
                else if (c == "(" && next_c == "(" && !count && !has && index(substr(text, i), "))")) i += index(substr(text, i), "))")
                else if (c == "(" && names_function()) continue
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
                    # One that opens a file both ways may write it.
                    while (substr(text, i + 1, 1) ~ /[<>&|]/) { i++; if (substr(text, i, 1) == ">") { words[count] = ">"; spelt[count] = ">" } }
                }
                else add(c)
            }
            while (depth) close_frame()
            step_done()
        }'
}
"##;
