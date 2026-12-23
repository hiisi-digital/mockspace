//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that knows a command which only stores a text.
//!
//! `cat > /tmp/notes.md <<'EOF'` puts text in a file and does nothing with it, so a path the text
//! names is no path the command writes. The reader of commands ([`super::command_steps`]) cannot say
//! so: it guesses at what it does not follow, and a guess may add a path to judge and never take one
//! away. This does not use it. It holds the whole command against a form with nothing in it to guess,
//! and one sign outside the form leaves the command to the reader.
//!
//! In the form no program runs a file it is given, no word stands for another, and every file and
//! directory written is named whole and is found, on the disk, to lie outside the mock directory. The
//! guide gives the form in full, and what is not seen: a link under the mock directory that leads out
//! of it, and what the shell or the disk put behind the name of a program before the call.

/// The fragment. It needs `$COMMAND`.
pub(super) const COMMAND_STORED: &str = r##"# Whether the command only stores the text of its here-documents, in files outside the mock directory, and is written in the one plain form in which that can be told. A sign the form does not hold ends the reading.
_only_stores_text() {
    local mock="$1" written path kind dir
    case "$COMMAND" in *"<<"*) ;; *) return 1 ;; esac
    written=$(printf '%s\n' "$COMMAND" | __MOCK="$mock" LC_ALL=C awk '
        function no() { bad = 1; exit 1 }
        function known(program) { return program ~ /^(cat|tee|mkdir|chmod|ls|wc|echo)$/ }
        # A whole path that names a place outside the mock directory. What /proc and /dev name depends on who asks.
        function outside(path) {
            return path ~ /^\// && path !~ /^[\/.]*\/(proc|dev)(\/|$)/ && !index(path "/", "/../") && !index(tolower(path) "/", "/" mock "/")
        }
        function file(path,    name) {
            if (path == "/dev/null") return
            name = path; sub(/^.*\//, "", name)
            if (!outside(path) || name == "" || known(tolower(name))) no()
            out = out "file " path "\n"
        }
        # Takes one word off the line. It ends at a blank, a sign that parts commands, or the end.
        function word(    text) {
            quoted = 1
            if (match(line, /^\047[A-Za-z0-9_.\/:@%+,= -]*\047/) || match(line, /^"[A-Za-z0-9_.\/:@%+,= -]*"/)) text = substr(line, 2, RLENGTH - 2)
            else if (match(line, /^[A-Za-z0-9_.\/:@%+,=-]+/)) { quoted = 0; text = substr(line, 1, RLENGTH) }
            else no()
            line = substr(line, RLENGTH + 1)
            # Some awks take a backslash into the signs above.
            if (index(text, "\\")) no()
            if (line !~ /^([ \t;&|<>]|$)/) no()
            # A number before a redirect is a descriptor.
            if (!quoted && text ~ /^[0-9]+$/ && line ~ /^[<>]/) no()
            return text
        }
        function mark_of() {
            line = substr(line, 3); sub(/^[ \t]+/, "", line)
            mark = word(); plain = !quoted
            if (mark !~ /^[A-Za-z_][A-Za-z0-9_]*$/) no()
        }
        function argument(text) {
            if (program == "tee") { if (text ~ /^-/) { if (text != "-a") no() } else file(text) }
            else if (program == "mkdir" || program == "chmod") {
                if (text ~ /^-/) return
                if (program == "chmod" && !moded) { moded = 1; if (text !~ /^[0-7ugoa+rwxXst=,-]+$/) no(); return }
                if (!outside(text)) no()
                out = out "place " text "\n"
            }
        }
        BEGIN { mock = tolower(ENVIRON["__MOCK"]); if (mock !~ /^[a-z0-9_.\/-]*[a-z0-9_-]$/) no() }
        inside {
            if ($0 == mark) inside = 0
            else if (plain && $0 ~ /[$`\\]/) no()
            next
        }
        {
            line = $0; program = ""; joined = 0; waits = 0
            for (;;) {
                sub(/^[ \t]+/, "", line)
                if (line == "") break
                if (match(line, /^(&&|;|[|])/)) {
                    if (program == "") no()
                    joined = (substr(line, 1, 1) != ";"); program = ""; line = substr(line, RLENGTH + 1)
                }
                else if (program == "") { program = word(); if (quoted || !known(program)) no(); joined = 0; moded = 0 }
                else if (line ~ /^<</) { if (waits) no(); waits = 1; texts++; mark_of() }
                else if (match(line, /^>>?[ \t]*/)) { line = substr(line, RLENGTH + 1); file(word()) }
                else argument(word())
            }
            # A line that ends in an operator goes on in the next.
            if (joined) no()
            inside = waits
        }
        END {
            if (bad || inside || !texts) exit 1
            printf "%s", out
        }') || return 1
    mock=$(printf '%s' "$mock" | tr 'A-Z' 'a-z')
    [ -n "$mock" ] || return 1
    # The names are plain and the places may not be: a link leads elsewhere, a file may have a second name, and one that can be run may be a program of the form. What cannot be told is not in the form.
    while IFS= read -r path; do
        [ -n "$path" ] || continue
        kind=${path%% *}; path=${path#* }
        if [ "$kind" = file ]; then
            if [ -L "$path" ] || [ -e "$path" ]; then
                [ ! -L "$path" ] && [ -f "$path" ] && [ ! -x "$path" ] && [ -n "$(find "$path" -prune -links 1 2>/dev/null)" ] || return 1
            fi
            path=${path%/*}; [ -n "$path" ] || path=/
        fi
        while [ ! -d "$path" ]; do
            [ ! -L "$path" ] || return 1
            path=${path%/*}; [ -n "$path" ] || path=/
        done
        dir=$(cd "$path" 2>/dev/null && pwd -P) || return 1
        dir=$(printf '%s/' "$dir" | tr 'A-Z' 'a-z')
        [ -n "$dir" ] || return 1
        case "$dir" in /proc/* | /dev/* | *"/$mock/"*) return 1 ;; esac
    done <<< "$written"
    return 0
}
"##;
