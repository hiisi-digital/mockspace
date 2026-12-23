# Src changelist: a cargo a test starts never builds where the caller does

**Date:** 2026-12-23
**Doc changelist:** `202612231548-rmvg_changelist.doc.lock.md`

## CHANGE: `src/suite/mutants/wrapper.rs`, `src/suite/mutants/trial.rs`

The `[env]` of a trial forces `CARGO_TARGET_DIR` beside the others, to the directory the trial's own commands have. It is a file of its own, which each command of the trial is given after the caller's words. What the verb generates for the run stays before them.

## CHANGE: tests

- `src/suite/mutants/wrapper_tests.rs`: the variable is among those that are forced.
- `tests/mock_test_shows_a_mutant_by_any_test.rs`: no binary with the mutant is left where a configuration of the caller's, or the line, forces a test's cargo to build.
- `tests/common/mutant_project.rs`: the fixture hands on neither variable that says where cargo builds, and every run of it is started in one place.
- `src/render_agent/command_values_tests.rs`: `$PWD` after a text that is run is where the shell stands.
