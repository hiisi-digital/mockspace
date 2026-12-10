# Sketch findings: a process's name and parent are read right from its stat line only when it is cut at its last `)`, and the kernel keeps fifteen bytes of a name

**Date:** 2026-12-10
**Outcome:** WORKS (on the Linux container it ran in; no other platform was available)
**Unblocks:** a count of named processes that leaves out the driver, its ancestors and its descendants, read from `/proc/<pid>/stat`, with names on a list matched on their first fifteen bytes.

## Hypothesis
The second field of `/proc/<pid>/stat` is the process's name in parentheses, and the parent is two fields after it. A name may hold spaces and parentheses, so a reader that cuts the line at the first `)` misreads it. The kernel keeps a fixed number of bytes of a name. This is settled by setting this process's own name through `/proc/self/comm`, reading the stat line back, and checking the parent each cut gives against the `PPid:` line of `/proc/self/status`, a second source the kernel writes for the same fact.

## What was tried, in order
1. `src/main.rs`, std only, reads its own name as started. It then writes three names to `/proc/self/comm` (`cargo`, a name of 24 bytes, and `x) 1 (y`). After each it reads `/proc/self/comm`, the head of `/proc/self/stat` and `PPid:` of `/proc/self/status`, and cuts the stat line at its last `)` and at its first `)`. It spawns `sleep 2` and reads the child's stat line. It times nothing.
2. Built and run with `cargo run --release` from the sketch's directory under the repository's toolchain. It compiled without error. The output is `out/run.txt`.
3. Check that it can fail: the cut at the first `)` was run beside the right one on the same lines. On the name `x) 1 (y` it gave no parent at all (`None`), where the cut at the last `)` gave the parent that `PPid:` gives.

## The result
- The binary's own name, `sketch-the-name-and-the-parent-a-process-stat-line-gives`, read as started as `sketch-the-name`, fifteen bytes.
- Written as `a-name-of-twenty-four-by` (24 bytes), the name read back from `comm` and from the stat line as `a-name-of-twent` (15 bytes).
- With the name `x) 1 (y`, the stat line began `17873 (x) 1 (y) R 15351 ...`. Cut at the last `)` it gave the name `x) 1 (y` and the parent 15351, equal to `PPid:`. Cut at the first `)` it gave nothing.
- For `cargo` and for the 24-byte name, both cuts gave the parent 15351, equal to `PPid:`.
- The child `sleep` read as `("sleep", 17873)`, and 17873 is this process, so a stat line names its parent and a process's descendants are found from the parents in one reading.

## What is NOT established
- macOS and `ps -A -o pid=,ppid=,comm=`: not available here.
- Whether a name set by the binary's file name and one set through `comm` are kept alike in every case beyond the two seen here.
- A process that exits between the listing of `/proc` and the read of its stat line; the reader must treat a missing file as that process being gone.

