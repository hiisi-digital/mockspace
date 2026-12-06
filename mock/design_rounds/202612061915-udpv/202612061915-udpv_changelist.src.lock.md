# Source changelist: mock test runs no bare cargo when every member is excluded

**Date:** 2026-12-06
**Doc changelist:** `202612061915-udpv_changelist.doc.lock.md`
**Source topics:** `202612061915-udpv_topic.mock-test-runs-no-bare-cargo-when-every-member-is-excluded.md`

The source comes to the sentence the guide now has: a run whose `--exclude` names every member of the members tree runs no members tree, says so on standard error, and runs nothing of the root package in its place. All paths are under the repository root; none is under `mock/crates/`. No dependency is added, no version moves, and no item is wider than private. The commit's formatter may rewrite each Rust file this change touches as a whole, so their diffs can carry layout beyond the changes listed.

## CHANGE: `src/entry/test.rs`

- `every_member_excluded(members, asked, exclude)` is new and answers true where the tree names members, the run names no package of its own, and every member is among the excluded. It is the one place that decides this; `with_members_named` keeps its own early return for a tree with no members and a run that names a package.
- `run` asks it of the members tree after the trees that a `-p` leaves out are dropped, and before the check for an empty run. Where it holds, the tree is dropped from the run, and one line is written to standard error: every member was excluded and nothing of the members was run. Because the tree is dropped before the check, the run ends `no tree to test` where no other tree is left, and counts no members tree as run where others are. Both the runner with selection and the plain `cargo test` path go through it, since it is decided before either.

Verification: no call of `cargo test` is made for a members tree whose `-p` list would come out empty; the line on standard error names every member excluded and nothing of the members run.

## CHANGE: tests

- `tests/mock_test_finds_a_workspace_at_the_root.rs`: `a_run_that_excludes_every_member_runs_no_root_package`, a root that is a package with a passing test, one member under `mock/crates/`, and `--exclude <that member>`, under the runner with selection and under `--plain`: the run does not run the root package's test and says on standard error that every member was excluded; where no other tree is left it ends `no tree to test`. Control, `a_run_that_excludes_one_of_two_members_runs_the_other`: two members under `mock/`, one failing and not excluded, one excluded; the run fails on the failing one and says nothing of every member excluded.
- `src/entry/test_tests.rs`: `every_member_excluded_is_true_only_where_the_list_is_all_excluded`, for `every_member_excluded`: all excluded, one left, none named, and a run that names a package; each case asserted with its own value. It is committed with the code it holds up, since it does not compile without it.
- The arm of `tests/mock_test_finds_a_workspace_at_the_root.rs` fails on the tree as the last round left it, since the root package runs there.

## Not changed

- `with_members_named`, `members_tree` and everything else of `src/entry/test.rs`.
- Anything under `src/suite/` and `src/entry/cargo_gate/`.

## Comparison to deprecated changelist

The deprecated changelist was locked before any source was written for it, so the round closed with no code behind it. This one carries the same text and the same items; nothing in it differs from what that one named.

### change: `src/entry/test.rs`

The same: `every_member_excluded` is added and `run` drops the members tree through it before the check for an empty run, with the one line on standard error.

### change: tests

The same: the arm and the control in `tests/mock_test_finds_a_workspace_at_the_root.rs`, and the unit test in `src/entry/test_tests.rs`.

### not changed

The same: `with_members_named`, `members_tree`, `src/suite/` and `src/entry/cargo_gate/` stand as they are.
