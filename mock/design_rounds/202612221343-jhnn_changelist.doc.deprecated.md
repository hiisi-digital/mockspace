# Doc changelist: a hook reads the tree the command works in

**Date:** 2026-12-22
**Source topics:**
- `202612221343-jhnn_topic.which-tree-a-hook-reads.md`

The usage guide says what each generated hook judges and not which tree it reads to judge it. The topic records that a command which moves before it writes is judged by the tree it left. The guide now says which tree each hook reads and what happens where it cannot be told.

## CHANGE: `docs/USAGE_GUIDE.md`, the agent hooks

After the paragraph on the six built-in hooks, a paragraph is added. It says:

- The write guard reads the phase of the tree that holds the path written, through `cd`, `pushd`, a group and `git -C` in the command, from the nearest directory above the path that exists.
- Every path under the mock directory that a command writes is judged, each by its own tree. Of a copy only the destination is written.
- A relative path after a move only the shell can work out is refused, and the refusal says to name the directory.
- `mockspace-gate.sh`, `check-message.sh` and `forbidden-imports.sh` read the linked worktree a commit is made in or a file is in, where it is one of the repository the hooks were generated for, and that repository's own clone otherwise.
- A message file named by a relative path is read from the directory the commit runs in.

The sentence that a relative path of the plain `rm` is read against the working directory of the payload stays as it is.

## Consumers of the changed sentences

The `design-round` skill names the write guard only for the flat path rule, which does not change. No crate's design template describes these hooks. The typed engine under `mock/crates/` generates none of them.
