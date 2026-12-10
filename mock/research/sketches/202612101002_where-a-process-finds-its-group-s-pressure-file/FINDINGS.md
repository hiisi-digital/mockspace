# Sketch findings: a process finds its group's pressure file through the cgroup2 mount, and at the hierarchy's root it reads as the kernel's

**Date:** 2026-12-10
**Outcome:** WORKS
**Unblocks:** the rule for where a group's `cpu.pressure` is read, on hosts with only the unified hierarchy, with both, and with neither; the finding that a path built from `/sys/fs/cgroup` alone misses the file on a host with both hierarchies.

## Hypothesis
The unified hierarchy is not always mounted at `/sys/fs/cgroup`. Taking the mount point of the `cgroup2` file system from `/proc/self/mountinfo` and joining it with the group on the `0::` line of `/proc/self/cgroup` finds the group's pressure file wherever it is mounted. Where the group is the hierarchy's root, the file should read as the kernel's.

## What was tried, in order
1. The earlier sketch `202612100922_what-a-pressure-total-says-over-one-second` joined `/sys/fs/cgroup` with the group and found no readable file on this machine.
2. `src/main.rs` parses mountinfo for every `cgroup2` mount and `/proc/self/cgroup` for the `0::` line, then tries `cpu.pressure` at the group's path under each mount. It prints the `some` line of that file beside `/proc/pressure/cpu` three times, one second apart. It runs the same rule over fixture texts: a host with only the unified hierarchy and a scope group; a host with both, at `/sys/fs/cgroup/unified`, with a scope group and with the root group; a host with only the older hierarchies; and a text with no `0::` line.
3. A first run printed the older hierarchies' group lines whole. Those name the machine's own services, so the sketch was changed to print only their count and the `0::` line, and run again. `out/run.txt` is the second run.
4. Built and run with `cargo run --release` under the repository's toolchain, with no dependencies and no compiler error.

## The result
- On this machine the older hierarchies are mounted per controller under `/sys/fs/cgroup`, the unified one at `/sys/fs/cgroup/unified`, and the `0::` line is `0::/`. The rule found `/sys/fs/cgroup/unified/cpu.pressure`, and it read.
- Its `some` line equalled the kernel's byte for byte in all three reads (for example `some avg10=35.27 avg60=44.12 avg300=42.93 total=1932195501`). The totals moved by 43258 and 531496 microseconds between reads. So at the root group the group's file is the kernel's.
- On the fixtures the rule gives the scope's path under `/sys/fs/cgroup` on the unified host and under `/sys/fs/cgroup/unified` on the host with both; `/sys/fs/cgroup/unified/cpu.pressure` for the root group; and no path where there is no `cgroup2` mount or no `0::` line.
- The way it can fail is shown: the earlier sketch's path, without the mount, found nothing on this same machine.

## What is NOT established
- What a group that is not the root reads while its tasks sleep and while they run. The claim that it reads close to zero while the driver sleeps, whatever the rest of the machine does, rests on how the kernel defines group pressure and was not read here. A sketch on a host where such a group has its own file is owed before the source is locked.
- A host with only the unified hierarchy, beyond the fixture text.
- Whether a mount inside a container's own namespace gives other paths than these.

