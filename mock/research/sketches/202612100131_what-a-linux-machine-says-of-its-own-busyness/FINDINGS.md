# Sketch findings: what a Linux machine gives as readings of its own busyness

**Date:** 2026-12-10
**Outcome:** WORKS (on the Linux container it ran in; no other platform was available)
**Unblocks:** the design text on the readings a cell's record holds and on a platform that gives none; the source half's part 2.

## Hypothesis
A Linux machine gives a processor pressure reading with a running total, a one-minute load average, aggregate cpu counters with a steal field, and process names under `/proc`. An absent reading reads as absent and not as an error, and a count of named compiler processes may disagree with the pressure.

## What was tried, in order
One program read each, parsed the pressure lines, read the pressure file twice, read a path that does not exist, and listed `comm` of every visible process against compiler and linker names. Output:
```
== pressure ==
some: Pressure { avg10: 21.02, avg60: 23.24, avg300: 23.73, total_us: 948852215 }
full: Some(Pressure { avg10: 0.0, avg60: 0.0, avg300: 0.0, total_us: 0 })
second read, total never goes down: true
total delta between the two reads: 0 us
an absent file reads as: Ok(true)
an unsupported shape reads as: false

== load average ==
18.88 16.41 15.08 24/212 26661
logical cpus: 4

== cpu counters ==
aggregate line has 10 numbers; user nice system idle iowait irq softirq steal: ["617089", "2593", "292743", "628883", "159407", "0", "5866", "5971"]

== processes visible ==
processes visible: 142
compiler or linker names among them: []
```

## The result
- The pressure file has a `some` and a `full` line, each with `avg10`, `avg60`, `avg300` and `total` in microseconds. Both parse, a text of another shape does not parse and is read as no reading, and an absent file is told apart as absent.
- The total never went down between two reads. Two reads microseconds apart gave a delta of 0, so the total advances in steps coarser than a read.
- On this machine the one-minute load (18.88) and the pressure's ten-second average (21.02) both said busy on four processors, while no process among the 142 visible had a compiler or linker name. A requirement made of the count of named processes alone would have passed this machine. The two readings are not redundant.
- The cpu counters carry a steal field (5971) that a container on a shared host would show.

## What is NOT established
- The step in which the pressure total advances, and so how short a cell can be before its two readings cannot be told apart.
- Any other platform: a macOS machine, a Linux without the pressure file, or one where `/proc` hides other users' processes. Absence is only shown for a path that does not exist.
- That the one-minute load average includes the reader's own run: it follows from what the load average counts, and was not run here.
- The cost of listing the process table during a run.
