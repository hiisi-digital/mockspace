//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that reads the paths a command writes.
//!
//! `_command_paths <mock dir>` prints the paths under the mock directory to judge in `$COMMAND`,
//! each absolute, or `?` and the path as far as it is known. A path is printed once for each
//! directory its step may run in. One that is a pattern over the rounds is marked with a `!`, and one
//! that is only taken off the index of git, which leaves the file, with a `=` before that.
//!
//! Every path the command is read to write is one. Beside them stands an older and wider test: where
//! one of the words `_names_a_writer` looks for is in the text, the first path the command names is
//! given too, whatever the command does with it, and the first one a plain search of the text finds
//! where no word the reader placed holds it. The source of a copy and the message of a commit are the
//! two it leaves. Where that first path is one a program only prints from it is marked with a `~`, and
//! each other path the text names follows with a `+`: the first is no write, so where it would be
//! refused they are judged in its place, and where it would not nothing changes for it. A command of
//! the form that only stores a text ([`super::command_stored`]) writes nothing under the mock
//! directory, and none is printed for it.

/// The fragment. It needs [`super::command_steps::COMMAND_STEPS`],
/// [`super::command_stored::COMMAND_STORED`] and `$COMMAND`.
pub(super) const COMMAND_PATHS: &str = r##"# Whether one of the words that always asked for a reading stands in the command. The first path the text names is judged where one does, whatever the command does with it.
_names_a_writer() {
    _matches "$COMMAND" -E '(^|[[:space:]])(tee|mv|cp|rm|dd|install|sed[[:space:]]+-i|perl[[:space:]]+-i)([[:space:]]|$)'
}

# Whether a program that prints may be another here, or a word may name what an earlier one did: by a function or an alias of its name, another place for programs, or `$_`.
_names_may_be_others() {
    _matches "$COMMAND" -E '[$][{]?_([^[:alnum:]_]|$)|(^|[^[:alnum:]_])(cat|nl|head|tail|g?sed)[[:space:]]*[(]|(^|[[:space:];&|(])((function|alias)[[:space:]]|PATH=)'
}

_command_paths() {
    local named="" others=""
    if _only_stores_text "$1"; then return 0; fi
    if _names_a_writer; then named=1; fi
    if [ -n "$named" ] && _names_may_be_others; then others=1; fi
    # The paths of the text that hold the mock directory's name, a line each, cut where a quote or a bracket ends one. Where the first word that holds the name has no such path there is none.
    __FOUND=""
    [ -z "$named" ] || __FOUND=$(printf '%s\n' "$COMMAND" | __MOCK="$1" LC_ALL=C awk '
        { rest = $0
          while (!none && match(rest, "[^ ]*" ENVIRON["__MOCK"] "[^ ]*")) {
            word = substr(rest, RSTART, RLENGTH); rest = substr(rest, RSTART + RLENGTH); none = !seen
            while (match(word, "[^ \t\v\f\r\"\047()`;&|<>=:,{}]*" ENVIRON["__MOCK"] "/[^ \t\v\f\r\"\047()`;&|<>,]*")) { seen = 1; none = 0; print substr(word, RSTART, RLENGTH); word = substr(word, RSTART + RLENGTH) }
          }
        }') || _unread "awk does not read the command"
    _command_steps "$COMMAND" | __MOCK="$1" __NAMED="$named" __OTHERS="$others" __FOUND="$__FOUND" __FROM="$__CALL_DIR" awk -F '\t' '
        function under_mock(path) { return index("/" path "/", "/" mock "/") }
        function first_of(from) { sub(OR ".*", "", from); return from }
        # Whether a word is a path under it from any of the directories of its step.
        function may_be_under(word,    n, i, dirs) { n = split(dir, dirs, OR); for (i = 1; i <= n; i++) if (under_mock(whole(word, dirs[i]))) return 1; return 0 }
        # Whether a word is the mock directory itself from any of them.
        function may_be_mock(word,    n, i, dirs) { n = split(dir, dirs, OR); for (i = 1; i <= n; i++) if (whole(word, dirs[i]) ~ ("/" mock "/*$")) return 1; return 0 }
        # The path with nothing in it that names the place it stands in already: a doubled slash, a `.`, or a directory and the `..` after it. One name of several directories is left with its `..`.
        function straight(path,    before) {
            gsub(/\/+/, "/", path)
            while (sub(/\/[.]\//, "/", path)) { }
            while (match(path, /\/[^\/$`*?\[{]+\/[.][.](\/|$)/) && substr(path, RSTART, 4) != "/../") {
                before = substr(path, 1, RSTART - 1)
                path = before "/" substr(path, RSTART + RLENGTH)
            }
            return path
        }
        # A path is unknown where its front, down to the mock directory, is.
        function whole(word, from,    path) {
            path = straight((word ~ /^\//) ? word : (word ~ /^~\//) ? ENVIRON["HOME"] substr(word, 2) : from "/" word)
            if (path !~ /^[?]/ && substr("/" path, 1, under_mock(path)) ~ /[$`]/) path = "?" path
            return path
        }
        function wrote_in(word, from,    n, i, dirs, path) {
            n = split(from, dirs, OR)
            for (i = 1; i <= n; i++) {
                path = whole(word, dirs[i])
                if (!under_mock(path)) continue
                # A whole directory of the mock directory is a path under it.
                if (path ~ ("/" mock "/[^/]+$") && is_there(path)) path = path "/"
                if (!(path in given)) { given[path] = 1; written[++w] = path; if (stays) unindexed[path] = 1 }
                else if (!stays) delete unindexed[path]
            }
        }
        function wrote(word,    n, i, item, items, name, at, size) {
            if (word == "") return
            for (name in loops) if (match(word, "[$]([{]" name "[}]|" name "([^A-Za-z0-9_]|$)|[{]" name "[^A-Za-z0-9_}])")) {
                # An item stands in the word where the variable does; under a path of its own it is no path from here.
                at = RSTART; size = (substr(word, at + 1, 1) == "{") ? index(substr(word, at), "}") : length(name) + 1
                if (substr(word, 1, at - 1) ~ /^[\/~$`]/) continue
                n = split(loops[name], items, "\n")
                for (i = 1; i <= n; i++) { split(items[i], item, "\t"); wrote_in(substr(word, 1, at - 1) item[1] substr(word, at + size), item[2]) }
            }
            # A word that begins with what only the shell can tell is no path from here unless it says so.
            if (named || word !~ /^[$`]/ || under_mock(word)) wrote_in(word, dir)
        }
        # The first path under the mock directory inside a text, cut where a quote or a bracket ends it.
        function buried(text) {
            return match(text, "[^ \"\047()`;&|<>=:,{}]*" mock "/[^ \"\047()`;&|<>,]*") ? substr(text, RSTART, RLENGTH) : ""
        }
        # Named, written or not: the first such path of the command is judged whatever the command does with it. A word of several, a script for one, names the first of them. The path the plain search found is placed where the word that holds it names it, and is left to the end where no word does.
        # Every path a text names, beside the first: what is asked where the first is only read. The directory is the one its step runs in.
        function add_each(text) {
            while (match(text, "[^ \"\047()`;&|<>=:,{}]*" mock "/[^ \"\047()`;&|<>,]*")) { rest[++left] = substr(text, RSTART, RLENGTH); rest_from[left] = dir; text = substr(text, RSTART + RLENGTH) }
        }
        # Which of the paths of the plain search a word holds, each taken once.
        function hold(spelling,    i, at) {
            for (i = 1; i <= mentions; i++) if (!(i in held) && (at = index(spelling, finds[i]))) { held[i] = 1; spelling = substr(spelling, at + length(finds[i])) }
        }
        # `unjudged` is 2 for a path that is only read, which is named all the same.
        function names(word, spelling, unjudged,    parts, n, i, hit) {
            if (!named) return
            if (unjudged != 1) others = others "\n" word
            if (!again) hold(spelling)
            if (!unjudged) add_each(word)
            hit = found != "" && !placed && index(spelling, found)
            if (hit) from_dir = dir
            if (unjudged == 1) { if (hit) placed = 1; return }
            if (word ~ / / && word !~ /^[~\/]/ && !((whole(word, first_of(dir))) in given)) {
                n = split(word, parts, " ")
                for (i = 1; i <= n && !under_mock(parts[i]); i++) { }
                word = (i > n) ? buried(word) : parts[i]
                if (!index(word, found)) hit = 0
            }
            if (!under_mock(word)) word = buried(word)
            if (!under_mock(word)) return
            if (hit) placed = 1
            if (first == "") { first = word; first_from = dir; first_read = (unjudged == 2) }
        }
        # Whether the letters of an option hold `letter`, before one that takes the rest of the word for its value.
        function has_letter(arg, letter, takes,    i, c) {
            if (arg !~ /^-[^-]/) return 0
            for (i = 2; i <= length(arg); i++) {
                c = substr(arg, i, 1)
                if (c == letter) return 1
                if (index(takes, c)) return 0
            }
            return 0
        }
        # Whether the program at `at` edits the files it is given in place.
        function edits(at,    v, j) {
            v = words[at]; sub(/^.*\//, "", v)
            if (v !~ /^(g?sed|perl|g?awk)$/) return 0
            for (j = at + 1; j <= count; j++) {
                if (v ~ /sed$/ && (has_letter(words[j], "i", "efl") || words[j] ~ /^--in-place/)) return 1
                if (v == "perl" && has_letter(words[j], "i", "mMeEIFxCDV")) return 1
                if (v ~ /awk$/ && (words[j] ~ /^-iinplace/ || (words[j] ~ /^(-i|--include)$/ && words[j + 1] ~ /^inplace/))) return 1
            }
            return 0
        }
        # Whether the program at `at`, handed paths by another, writes them.
        function writes_what_it_is_handed(at) {
            return words[at] ~ /^(.*\/)?(tee|sponge|mv|rm|cp|install|touch|truncate|unlink|shred)$/ || edits(at)
        }
        # Whether the program only prints what is in the files it is given, and names none of them in what it prints: a path it is given is read and no more. An option or a script that is not known here is no such reading, nor is a word that may be several files where several are named.
        function only_reads(    v, j, files, script) {
            v = words[1]; sub(/^(\/usr)?\/bin\//, "", v)
            if (ENVIRON["__OTHERS"] || v !~ /^(cat|nl|head|tail|g?sed)$/) return 0
            files = 0; script = ""
            for (j = 2; j <= count; j++) {
                if (words[j] ~ /^[<>]/) continue
                if (v ~ /sed$/) {
                    if (words[j] ~ /^-[nErsu]+$/ || words[j] == "--quiet" || words[j] == "--silent") continue
                    if (words[j] ~ /^-/) return 0
                    if (script == "") { script = words[j]; if (!only_prints(script)) return 0; continue }
                }
                else if (v ~ /^(head|tail)$/ && words[j] ~ /^-[nc]$/) { j++; continue }
                else if (words[j] ~ /^-[A-Za-z0-9]+$/) { if (words[j] ~ /[vfF]/ && v ~ /^(head|tail)$/) return 0; continue }
                else if (words[j] ~ /^-./) return 0
                if (v !~ /^(cat|nl)$/ && words[j] ~ /[*?\[{$`]/) return 0
                files++
            }
            return v ~ /^(cat|nl)$/ || files == 1
        }
        # Whether a script of `sed` is made of addresses and the commands that print, drop, number or end, and has none that writes or runs.
        function only_prints(script,    parts, n, i) {
            # A variable and the last line are spelled alike, and at the front it is more often the variable.
            if (script ~ /^[$][A-Za-z_{(]/) return 0
            n = split(script, parts, ";")
            for (i = 1; i <= n; i++) if (parts[i] !~ /^[ ]*([0-9]+|[$]|\/[^\/\\]*\/)?([ ]*,[ ]*([+~]?[0-9]+|[$]|\/[^\/\\]*\/))?[ ]*[pdq=]?[ ]*$/) return 0
            return 1
        }
        # The program `xargs` runs, past its own options.
        function run_by_xargs(    j) {
            for (j = 2; j <= count && words[j] ~ /^-/; j++) if (words[j] ~ /^-[nPILdsaE]$/) j++
            return j
        }
        # A program that writes each path it is given. `valued` matches its options that take the next word.
        function wrote_each(at, valued,    j, rest) {
            for (j = at; j <= count; j++) {
                if (!rest && words[j] == "--") rest = 1
                else if (!rest && words[j] ~ valued) j++
                else if (rest || words[j] !~ /^-/) wrote(words[j])
            }
        }
        # A program that takes sources and then the place it writes, which `-t` may name instead.
        function wrote_last(at, valued, named_first,    j, ends, last) {
            for (j = at; j <= count; j++) {
                if (named_first && words[j] ~ /^(-[A-Za-z]*t|--target-directory)$/) { wrote(words[j + 1]); return }
                else if (named_first && words[j] ~ /^--target-directory=/) { wrote(substr(words[j], 20)); return }
                else if (words[j] ~ valued) j++
                else if (words[j] !~ /^-/) { ends++; last = words[j] }
            }
            # A path on another machine is none here.
            if (ends > 1 && last !~ /^[^\/]+:/) wrote(last)
        }
        # What git takes from another commit is written. What it puts back from the index or from HEAD is what the round already holds, and passes as the removal of a stray file does.
        function wrote_from_commit(at,    j, verb, from, paths, n, i, staged, worktree) {
            verb = words[at]; from = ""; n = 0
            for (j = at + 1; j <= count; j++) {
                if (words[j] == "--") { if (verb == "checkout" && n) { from = paths[1]; n = 0 } for (j++; j <= count; j++) paths[++n] = words[j] }
                else if (verb == "checkout" && words[j] ~ /^(-b|-B|--orphan)$/) return
                # A side of a conflict is taken from the index, and no commit can be named beside it.
                else if (verb == "checkout" && words[j] ~ /^--(ours|theirs)$/) return
                else if (verb == "restore" && words[j] ~ /^(-s|--source)$/) from = words[++j]
                else if (verb == "restore" && words[j] ~ /^--source=/) from = substr(words[j], 10)
                else if (verb == "restore" && words[j] ~ /^-s./) from = substr(words[j], 3)
                else if (words[j] ~ /^(-S|--staged)$/) staged = 1
                else if (words[j] ~ /^(-W|--worktree)$/) worktree = 1
                else if (words[j] !~ /^-/) paths[++n] = words[j]
            }
            i = 1
            # Without `--` the first of several is a commit unless it is a file that is there.
            if (verb == "checkout" && from == "" && n > 1 && !under_mock(paths[1]) && !is_there(whole(paths[1], first_of(dir)), "-e")) from = paths[i++]
            if (from ~ /^(HEAD|@)?$/ || (staged && !worktree)) return
            for (; i <= n; i++) wrote(paths[i])
        }
        # A copy or a move into a directory writes the file that lands there, and not the directory.
        function lands(to, sources, n, many,    k, dirs, path, i, name) {
            k = split(dir, dirs, OR)
            for (; k; k--) {
                path = whole(to, dirs[k])
                if (!under_mock(path)) continue
                if (!many && to !~ /\/$/ && !is_there(path)) { wrote_in(to, dirs[k]); continue }
                for (i = 1; i <= n; i++) {
                    name = sources[i]; sub(/\/+$/, "", name); sub(/^.*\//, "", name)
                    # Only a topic is known by its name to be no part of a round already held; for the rest the directory is judged too, and for a name that only the shell can tell in full.
                    # A source that ends in a slash may be copied by what is in it.
                    if (name !~ /_topic[.]/ || name ~ /[$`{}*?\[]/ || sources[i] ~ /\/$/) wrote_in(to, dirs[k]); else shown[path] = 1
                    if (name !~ /^[.]*$/) wrote_in(to "/" name, dirs[k])
                }
            }
        }
        # Whether a path is there, asked of a shell. One that does not run has said nothing.
        function is_there(path, how,    said) {
            if (path ~ /^[?]/) return 0
            gsub(/\047/, "\047\\\047\047", path); said = system("[ " (how ? how : "-d") " \047" path "\047 ]")
            if (said != 0 && said != 1) { broken = 1; exit 3 }
            return said == 0
        }
        function flush(    v, from, j, arg, last, target, in_place, script, skip, sources, writer, list, program, taken, ends, many, over, reads) {
            if (!said) return
            for (j = 1; j <= said; j++) if (says[j] == ">") wrote(say[j])
            v = words[1]; sub(/^.*\//, "", v); from = 2; writer = 0; last = 0; stays = 0; over = 0; target = ""; script = 0; taken = 0; split("", sources)
            if (v == "git") {
                while (from <= count && words[from] ~ /^-/) { if (words[from] ~ /^(-C|-c|--git-dir|--work-tree|--namespace|--config-env|--super-prefix|--attr-source)$/) from++; from++ }
                if (words[from] ~ /^(mv|rm|commit)$/) {
                    v = words[from++]
                    if (v == "rm") for (j = from; j <= count && words[j] != "--"; j++) {
                        # The last of the two is the one git takes, cut short or not.
                        if (length(words[j]) > 2 && index("--cached", words[j]) == 1) stays = 1
                        else if (words[j] ~ /^--no-c/) stays = 0
                    }
                }
                else if (words[from] ~ /^(checkout|restore)$/) wrote_from_commit(from)
            }
            if (v == "xargs") {
                program = run_by_xargs()
                for (j = named ? 2 : program; j <= (named ? count : program); j++) if (writes_what_it_is_handed(j)) { for (j = 1; j <= handed; j++) wrote(hands[j]); break }
            }
            if (v == "find") for (j = 2; j <= count; j++) if (words[j] == "-delete" || (words[j] ~ /^-(exec|execdir|ok|okdir)$/ && writes_what_it_is_handed(j + 1))) {
                for (j = 2; words[j] ~ /^-[HLP]$/; j++) { }
                if (j > count || words[j] ~ /^[-(!]/) wrote(".")
                for (; j <= count && words[j] !~ /^[-(!]/; j++) wrote(words[j])
                break
            }
            if (v == "for") {
                list = ""; delete loops[words[2]]
                for (j = 2; j <= count; j++) if (may_be_under(words[j])) {
                    if (named && under_mock(words[j])) wrote(words[j])
                    else if (j > 3) list = list (list == "" ? "" : "\n") words[j] "\t" dir
                }
                if (list != "" && words[2] ~ /^[A-Za-z_][A-Za-z0-9_]*$/) loops[words[2]] = list
            }
            if (v ~ /^(tee|sponge|rm)$/) writer = 1
            if (v ~ /^(touch|truncate|unlink|shred)$/) wrote_each(from, "^(-[A-Za-z]*[rtdsn]|--(reference|date|time|size|iterations))$")
            if (v == "ln") wrote_last(from, "^(-S|--suffix)$", 1)
            if (v == "rsync") {
                for (j = from; j <= count; j++) if (words[j] == "--remove-source-files") { wrote_each(from, "^$"); break }
                wrote_last(from, "^(-[A-Za-z0-9]*[efTMB]|--(rsh|filter|exclude|include|exclude-from|include-from|files-from|temp-dir|backup-dir|suffix|partial-dir|compare-dest|copy-dest|link-dest|log-file|chmod|chown))$", 0)
            }
            reads = only_reads()
            in_place = edits(1)
            if (in_place) {
                script = 1
                for (j = from; j <= count; j++) if (takes_script(v, words[j]) || words[j] ~ /^--(expression|file)=/) script = 0
            }
            skip = 0
            for (j = from; j <= count; j++) {
                arg = words[j]
                if (skip) { skip = 0; continue }
                if (v ~ /^(cp|install|mv)$/) {
                    if (arg ~ /^-[A-Za-z]*t$/ || arg == "--target-directory") { target = words[++j]; continue }
                    if (arg ~ /^--target-directory=/) { target = substr(arg, 20); continue }
                    if (arg ~ /^-[A-Za-su-z]*t./) { sub(/^-[A-Za-su-z]*t/, "", arg); target = arg; continue }
                    # The target is written as itself, a directory by what is in the source.
                    if (has_letter(arg, "T", "tSmog") || arg ~ /^--no-t/) over = 1
                    # The value of an option is neither end of the copy.
                    if (arg ~ /^(-[A-Za-z]*S|--suffix)$/) { j++; continue }
                    if (v == "install" && arg ~ /^(-[A-Za-z]*[mog]|--mode|--owner|--group)$/) { j++; continue }
                    # A move takes its source away, so both ends are written; a copy only reads it.
                    if (arg !~ /^-/) { if (last && v != "mv") sources[last] = 1; last = j; ends[++taken] = arg }
                }
                else if (v == "dd") { if (arg ~ /^of=/) wrote(substr(arg, 4)) }
                else if (in_place) {
                    if (takes_script(v, arg) || (v ~ /awk$/ && arg ~ /^(-[ivF]|--include)$/)) skip = 1
                    else if (arg ~ /^-/ || arg == "") continue
                    else if (script) script = 0
                    else wrote(arg)
                }
                else if (writer && arg !~ /^-/) wrote(arg)
                # The rounds are in the mock directory itself, and are never removed.
                if (v == "rm" && arg !~ /^-/ && may_be_mock(arg)) wrote(arg "/design_rounds/")
            }
            if (target != "" && last && v != "mv") sources[last] = 1
            many = (target != "" || taken > 2)
            if (target == "" && taken) target = ends[taken--]
            if (v == "mv") for (j = 1; j <= taken; j++) wrote(ends[j])
            if (target != "") { if (taken && !over) lands(target, ends, taken, many); else wrote(target) }
            if (!again) fed = 0
            for (j = 1; j <= count; j++) feeding[++fed] = words[j]
            for (j = 1; j <= said; j++) {
                arg = say[j]; sub(/^[A-Za-z_-]+=/, "", arg)
                # A message is no path, whatever it names, and a path that is only read is not judged for standing beside a writer. A word of several is no such path: it may be a text the reader took wrong.
                names(arg, spelt[j], ((says[j] in sources) || v == "commit" || stays) ? 1 : (reads && says[j] != ">" && arg !~ / /) ? 2 : 0)
            }
            count = 0; said = 0; stays = 0; split("", words)
        }
        # Whether the word after an option is a script or the file of one. `-E` is a script to perl and a syntax to sed.
        function takes_script(v, arg) { return arg ~ /^(-[A-Za-z0-9]*[ef]|--expression|--file)$/ || (v == "perl" && arg ~ /^-[A-Za-z0-9]*E$/) }
        # Each place of a path the text names, where it is not written as well.
        function print_from(word, from, mark,    n, i, dirs, path) {
            n = split(from, dirs, OR)
            for (i = 1; i <= n; i++) {
                path = whole(word, dirs[i])
                # One that may be written is asked of though the same path was read before it.
                if (path in shown || (path in given && mark != "+") || (path in asked)) continue
                if (mark == "+") asked[path] = 1; else given[path] = 1
                print ((path ~ /^[?]/ && mark == "~") ? "" : mark) path
            }
        }
        # What is taken off the index and named again by another step, whatever stands between, may be written there. It is known by its round or its directory, since a step may name it from inside the place that holds it.
        function named_again(path,    parts) {
            sub("^.*/" mock "/", "", path); split(path, parts, "/")
            return index(others, parts[2] != "" ? parts[2] : parts[1])
        }
        BEGIN { OR = "\034"; mock = ENVIRON["__MOCK"]; named = ENVIRON["__NAMED"]; mentions = split(ENVIRON["__FOUND"], finds, "\n"); found = finds[1]; from_dir = ENVIRON["__FROM"]; sub(/^-+/, "", found) }
        # A step printed again for another value of a variable is handed what the first was, and hands on what both print.
        $1 == "P" { flush(); handed = fed; for (j = 1; j <= fed; j++) hands[j] = feeding[j]; again = 0; goes_with = 1; next }
        $1 == "O" { flush(); again = 1; goes_with = 1; next }
        $1 == "D" { flush(); if (!goes_with) { again = 0; handed = 0 } goes_with = 0; dir = $2 }
        $1 == "C" { dir = $2 }
        $1 == "A" { sub(/^[A-Za-z0-9_]+=/, "", $2); names($2, $3, 0) }
        $1 == "N" { names($2, $3, 0) }
        $1 == "H" { flush(); dir = $2; names($4, $4, $3) }
        # What a command says, in its order: the number of the word, or the sign of the redirect that takes it.
        $1 == "W" { words[++count] = $2; say[++said] = $2; says[said] = count; spelt[said] = $3 }
        $1 == "R" { say[++said] = $3; says[said] = $2; spelt[said] = $4 }
        END {
            if (broken) exit 3
            flush()
            if (found != "" && !placed && under_mock(found)) print_from(found, from_dir)
            if (first != "") print_from(first, first_from, first_read ? "~" : "")
            if (first_read) {
                for (j = 1; j <= left; j++) print_from(rest[j], rest_from[j], "+")
                for (j = 1; j <= mentions; j++) if (!(j in held) && under_mock(finds[j])) print_from(finds[j], ENVIRON["__FROM"], "+")
            }
            # A pattern over the rounds is marked as written, since one only named is read.
            for (j = 1; j <= w; j++) print ((written[j] in unindexed && !named_again(written[j])) ? "=" : "") (written[j] ~ ("/" mock "/design_rounds/[^/]*[*?[][^/]*$") ? "!" : "") written[j]
        }'
    _read_through $?
}
"##;
