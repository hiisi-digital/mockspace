# Source changelist: a round's design is withdrawn and written again any number of times, and every changelist it set aside stays frozen in it

**Date:** 2026-12-11
**Doc changelist:** `202612110755-eomj_changelist.doc.lock.md`

The doc changelist's parts 0 to 6 are built in this half in that order, each part its own commits, each green alone and pushed before the next begins. A section below is written when its part lands and says of the tree only what is true of it at that commit. No part has landed yet.

## Where the tests run

- The engine and its lint crate are members of the repository's root workspace, which `cargo mock test` does not reach: it runs the members of the `mock/` workspace, and `-p mockspace-lint-rules` is refused there as matching no package. The tests of this half run by `cargo test -p mockspace` and `cargo test -p mockspace-lint-rules` from the repository root, with the filter of the part.
