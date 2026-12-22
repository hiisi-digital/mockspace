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
pub(super) const COMMAND_MESSAGE: &str = r##"# The steps of the command that author a message, a line `V<tab><dirs><tab><1 where git names the directory itself>` for each `git` that does, and a line `F<tab><dirs><tab><file>` for each file a step takes its message from.
_message_steps() {
    [ -n "$COMMAND" ] || return 0
    _command_steps "$COMMAND" | awk -F '\t' '
        # The value of the option `letter` where `arg` ends its letters with it or goes on into the value; `takes` are the options whose value is the rest.
        function reads_file(arg, takes,    i, c) {
            value = ""
            if (arg ~ /^--(file|body-file)=/) { value = arg; sub(/^[^=]*=/, "", value); return 1 }
            if (arg ~ /^--(file|body-file)$/) return 2
            if (arg !~ /^-[^-]/) return 0
            for (i = 2; i <= length(arg); i++) {
                c = substr(arg, i, 1)
                if (c == "F") { value = substr(arg, i + 1); return value == "" ? 2 : 1 }
                if (index(takes, c)) return 0
            }
            return 0
        }
        function flush(    v, at, verb, takes, j, how) {
            if (!count) return
            v = words[1]; sub(/^.*\//, "", v); takes = ""
            if (v == "git") {
                for (at = 2; at <= count && words[at] ~ /^-/; at++) if (words[at] ~ /^(-C|-c|--git-dir|--work-tree)$/) at++
                verb = words[at++]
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
                else { count = 0; return }
            }
            else if (v ~ /^(gh|glab)$/) { at = 2; takes = "aBbHlmpRrTt" }
            else { count = 0; return }
            for (j = at; j <= count && words[j] != "--"; j++) {
                how = reads_file(words[j], takes)
                if (how == 2) value = words[++j]
                if (how && value != "" && value != "-") print "F\t" dir "\t" value
            }
            count = 0
        }
        $1 == "D" { flush(); dir = $2; own = "" }
        $1 == "C" { dir = $2; own = 1 }
        $1 == "W" { words[++count] = $2 }
        END { flush() }'
}
"##;
