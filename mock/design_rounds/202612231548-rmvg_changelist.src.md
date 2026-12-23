# Src changelist: a cargo a test starts never builds where the caller does

**Date:** 2026-12-23
**Doc changelist:** `202612231548-rmvg_changelist.doc.lock.md`

## CHANGE: `src/suite/mutants/wrapper.rs`, `src/suite/mutants/trial.rs`

The `[env]` of a trial forces `CARGO_TARGET_DIR` beside the others, to the directory the trial's own commands have. The table stands in the generated configuration as it did, before the caller's words, and in a file of its own after them. What the verb generates for the run stays before them alone.

Two things the topic did not know. Of two configurations on a line cargo takes a variable from the last and nextest from the first, so given last alone the caller's stood under nextest. And cargo takes no table on the line, and nextest no part of one, so what a line can name is a file that holds the entry.

## The verdicts the topic lists

Each kind of call the topic names was asked of the guard as it was before the two rounds and as it is now: refused before, let by now, and let by before where the write stood alone. One does not fit the last part, a function that takes the name of a reader and is put together by `eval`, `eval 'c''at() { rm "$1"; }'; cat <path>`. It was refused before for the `rm` in its text, with nothing beside it.

## CHANGE: tests

- `src/suite/mutants/wrapper_tests.rs`: the variable is among those that are forced.
- `tests/mock_test_shows_a_mutant_by_any_test.rs`: no binary with the mutant is left where a configuration of the caller's, or the line, forces a test's cargo to build.
- `tests/common/mutant_project.rs`: the fixture hands on neither variable that says where cargo builds, and every run of it is started in one place.
- `src/render_agent/command_values_tests.rs`: `$PWD` after a text that is run is where the shell stands.
