//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the reader of a command holds of its variables: the values each may have, how a branch and
//! a list leave them, and how a word that reads one is written out for each.
//!
//! A part of the `awk` text in [`super::command_steps`], whose names it uses: `OR` parts the values
//! of a variable, `RAW` stands for one only the shell has, and `MARK` and `SPLIT` stand round the
//! name of a variable in a word that reads it, in quotes and out of them.

/// The functions, as a literal the reader's text is put together with.
macro_rules! command_values {
    () => {
        r##"        # A variable holds each value it may have, the likeliest first, and RAW where only the shell has it. It is kept over branches and lists the way the directory is.
        function value_of(name) { return (name in vars) ? vars[name] : RAW }
        # `latest` is what was set last in the text, on any way the shell goes on from.
        function set_var(name, value) {
            if (name == "CDPATH") set_var(LIST, value)
            if (value != RAW) latest[name] = last_of(value)
            if (joined || piped) unsure[blocks, name] = union(unsure[blocks, name], value_of(name))
            vars[name] = value
        }
        function last_of(from) { sub("^.*" OR, "", from); return from }
        # Each value with a text put to its end. One only the shell has is the variable with it, so what is added to it is read.
        function each_with(from, name, end,    parts, n, i, all) {
            n = split(from, parts, OR); all = ""
            for (i = 1; i <= n; i++) all = union(all, (parts[i] == RAW ? "$" name : parts[i]) end)
            return all
        }
        # `at_word` is the place of the word in its command. A command run through again adds to what the variable was before it.
        function assign(text, again, at_word,    at, name, value) {
            at = index(text, "="); name = substr(text, 1, at - 1); value = substr(text, at + 1)
            if (name ~ /[+]$/) { sub(/[+]$/, "", name); if (!again) grown[at_word] = value_of(name); value = each_with(grown[at_word], name, value) }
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
        # The word with one value of each variable in it, by the nth of the ways to choose them. They are the values from before the command, which may set the variable it reads. One out of quotes is split as the shell splits it.
        function put_words(word, spelling, n,    parts, held, name, i, value, values, splits, total) {
            splits = index(word, SPLIT); i = n
            for (name in pick) {
                split(had[name], values, OR)
                held = pick[name]
                if (n < WAYS) { value = values[i % held + 1]; i = int(i / held) }
                else if (n < WAYS + crossed) value = values[int((n - WAYS) / every[held]) % held + 1]
                else if (n == WAYS + crossed && (name in had_latest)) value = had_latest[name]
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
        # A loop over one item is that item, unless it stands for more than one.
        function one_item(k) { return (count == k + 3 && words[k + 3] !~ /[`*?\[]/) ? words[k + 3] : RAW }
"##
    };
}
pub(super) use command_values;
