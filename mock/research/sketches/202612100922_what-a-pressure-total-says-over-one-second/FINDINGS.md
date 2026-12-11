# Sketch findings: a one-second mean of processor pressure from two totals is a value on a Linux machine, and the group's own pressure file may not be readable

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** a start reading whose pressure is the mean over the second before the first timed pass, and a window mean from the totals at the start and the end, both from the `some` total; and a rule for which pressure file is read, with the record naming it.

## Hypothesis
The `some` total of `/proc/pressure/cpu` advances finely enough that two reads one second apart give a non-zero difference on a machine with other work, so a one-second mean is a value rather than a run of zeros. A process may or may not be able to read its control group's own `cpu.pressure`. A malformed pressure text must read as absent, never as zero.

## What was tried, in order
1. `src/main.rs` reads `/proc/self/cgroup` for the unified-hierarchy line, then tries `cpu.pressure` under `/sys/fs/cgroup` for that group, and `/proc/pressure/cpu`. It reads the `some` total of each readable file eleven times, sleeping one second between reads, and prints the ten differences, the one-second means in percent, the count of zero differences, the smallest non-zero difference, and whether a total ever fell. It prints `/proc/loadavg` and `std::thread::available_parallelism`. It parses a malformed text and a well-formed text with a zero total.
2. Built and run with `cargo run --release` under the repository's toolchain, with no dependencies. It compiled without error. The output is `out/run.txt`.
3. Check that it can fail: the malformed text (`some 12.0 3.0 1.0 9`, with no `total=` field) reads as `None`, and the well-formed zero total reads as `Some(0)`. So the parser tells absence from zero, and a file in another shape is not read as a value.

## The result
- In the container it ran in, `/proc/self/cgroup` gave `0::/`, the group file `/sys/fs/cgroup/cpu.pressure` was not readable, and `/proc/pressure/cpu` was.
- The kernel's `some` total moved by 784090, 622045, 384361, 543104, 382974, 594511, 508141, 213666, 273085 and 452372 microseconds in ten successive one-second intervals: means of 21.37 to 78.41 percent. No difference was zero, the smallest was 213666, and the total never fell.
- `/proc/loadavg` read `12.33 10.10 10.68 2/202 11742` while this process could use 4 processors, so the load average counts work beyond what the process can use, as in a container that sees the host's.

## What is NOT established
- The granularity of the total on an idle machine. Every second here had pressure, so whether a quiet second reads as exactly zero, or as a step, is not shown.
- Whether the group file is readable, and what it reads, in a container or on a host where the unified hierarchy names a non-root group.
- Whether the system file counts the host or only this container's tasks. The load average and processor count suggest a shared host, but nothing here separates the two.
- Any platform other than Linux, and any kernel without the pressure file.
