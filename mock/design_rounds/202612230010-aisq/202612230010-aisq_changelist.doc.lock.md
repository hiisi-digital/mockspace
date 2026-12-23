# Doc changelist: what a push with nothing to publish owes

**Date:** 2026-12-23
**Source topics:**
- `202612230010-aisq_topic.what-a-push-with-nothing-to-publish-owes.md`

## CHANGE: `docs/USAGE_GUIDE.md`, the generated hooks

The item on a push of deleted refs says three more things:

- The repository's own hook runs after it, and its refusal is the push's.
- The record of generated files kept from one side of a merge does not refuse it. It refuses every other push, one with no ref line included.
- A push with no ref line prints `no ref given` as the reason of its full scope.

## Consumers of the changed sentences

The generated rule on documents says a push is refused while the record stands. It is written for a push of commits, and its short form stays.
