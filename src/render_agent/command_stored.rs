//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shell that tells a here-document a command stores from one it runs.
//!
//! `cat > notes <<'EOF'` puts text in a file and does nothing with it, so a path the text names is
//! no path the command writes. `_without_stored_text` prints `$COMMAND` with its here-documents
//! empty where that is all the command does with them, and fails otherwise.
//!
//! It is all a command does only where nothing in it can run the text or take a word from it, so
//! what it may hold is listed rather than what it may not: every program is one of a few that run no
//! file they are given, nothing is substituted, and each here-document is read to its end and
//! expands to nothing that runs. A command that does more is judged with the text in it, as is one
//! the reader does not follow.

/// The fragment. It needs [`super::command_steps::COMMAND_STEPS`] and `$COMMAND`.
pub(super) const COMMAND_STORED: &str = r##"# The command with its here-documents empty, where it stores them and can do nothing else with them.
_without_stored_text() {
    case "$COMMAND" in *"<<"*) ;; *) return 1 ;; esac
    _command_steps "$COMMAND" | awk -F '\t' '
        function is_storing(program) { return program ~ /^(cat|tee|cd|pushd|popd|pwd|mkdir|chmod|ls|echo|true|:|exit|wc|head|tail|rm|cp|mv|touch)$/ }
        # A file by the name of one of them may be run in its place.
        function stands_in(path) { sub(/^.*\//, "", path); return is_storing(path) }
        $1 == "D" { at = 0; places = 0 }
        $1 == "W" {
            at++
            if (at == 1) { if (!is_storing($2)) other = 1; places = ($2 ~ /^(tee|cp|mv)$/) }
            else if ((places || $2 ~ /\//) && stands_in($2)) other = 1
        }
        $1 == "R" && stands_in($3) { other = 1 }
        $1 == "S" { other = 1 }
        $1 == "H" { texts++; if (!$5) other = 1 }
        $1 == "T" { rest = substr($0, 3) }
        END {
            if (!texts || other) exit 1
            gsub(/\034/, "\n", rest); printf "%s", rest
        }'
}
"##;
