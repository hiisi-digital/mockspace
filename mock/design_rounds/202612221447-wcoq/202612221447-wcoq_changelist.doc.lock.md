# Doc changelist: a close says how each file it leaves is carried

**Date:** 2026-12-22
**Source topics:**
- `202612221447-wcoq_topic.a-topic-a-round-leaves.md`

The usage guide says a close lists the flat files it leaves. The topic records that the list does not say what carries each of them, and that a topic of the round left so was landed flat.

## CHANGE: `docs/USAGE_GUIDE.md`, the table of verbs

- The row of `cargo mock close` says that beside each flat file it leaves the close prints the command that files it under the round, and where no command would, why.
- The row of `cargo mock archive` says that a file it leaves is listed, and stays flat for a later round.

## CHANGE: `docs/USAGE_GUIDE.md`, below the table

A paragraph is added. It says:

- A topic of the round that no changelist names and no id ties to it is left by the close, and is carried before the branch lands with the command the close printed. A flat topic that lands opens a round on the trunk.
- A topic of a later round stays flat. Topics nothing will answer go with `cargo mock archive`, which takes every flat file there is while no round has a changelist.

## Consumers of the changed sentences

The help of `close` and the `design-round` skill say the same and are the source changelist's.
