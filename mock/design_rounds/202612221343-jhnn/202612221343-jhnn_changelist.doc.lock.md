# Doc changelist: a hook reads the tree the command works in, and says what it does not read

**Date:** 2026-12-22
**Source topics:**
- `202612221343-jhnn_topic.which-tree-a-hook-reads.md`
- `202612221343-jhnn_topic.what-a-misread-command-may-cost.md`

The first topic records that a command which moves before it writes was judged by the tree it left. The second records the rule that the reading places paths and adds paths, and what two trials of it showed.

## CHANGE: `docs/USAGE_GUIDE.md`, the agent hooks

The paragraph on the tree a hook judges is rewritten. It says:

- The write guard reads the phase of the tree that holds the path, through the moves the command makes, from the nearest directory above the path that exists.
- It reads a command only where one of the writing commands it lists stands in it. It then judges the first path under the mock directory in the text, whatever is done with it, and every path given to one of those commands or to a redirect beside them.
- The source of a copy and the message of a commit are not judged.
- A path whose directory only the shell can tell is judged in every working tree of the repository, and is refused with the words to name the directory only where their verdicts differ.
- A script handed to a shell or an interpreter is not read. The first path in its text is judged, from the directory its command runs in.
- `mockspace-gate.sh`, `check-message.sh` and `forbidden-imports.sh` read the linked worktree a commit is made in or a file is in, where it is one of the repository the hooks were generated for, and that repository's own clone otherwise and where the directory cannot be told.
- A message file named by a relative path is read from the directory of the command that is given it, and from the hook's own where that cannot be told.

## Consumers of the changed sentences

The `design-round` skill names the write guard only for the flat path rule, which does not change. No crate's design template describes these hooks. The typed engine under `mock/crates/` generates none of them.

## Comparison to deprecated changelist

### change: `docs/usage_guide.md`, the agent hooks

The deprecated text said that a redirect's path is judged without saying that another writing command has to stand beside it, that the first path named is always judged where a copy's source is not, and that a script is judged from where the call starts. Each is now said as the guard does it. The tree of a known path, the paths only the shell can place and the policy hooks stand.

### consumers of the changed sentences

Unchanged.

### comparison to deprecated changelist

The deprecated text answered the first writing, whose two false sentences stay out: that every path a command writes is judged, and that a relative path after an unknown move is refused.
