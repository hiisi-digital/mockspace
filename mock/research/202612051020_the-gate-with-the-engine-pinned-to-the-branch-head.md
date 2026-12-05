# The gate with the engine pinned to the branch head

Round `202612050954-h2ot`, finding 1 of the second review of `work/rw-01a-row-and-kind`. The first review asked for the gate to be run with the engine built from the branch and not from `dev`. The first run's numbers were kept only in a session's scratch files, so the gate was run again for this note.

## The run

- Command: `cargo mock --lint-only --commit`, with `CARGO_TARGET_DIR` set to the shared build directory, in a scratch worktree of the branch head with `mockspace_branch` in `mockspace.toml` replaced by `mockspace_rev`, the pin left uncommitted.
- Pinned revision: `7554069aea65ae983b1afd9b990cbde55aa07e56`, the head of the branch after the last source commit of this round and pushed. The pin line reads `mockspace_rev = "7554069aea65ae983b1afd9b990cbde55aa07e56"`.
- Started: 5 December 2026, 10:18 UTC.
- Exit code: 0. The run ended on `all lints passed`, with the 23 warnings of `file-size` and `export-count` that `dev` has too, and `0 rows across 0 namespaces` from the registry step.
- The first install of the pinned engine failed to compile: three `E0599` on `TextView::len`, `kinds` and `iter`, which the engine at that revision calls and the registry crate it was linked against did not have. The launcher's second install of the same revision compiled the registry crate from the pinned checkout and built. The cause of the first failure is not established; it is filed as a tooling ticket.

## Which registry crate the search pack linked

`mockspace.toml` takes `mockspace-extra-search` from `mockspace-extra-lints` on `dev` (`[lint-crates]`, line 41). The pack's own lock pins the engine crates at `branch=dev#a0d01871`, and the run compiled `mockspace-manifest`, `mockspace-store` and `mockspace-registry` from `https://github.com/hiisi-digital/mockspace.git?branch=dev#a0d01871` for the pack, beside the pinned engine's own crates from the checkout of the branch head.

So the pack, and with it `mock search`, read rows through the registry crate of `dev#a0d01871` and never through the registry crate of this branch. The run exercised the engine and its lints against the branch. It did not exercise `mock search --rows` against this branch's registry crate.

## What the landing owes

- The branch cannot change the pack's lock. After the landing, the pack's lock is bumped to a revision that holds this branch, and `mock search --rows` is run on a hyphenated kind to see the pack read rows by the folded kind.
- Until the bump, the pack reads rows through the old crate. A repository whose registry declares a kind with a hyphen in its key is the case that differs.
- This is a ticket for after the landing, owed by the coordinator.
