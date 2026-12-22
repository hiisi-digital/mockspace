# Src changelist: a close says how each file it leaves is carried

**Date:** 2026-12-22
**Doc changelist:** `202612221447-wcoq_changelist.doc.lock.md`
**Topics:** `202612221447-wcoq_topic.a-topic-a-round-leaves.md`

The tests come first and are seen failing on the close as it stands; then the close changes and the tests pass.

## CHANGE: `src/design_round/tests/close_leaves.rs`, new

- A round closed with a topic left names the topic with its whole command, and running that command files the topic under the round and leaves nothing flat.
- A file `--take` would refuse is given the reason and no command: one no round id leads, one stamped after the close.
- Where a round with a greater id is closed already, the notice names that round and gives no command; `--take` is shown to file the topic there. The same where the round archived is abandoned.
- A close that leaves nothing says nothing.
- The `design-round` skill says in one line that a topic left is carried by the command beside it before the branch lands.

## CHANGE: `src/design_round/archive.rs`

What `--take` will do with a file is one function, `carried_by`, asked by the notice for each file left and by the take itself for each file named, so the two cannot disagree. `left_notice` prints its answer beside each file.

## CHANGE: `src/design_round/mod.rs`

The take with no round open reads its round and its verdicts through the same functions.

## CHANGE: `src/design_round/tests/close_scope.rs`

The test of the notice's list follows its new arguments and keeps what it asserts.

## CHANGE: `src/entry/help.rs`, `src/render_agent/templates.rs`

The help of `close` says the command is printed. The skill's step says to run it.
