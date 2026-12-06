# A locked branch pin outlives a moved rev

**Outcome:** FAILS WITH E0425

The question: a crate takes a pack by `rev`, and the pack takes a dependency by `branch`. The crate's manifest is rewritten to a newer rev of the pack, which needs a newer commit of the dependency, and the `Cargo.lock` cargo wrote for the first rev stays beside it. Does the crate still build?

It does not. Cargo resolves the pack at its new rev and keeps the branch dependency at the commit the lock holds, since that commit still satisfies `branch = "dev"`. A directory that never held the old lock builds, and so does the old directory after `cargo update`.

`probe.sh` makes the two local repositories and the crate under `work/`, with a cargo home of its own, and writes every step's output to `out/`. Nothing leaves the machine.

## The attempts

1. The first build, pack and dependency at their first commits (`out/10_first_build.out`): exit 0. The lock pins the dependency at its first commit (`out/11_first_lock_pins_dep.out`).

2. The manifest rewritten to the pack's second commit, the lock left as it was (`out/20_rewritten_manifest_old_lock.out`):

   ```
   error[E0425]: cannot find function `new` in crate `dep`
    --> <sketch>/work/cargo-home/git/checkouts/pack-aa0a255b970d49e1/7bc620b/lib.rs:1:22
     |
   1 | pub fn call() { dep::new() }
     |                      ^^^ not found in `dep`

   error: could not compile `pack` (lib) due to 1 previous error
   exit: 101
   ```

   The lock still names the dependency's first commit (`out/21_rewritten_lock_pins_dep.out`).

3. The same manifest in a fresh directory with no lock (`out/30_fresh_directory.out`): exit 0. Its lock pins the dependency at the branch's tip (`out/31_fresh_lock_pins_dep.out`).

4. `cargo update` on the old directory, then the build again (`out/40_update_the_old_lock.out`, `out/41_rebuild_after_update.out`): exit 0, and the lock now names the tip (`out/42_updated_lock_pins_dep.out`).

## What follows

A directory whose manifest is rewritten in place to other pins must not keep the lock the earlier pins produced. Either the directory is named by its pins, so that other pins are another directory, or the lock goes when the pins move.
