# Sketch findings: the commit gate refuses an overwritten deprecated changelist, `unlock` loses a doc changelist unlocked beside the doc lock, and a changelist renamed with an uncommitted edit is refused at the next commit

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the evidence for the gate after an overwrite, the fifth overwrite, and the refusal over uncommitted changelist edits in round `202612110755-eomj`

## Hypothesis
- After a second deprecation, the staged overwrite is refused by `changelist-immutability`, which sketch `202612110637_what-a-second-deprecation-and-an-unlock-leave-in-a-round` did not run.
- `deprecate` refuses a doc changelist with text beside the doc lock, and `unlock` then renames the lock onto it (`src/design_round/mod.rs:401` to `:413`).
- A rename of a changelist carrying an uncommitted edit is less than whole and is refused as a modification (`lint-rules/src/changelist_immutability.rs:264` to `:273`).

## What was tried, in order
`nutshell probe.sh <engine>`, with the engine built from `3ae13e5b`; each case is a scratch repository under `work/`, and the outputs are under `out/`.

1. Two deprecations in DOC, the second staged as the engine prints. `out/11_commit_lints.out`: "[changelist-immutability] workspace:0: [error] changelist `202601010000-abcd_changelist.doc.deprecated.md` (staged) cannot be modified: it is deprecated and frozen forever.", exit 1.
2. CLOSED, with the doc lock holding "Locked design." and a doc changelist holding "Stray design text." beside it.
   - `out/20_deprecate_refuses_the_stray.out`: "error: 202601010000-abcd_changelist.doc.md holds text and sits beside a locked changelist of its kind", exit 1.
   - `out/21_unlock_with_a_doc_stray.out`: "unlocked doc CL: 202601010000-abcd_changelist.doc.lock.md → 202601010000-abcd_changelist.doc.md", exit 0.
   - `out/22_after_unlock_with_a_doc_stray.out`: the one doc changelist holds "Locked design."; "Stray design text." is in no file; git shows the doc changelist ` M`.
3. DOC, with an edit of the doc changelist not committed; `deprecate`, then the rename staged.
   - `out/31_staged.out`: `R  ...doc.md -> ...doc.deprecated.md` with the uncommitted section in the deprecated file.
   - `out/32_commit_lints.out`: the same `changelist-immutability` error, exit 1.

## The result
At `3ae13e5b`:
- the commit gate refuses the staged overwrite of a deprecated changelist;
- `unlock` with a doc changelist holding text beside the doc lock loses that text in one call, after `deprecate` and the seal lint sent the author to `unlock`;
- a verb that renames a changelist carrying an uncommitted edit leaves a rename the next commit refuses.

The ability to fail is shown by the cases themselves: each refusal or loss would be absent if the engine renamed only whole, committed files onto free names.

## What is NOT established
- The scratch repositories have no `mockspace.toml`; the lint run warns of it and runs the builtin design-round lints.
- No case runs `--auto-commit` or the push gate.
- The doc stray with a different id from the lock is not run.
