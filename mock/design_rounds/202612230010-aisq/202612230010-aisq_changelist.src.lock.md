# Src changelist: what a push with nothing to publish owes

**Date:** 2026-12-23
**Doc changelist:** `202612230010-aisq_changelist.doc.lock.md`
**Topics:** `202612230010-aisq_topic.what-a-push-with-nothing-to-publish-owes.md`

The tests come first and are seen failing on the hook as it stands; then the hook changes and the tests pass.

## CHANGE: `src/bootstrap/hooks_push_verdict_tests.rs`, new, and `src/bootstrap/mod.rs`

- A table of pushes, each run with the kept-files record standing and without it, holds the exit status and the launcher's arguments the hook gave before this round beside those it gives now. The answers that changed are the pushes of nothing but deletions with the record standing, and no other.
- The own hook of a repository refuses a push of deletions, and the push ends with that hook's exit status.

## CHANGE: `src/bootstrap/hooks_src_dirs_tests.rs`

A runner gives the exit status of the hook beside what it printed and the calls it made. The runner that was there is that one without the status.

## CHANGE: `src/bootstrap/hooks_src_dirs_branch_tests.rs`, `src/bootstrap/hooks_src_dirs_delete_tests.rs`

- The reason `new branch` is held at a null id of forty and of sixty-four zeros.
- A push with no ref line gives `no ref given` as its reason.
- The test of the own hook after a push of deletions moves to the new file, where the own hook refuses.

## CHANGE: `src/bootstrap/hooks.rs`, the pre-push hook

The ref lines and the deletions among them are counted once, right after the lines are read. The refusal over the kept-files record and the arm for a push of deletions both ask that count. The full scope of a push with no ref line has a reason of its own.
