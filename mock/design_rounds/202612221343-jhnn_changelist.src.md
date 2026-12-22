# Src changelist: a hook reads the tree the command works in

**Date:** 2026-12-22
**Doc changelist:** `202612221343-jhnn_changelist.doc.lock.md`

The tests come first and are seen failing on the hooks as they stand; then the hooks change and the tests pass.

## CHANGE: `src/render_agent/command_tree_tests.rs`, new

Each test has a clone and a linked worktree of it, in different phases or holding different files, and runs a generated hook from the clone.

- The write guard: a topic written in a worktree in TOPIC while the clone is in IMPL passes, after `cd`, after `git -C`, in a group, by a quoted path, and from the working directory the payload names; the same write with the phases the other way round is refused and names the worktree's phase. A path in a directory that does not exist yet is judged by the tree it would be in. A copy is judged by its destination, a command writing into both trees by both. A relative path after `cd "$dir"` is refused with the words to name the directory, and an absolute one is judged. A `cd` inside a group does not outlive it, and one written inside a here-document moves nothing.
- `mockspace-gate.sh`: a commit in a worktree with no validator is taken as broken and repaired there while the clone's is intact, and the other way round.
- `check-message.sh`: the launcher runs in the worktree the commit is made in, a message file is read from there, and a commit in the clone still runs in the clone.
- `forbidden-imports.sh`: the engine is asked from the worktree that holds the file, and from the clone for a file in another repository.

## CHANGE: `src/render_agent/command_tree.rs`, new

The shell shared by the hooks that need a tree: the steps of a command with the directory each runs in, the tree that holds a path, and the tree a policy is read from. It is written once and put into each hook that uses it.

## CHANGE: `src/render_agent/builtins.rs`

The write guard judges each path the command writes through one function, with the tree read by the shared shell in place of its own three reads. `check-message.sh` and `mockspace-gate.sh` take the trees of the commits in the command from it.

## CHANGE: `src/render_agent/content.rs`

`forbidden-imports.sh` asks from the tree of the file.

## CHANGE: `src/render_agent/mod.rs`

The two new modules.
