# Sketch findings: a second deprecate or unlock writes over the first deprecated changelist, an unlock in CLOSED with a stray loses one text in one call, and an unlock over uncommitted source leaves a round no commit can move

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the doc changelist of round `202612110755-eomj`, which names each fault from these outputs

## Hypothesis
Read from the source at `3ae13e5b`: every deprecated name is `{id}_changelist.{kind}.deprecated.md` (`src/design_round/files.rs:42` to `:57`), and every rename is `fs::rename` with no look at the target (`files.rs:21` to `:39`), so a second deprecation of a kind replaces the first. `unlock` renames the active src changelist and then the locked one to the same name (`src/design_round/mod.rs:371` to `:398`). `changelist-required` refuses uncommitted and untracked source outside IMPL (`lint-rules/src/changelist_required.rs:66` to `:67`). Settled by running the engine built from that tree in scratch repositories.

## What was tried, in order
`nutshell probe.sh <path to the mockspace binary>`, with the binary built by `cargo build --bin mockspace` from the tree at `3ae13e5b`. Each case is a scratch repository under `work/`; each step's output is in `out/`.

1. Two deprecations in DOC, each committed. `out/11_second_deprecate.out`: the rename reported is `202601010000-abcd_changelist.doc.md → 202601010000-abcd_changelist.doc.deprecated.md`, exit 0. `out/12_after_second_deprecate.out`: the one deprecated file holds "# doc changelist: second", and git reports ` M mock/design_rounds/202601010000-abcd_changelist.doc.deprecated.md`.
2. Two unlocks in IMPL with the doc relocked and the src changelist rewritten between them. `out/23_after_second_unlock.out`: `202601010000-abcd_changelist.src.deprecated.md` holds "# src changelist: second plan", and git reports it ` M`.
3. One unlock in CLOSED with a src changelist holding text unlocked beside the src lock. `out/30_unlock_with_a_stray.out` shows the comparison notes for both texts (`### t`, `### l`) and one rename line for the lock onto `src.deprecated.md`. `out/31_after_unlock_with_a_stray.out`: the one deprecated file holds "Locked text."; "Stray text with work in it." is in no file.
4. One unlock in IMPL with `crates/x/src/lib.rs` edited and `crates/x/src/z.rs` added, neither committed. `out/40_unlock_over_uncommitted_source.out`: exit 0. `out/42_commit_lints_in_doc.out`: `[changelist-required] ... source file crates/x/src/lib.rs (unstaged) cannot be modified: phase DOC` and the same for `z.rs (untracked)`, exit 1. With the design template corrected and staged, `out/43_commit_lints_over_the_staged_correction.out` gives the same two errors, exit 1, and `out/44_doc_lock_before_the_correction_is_committed.out` gives "error: doc templates are not committed, and the lock ends the window they can be", exit 1.

## The result
At `3ae13e5b`:
- A second `deprecate` and a second `unlock` in one round replace the earlier deprecated changelist of their kind, and the commit that would record it is refused by `changelist-immutability`. This sketch did not run that lint; `202612110725_what-the-commit-gate-says-after-a-transition-writes-over-or-freezes-a-changelist` does, in its `out/11_commit_lints.out`.
- `unlock` in CLOSED with a stray loses the stray's text in the one call.
- `unlock` over uncommitted source exits 0 into DOC. Every commit, the design correction's included, is then refused for that source, and the doc lock is refused until the correction is committed. No verb of the engine takes the source out or puts it back.

## What is NOT established
- The cases run in scratch repositories with no `mockspace.toml`; the lint run warns of the missing file and runs the builtin design-round lints.
- No case runs `--auto-commit`.
- Whether the push gate adds anything is not tried.
- The sketch shows the faults and no fix.
- The ability to fail is shown by the cases themselves: each reported loss would be absent if the rename looked at its target. No mutated engine was run.
