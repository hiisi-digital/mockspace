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

Why a `--take` refuses a file is one function, `take_refusal`, with the round it files under, `round_taking`, and the time that round closed, `ClosedAt`, beside it. `leaving` asks them for each file the archive left and prints the command or the reason under its name, after everything else the archive prints. It takes the place of `left_notice`. `cargo mock archive` is offered only where a file left carries a round id, since it refuses without one.

## CHANGE: `src/design_round/mod.rs`

The take with no round open asks the same three, so the notice and the take cannot disagree.

## CHANGE: `src/shell_word.rs`, new

The quoting of a word of shell, which three places held a copy of: `src/bootstrap/hooks/layout.rs`, `src/data_refs/hook.rs` and `src/render_agent/message_guard.rs` take it from here, and the notice prints a file name through it so that the command runs as printed.

## CHANGE: `tests/a_close_prints_what_carries_a_left_file.rs`, new

The real binary closes a round, and each command it prints is run by a shell as it stands. An archive beside another closed round prints no command, and `archive` is not offered for a file it refuses.

## CHANGE: `src/design_round/tests/close_scope.rs`

The test of the notice's list follows its new arguments and keeps what it asserts.

## CHANGE: `src/entry/help.rs`, `src/render_agent/templates.rs`

The help of `close` says the command is printed. The skill's step says to run it.
