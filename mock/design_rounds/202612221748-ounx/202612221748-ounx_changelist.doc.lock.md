# Doc changelist: what a command writes, and where

**Date:** 2026-12-22
**Source topics:**
- `202612221748-ounx_topic.what-a-command-writes-and-where.md`

The guide's paragraph on the tree a hook judges says a `cd` in a condition is followed as though it ran, and that the guard reads a command only where one of eight words stands in it. Neither holds after this round. The topic records why.

## CHANGE: `docs/USAGE_GUIDE.md`, the agent hooks

- A `cd` that may not have moved the shell leaves both directories, and a path after it is judged in each. The places where one directory is left are named.
- The writers the guard knows are listed, by what they write, with what it does not see.
- Where one of the eight words stands in the command the first path is judged as before; where none does only what is written is.
- What `git checkout` and `git restore` put back from the index or `HEAD` passes, and what they take from another commit is judged.
- A copy or a move into a directory is judged by the file that lands there.
- The gate, the message check and the reasoning check find a git command by its verb, whatever options and whatever directory stand before it, and a message file is read however `-F` is written.
