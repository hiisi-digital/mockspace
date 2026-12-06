# Doc changelist: mock test runs no bare cargo when every member is excluded

**Date:** 2026-12-06
**Source topics:** `202612061915-udpv_topic.mock-test-runs-no-bare-cargo-when-every-member-is-excluded.md`

The guide says that where the manifest is above `mock/` and is also a package, a bare run names the members with `-p`, and says nothing of a run whose `--exclude` names every member. One sentence is added to the paragraph of "Tests: `[test]`" that holds the sentence on the root package. No sentence of the guide is changed or removed. No crate design document changes: the verb is the engine's, and the guide is where it is designed.

No text names a design round, a person, a branch or how a decision was made; it says what the engine does.

## CHANGE: `docs/USAGE_GUIDE.md`, "Tests: `[test]`", the paragraph that begins "The members tree is the members of the workspace", one sentence added

The sentence is placed straight after the one that ends "a root package that has no tests." It says:

- A run whose `--exclude` names every one of those members runs no members tree: it says on standard error that every member was excluded and nothing of the members was run, and the root package is not run in their place. The other trees of the run are as before, and where none is left the run ends `no tree to test`.

Verification: the paragraph carries the added sentence straight after the one on the root package; the sentence names `--exclude`, the line on standard error, the root package and `no tree to test`; every other sentence of the paragraph is as it was.

## Not changed

- The sentence "A workspace whose members cannot be read is still run, and cargo says why it fails.", and the rest of the paragraph.
- The paragraph after the directory layout block, and the other bullets of "Tests: `[test]`".

`202612061915-udpv_topic.mock-test-runs-no-bare-cargo-when-every-member-is-excluded.md`, the topic this changelist is written for. No other flat topic stands in `mock/design_rounds/` at this round's base.
