//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that reads which steps of a command author a message, and from which files.
//!
//! A pattern over the text finds `git commit` where nothing but one option stands between the two
//! words, and a message file where `-F` stands alone. The steps have the program, its verb and each
//! option, so the message check asks them beside its patterns.

/// The fragment. It needs [`super::command_steps::COMMAND_STEPS`] and `$COMMAND`.
pub(super) const COMMAND_MESSAGE: &str = r##"# The steps of the command that author a message, a line `V<tab><dirs><tab><1 where git names the directory itself>` for each `git` that does, and a line `F<tab><dirs><tab><file>` for each file a step takes its message from. A step that makes a repository of its own is a line `I`, and one that adds a worktree a line `T`.
_message_steps() {
    [ -n "$COMMAND" ] || return 0
    _command_steps "$COMMAND" | awk -F '\t' '
        # Whether an option gives the file of the message: 1 where `value` is it, 2 where the next word is. `takes` are the letters whose value is the rest of the word.
        function reads_file(arg, takes,    i, c) {
            value = ""
            # git takes a long option cut short, down to where no other begins the same.
            if (arg ~ /^--(fil|file|body-file|notes-file|input)=/) { value = arg; sub(/^[^=]*=/, "", value); return 1 }
            if (arg ~ /^--(fil|file|body-file|notes-file|input)$/) return 2
            if (arg !~ /^-[^-]/) return 0
            for (i = 2; i <= length(arg); i++) {
                c = substr(arg, i, 1)
                if (c == "F") { value = substr(arg, i + 1); return value == "" ? 2 : 1 }
                if (index(takes, c)) return 0
            }
            return 0
        }
        function flush(    v, at, verb, takes, j, how) {
            if (!count) { fed_by = ""; return }
            v = words[1]; sub(/^.*\//, "", v); takes = ""
            if (v == "git") {
                for (at = 2; at <= count && words[at] ~ /^-/; at++) if (words[at] ~ /^(-C|-c|--git-dir|--work-tree|--namespace|--config-env|--super-prefix|--attr-source)$/) at++
                verb = words[at++]
                if (verb ~ /^(init|clone)$/) print "I"
                if (verb == "worktree" && words[at] == "add") print "T"
                # Merge control authors no message.
                if (verb ~ /^(commit|commit-tree|tag|notes|merge|revert|cherry-pick|am)$/ \
                    && !(verb ~ /^(merge|revert|cherry-pick|am)$/ && words[at] ~ /^--(abort|quit)$/) \
                    && !(verb ~ /^(revert|cherry-pick|am)$/ && words[at] == "--skip") \
                    && !(verb == "am" && words[at] ~ /^--show-current-patch/)) print "V\t" dir "\t" own
                if (verb == "commit") takes = "mCctSu"
                else if (verb == "tag") takes = "mun"
                else if (verb == "notes") takes = "mCc"
                else if (verb == "merge") takes = "msXS"
                else if (verb == "commit-tree") takes = "pmS"
                else { count = 0; fed_by = ""; return }
            }
            else if (v == "cargo") { if (words[2] ~ /^(init|new)$/) print "I"; count = 0; fed_by = ""; return }
            else if (v ~ /^(gh|glab)$/) {
                for (j = 2; j < count; j++) if (words[j] == "repo" && words[j + 1] == "clone") print "I"
                at = 2; takes = "aBbHlmpRrTt"
            }
            else { count = 0; fed_by = ""; return }
            for (j = at; j <= count && words[j] != "--"; j++) {
                how = reads_file(words[j], takes)
                if (how == 2) value = words[++j]
                # A field of a forge call is read from the file after its `@`.
                if (how && v != "git") sub(/^[^=]*=@/, "", value)
                if (how && value == "-") value = fed_by
                if (how && value != "") print "F\t" dir "\t" value
            }
            count = 0; fed_by = ""
        }
        $1 == "D" { flush(); dir = $2; own = "" }
        $1 == "C" { dir = $2; own = 1 }
        $1 == "W" { words[++count] = $2 }
        $1 == "R" && $2 == "<" { fed_by = $3 }
        END { flush() }'
    _read_through $?
}
"##;
