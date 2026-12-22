# Doc changelist: a hook reads the tree the command works in, and loses no refusal by it

**Date:** 2026-12-22
**Source topics:**
- `202612221343-jhnn_topic.which-tree-a-hook-reads.md`
- `202612221343-jhnn_topic.what-a-misread-command-may-cost.md`

The first topic records that a command which moves before it writes was judged by the tree it left. The second records what the first reading of a command cost, and the rule that follows: the reading places paths and adds paths, and takes away only the source of a copy.

## CHANGE: `docs/USAGE_GUIDE.md`, the agent hooks

The paragraph on the tree a hook judges is rewritten. It says:

- The write guard reads the phase of the tree that holds the path, through the moves the command makes, from the nearest directory above the path that exists.
- Of a command it judges the first path under the mock directory that is named, written or not, and every path given to a command it knows to write, which it lists. The source of a copy is not judged.
- A path whose directory only the shell can tell is judged in every working tree of the repository, and is refused with the words to name the directory only where their verdicts differ.
- A script handed to another shell is not followed: the first path in it is judged from where the call starts.
- `mockspace-gate.sh`, `check-message.sh` and `forbidden-imports.sh` read the linked worktree a commit is made in or a file is in, where it is one of the repository the hooks were generated for, and that repository's own clone otherwise and where the directory cannot be told.
- A message file named by a relative path is read from the directory of the command that is given it.

## Consumers of the changed sentences

The `design-round` skill names the write guard only for the flat path rule, which does not change. No crate's design template describes these hooks. The typed engine under `mock/crates/` generates none of them.

## Comparison to deprecated changelist

### change: `docs/usage_guide.md`, the agent hooks

The deprecated text said that every path a command writes is judged and that a relative path after an unknown move is refused. The first was not true of a redirect, a variable or a nested script, and the second refused commands whose answer was the same in every tree. Both sentences are replaced; the tree of a known path, the three policy hooks and the message file stand, with the fallback of the policy hooks now said.

### consumers of the changed sentences

Unchanged.
