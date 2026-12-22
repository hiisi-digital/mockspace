# Src changelist: what a command writes, and where

**Date:** 2026-12-22
**Doc changelist:** `202612221748-ounx_changelist.doc.lock.md`
**Topics:** `202612221748-ounx_topic.what-a-command-writes-and-where.md`

The tests come first and are seen failing on the reader as it stands; then the reader changes and the tests pass.

## CHANGE: `src/render_agent/command_moves_tests.rs`, new

- Each place a `cd` may not have moved the shell, with the two trees in different phases both ways round: a write after it is refused where either tree refuses it.
- Each place where it has moved, or where the shell is gone if it has not: one directory, and no refusal by the other.

## CHANGE: `src/render_agent/command_writers_tests.rs`, new

- Each writer the guard did not see, and beside each the same program reading, which passes.
- What git puts back passes and what it takes from another commit is judged.
- A copy into a directory is judged by what lands there, and a topic of an archived round is copied out by each spelling.

## CHANGE: `src/render_agent/command_hooks_tests.rs`, new, and `src/render_agent/command_tree_tests.rs`

The tests of the gate, the message check and the import check move to a file of their own, since the file they stood in is over its size. They gain a directory with a space, options before the verb, each spelling of a message file, and a commit in another repository whose path has a space.

## CHANGE: `src/render_agent/command_steps.rs`, new, `src/render_agent/command_paths.rs`, new, and `src/render_agent/command_tree.rs`

The fragment is split by what each part answers: the steps of a command and their directories, the paths a command writes, and the trees. The steps carry a set of directories. The paths are read off each program and its options.

## CHANGE: `src/render_agent/command_message.rs`, new

The steps that author a message and the files they take it from, for the message check.

## CHANGE: `src/render_agent/builtins.rs`, `src/render_agent/mod.rs`

The write guard asks the reader whether a command writes. The gate, the message check and the reasoning check ask it for a git command beside their pattern. The new modules are declared.
