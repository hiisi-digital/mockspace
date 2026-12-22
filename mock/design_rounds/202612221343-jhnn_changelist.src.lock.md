# Src changelist: a hook reads the tree the command works in

**Date:** 2026-12-22
**Doc changelist:** `202612221343-jhnn_changelist.doc.lock.md`
**Topics:** `202612221343-jhnn_topic.which-tree-a-hook-reads.md`, `202612221343-jhnn_topic.what-a-misread-command-may-cost.md`

The tests come first and are seen failing on the hooks as they stand; then the hooks change and the tests pass.

## CHANGE: `src/render_agent/command_tree_tests.rs`, new

Each test has a clone and a linked worktree of it, in different phases or holding different files, and runs a generated hook from the clone.

- The write guard: a topic written in a worktree in TOPIC while the clone is in IMPL passes, after `cd`, after `git -C`, in a group, by a quoted path, and from the working directory the payload names; the same write with the phases the other way round is refused and names the worktree's phase. A path in a directory that does not exist yet is judged by the tree it would be in. A copy is judged by its destination, a command writing into both trees by both. A path whose directory only the shell can tell gets the one verdict every tree gives, and is refused with the words to name the directory where the trees differ. A `cd` inside a group, a pipeline or a substitution does not outlive it, and one written inside a here-document moves nothing.
- The shapes a first reader let through, each refused in a round where nothing under the crates may be written: a path held in a variable, a quote inside a message, a redirect or a second write beside an allowed one, a new file named from inside the mock directory, a script handed to another shell. The commands that write nothing gated are let by, the source of a copy among them.
- The directories the reader has are never asked for: `$PWD`, `$(pwd)`, the root of the tree the call starts in, and a loop over one item.
- The phase of a tree is read once however many of its paths a command names, counted by the queries made.
- `mockspace-gate.sh`: a commit in a worktree with no validator is taken as broken and repaired there while the clone's is intact, and the other way round.
- `check-message.sh`: the launcher runs in the worktree the commit is made in, a message file is read from there, and a commit in the clone still runs in the clone.
- `forbidden-imports.sh`: the engine is asked from the worktree that holds the file, and from the clone for a file in another repository.

## CHANGE: `src/render_agent/command_tree.rs`, new

The shell shared by the hooks that need a tree: the steps of a command with the directory each runs in, the tree that holds a path, and the tree a policy is read from. It is written once and put into each hook that uses it.

## CHANGE: `src/render_agent/builtins.rs`

The write guard judges each path the command writes through one function, with the tree read by the shared shell in place of its own three reads. `check-message.sh` and `mockspace-gate.sh` take the trees of the commits in the command from it.

## CHANGE: `src/render_agent/write_guard_untracked_tests.rs`

The files named with a shell character are `a.rs<c>b.rs`, so that the path before a separator, which is what the shell removes, is a source file too.

## CHANGE: `src/render_agent/forbidden_hooks_tests.rs`

The hook's text for the tests of the tree it reads.

## CHANGE: `src/render_agent/content.rs`

`forbidden-imports.sh` asks from the tree of the file.

## CHANGE: `src/render_agent/mod.rs`

The two new modules.
