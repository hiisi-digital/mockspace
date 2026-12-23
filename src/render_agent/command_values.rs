//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the reader of a command holds of its variables: the values each may have, how a branch and
//! a list leave them, and how a word that reads one is written out for each.
//!
//! A part of the `awk` text in [`super::command_steps`], whose names it uses: `OR` parts the values
//! of a variable, `RAW` stands for one only the shell has, `HERE` for the directory it stands in when
//! the variable is read, and `MARK` and `SPLIT` stand round the name of a variable in a word that
//! reads it, in quotes and out of them.

/// The functions, as a literal the reader's text is put together with.
macro_rules! command_values {
    () => {
        r##"        # A variable holds each value it may have, the likeliest first, and RAW where only the shell has it. It is kept over branches and lists the way the directory is.
        function value_of(name) { return (name in vars) ? read_now(vars[name]) : RAW }
        # `PWD` is HERE until the command sets it, and again after each move. It is held with the blocks, the frames and the lists as any other is.
        function read_now(from,    parts, n, i, all, stands) {
            if (!index(from, HERE)) return from
            stands = stood_in(dir); if (stands == "") stands = RAW
            n = split(from, parts, OR); all = ""
            for (i = 1; i <= n; i++) all = union(all, parts[i] == HERE ? stands : parts[i])
            return all
        }
        # What only the shell can tell of `PWD` is most often where it stands.
        function may_be_here(name, value) { return (name == "PWD" && (value == RAW || value ~ /[$`]/)) ? union(value, HERE) : value }
        # `latest` is what was set last in the text, on any way the shell goes on from.
        function set_var(name, value,    was) {
            if (name == "CDPATH") set_var(LIST, value)
            value = may_be_here(name, value); was = (name in vars) ? vars[name] : RAW
            if (value != RAW) latest[name] = last_of(value)
            held_at(blocks, name, was, piped, joined || naming)
            vars[name] = value
        }
        # What a variable was where the list at `at` began, where the part of a pipeline did, and what it may still be: whatever follows where a part of a pipeline sets it, and unless the list succeeded where it is set after `&&` or `||`.
        function held_at(at, name, was, in_pipe, after) {
            if (!((at, name) in before)) before[at, name] = was
            if (!((at, name) in part)) part[at, name] = was
            if (in_pipe) apart[at, name] = union(apart[at, name], was)
            if (after) unsure[at, name] = union(unsure[at, name], was)
        }
        function forget(at, name) { delete before[at, name]; delete part[at, name]; delete apart[at, name]; delete unsure[at, name] }
        function new_part(    name) { for (name in vars) delete part[blocks, name] }
        # What ran in a shell of its own as a part of a pipeline has set nothing in this one, which only its end tells of the first.
        function part_done(first,    name) {
            for (name in vars) {
                if (first && (blocks, name) in part) apart[blocks, name] = union(apart[blocks, name], part[blocks, name])
                if ((blocks, name) in apart) vars[name] = union(vars[name], apart[blocks, name])
            }
            new_part()
        }
        function last_of(from) { sub("^.*" OR, "", from); return from }
        # One time through sets a variable to one value, and one it was set to on the way is none it may have.
        function join_value(name, value) {
            if (!(name in kept_of)) kept_of[name] = vars[name]
            vars[name] = union(kept_of[name], may_be_here(name, value))
        }
        # Each value with a text put to its end. One only the shell has is the variable with it, so what is added to it is read. A variable of several may have one more that the reader does not follow, set by a call of a function or by a turn of a loop, and keeps it.
        function each_with(from, name, end,    parts, n, i, all) {
            if (from == "") return end
            n = split(from, parts, OR); all = ""
            for (i = 1; i <= n; i++) all = union(all, (parts[i] == RAW ? "$" name : parts[i]) end)
            return (n > 1) ? union(all, RAW) : all
        }
        # Whether what is read now runs once for each turn of a loop. The reader goes through its body once.
        function in_loop(    b) { for (b = blocks; b; b--) if (b_kind[b] == "loop") return 1; return 0 }
        # A command run through again starts from what each variable was before it, and adds to what the same time through has set. `old_of` holds the first and `new_of` the second.
        function assign(text, spelling, again,    at, name, value, grows) {
            at = index(text, "="); name = substr(text, 1, at - 1); value = substr(text, at + 1)
            grows = in_loop() && (name ~ /[+]$/ || match(spelling, "[$][{]?" name "([^A-Za-z0-9_]|$)"))
            if (name ~ /[+]$/) { sub(/[+]$/, "", name); value = each_with((name in new_of) ? new_of[name] : (name in old_of) ? old_of[name] : value_of(name), name, value) }
            # One that is longer with each turn has a value for each.
            if (grows) value = union(value, RAW)
            if (!again && !(name in old_of)) old_of[name] = value_of(name)
            if (again) { join_value(name, value); if (name == "CDPATH") join_value(LIST, value) }
            else set_var(name, value)
            new_of[name] = value
        }
        function settle_vars(sure,    name) {
            for (name in vars) {
                if ((blocks, name) in apart) vars[name] = union(vars[name], apart[blocks, name])
                if (!sure && (blocks, name) in unsure) vars[name] = union(vars[name], unsure[blocks, name])
                forget(blocks, name)
            }
        }
        # A list in a shell of its own leaves the variables as they were where it began.
        function undo_list(    name) {
            for (name in vars) if ((blocks, name) in before) { vars[name] = before[blocks, name]; forget(blocks, name) }
        }
        # What was set last is as it was where a branch or a frame began, once that one leaves the shell or ends.
        function hold_latest(    name) { for (name in vars) if (name in latest) b_latest[blocks, name] = latest[name]; else delete b_latest[blocks, name] }
        function drop_latest(    name) { for (name in vars) if ((blocks, name) in b_latest) latest[name] = b_latest[blocks, name]; else delete latest[name] }
        function hold_vars(    name) { for (name in vars) { b_vars[blocks, name] = vars[name]; delete b_after[blocks, name]; forget(blocks, name) } }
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
                if (value == RAW) value = "$" (index(name, PLACED) ? "PWD" : name)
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
