# The registry index: each test of the second round held red without the code it holds

Beside `202612060714_the-registry-index-held-red-against-a-second-load.md`. Round `202612060839-t2i7` added the tests below and said each was seen failing before the code it holds; only the run of a second load was kept. Here each red run is made again, in a copy of the tree at `20c0ec8` (the head of that round) laid out outside the repository: one fault planted in the code a test holds, the test run there, the fault taken out again before the next. Nothing of a planted fault is in the tree. Each run is `cargo test -p <crate> --features test-support` with the filter named, `RUST_BACKTRACE=0`; the same tests pass on the copy without a fault, as they pass on the tree.

## 1. The flags: the tag of an index entry taken as any tag

`mockspace-store/src/vouched.rs`, `of_dir`: `(Some("H"), ...)` made `(Some(_), ...)`, so an entry flagged skip-worktree or assume-unchanged is vouched for.

```text
vouched::tests::a_skip_worktree_file_is_not_vouched_for_on_disk_or_off_it panicked at mock/crates/mockspace-store/src/vouched_tests.rs:109:5:
on the disk
vouched::tests::an_assume_unchanged_file_is_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:118:5:
unedited
test result: FAILED. 11 passed; 2 failed

index::cases_tests::a_skip_worktree_row_file_edited_on_disk_is_read_as_it_stands panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:75:5:
  left: ["k0::a", "k0::b", "k1::c"]
 right: ["k0::a2", "k0::b", "k1::c"]
index::cases_tests::an_assume_unchanged_row_file_edited_on_disk_is_read_as_it_stands panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:75:5:
  left: ["k0::a", "k0::b", "k1::c"]
 right: ["k0::a2", "k0::b", "k1::c"]
test result: FAILED. 24 passed; 2 failed
```

## 2. Changed and deleted: git's lists of both left unasked

`of_dir`: the loop over `ls-files -m` and `-d` made to run over nothing.

```text
vouched::tests::a_file_changed_since_staging_is_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:102:5:
assertion failed: vouched(&store).is_empty()
vouched::tests::a_file_deleted_from_the_work_tree_is_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:127:5:
assertion failed: vouched(&store).is_empty()
test result: FAILED. 11 passed; 2 failed

index::cases_tests::a_row_file_changed_since_staging_is_read_and_kept_nowhere panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:64:5:
["k0::a", "k0::b", "k1::c"]
test result: FAILED. 25 passed; 1 failed
```

## 3. Links and submodules: the mode of an entry not asked

`of_dir`: the guard `REGULAR.contains(&mode)` made always true.

```text
vouched::tests::a_link_and_the_files_reached_through_it_are_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:140:5:
  left: ["a.toml", "d", "l.toml"]
 right: ["a.toml"]
vouched::tests::the_files_of_a_submodule_are_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:155:5:
  left: ["a.toml", "inner"]
 right: ["a.toml"]
test result: FAILED. 11 passed; 2 failed
```

## 4. A path in conflict: the tag, the stage and git's lists all left unasked

The stage alone (`Some("0")` made `Some(_)`) turns nothing red: an unmerged entry carries its own tag and git lists it as changed. With the faults of 1 and 2 planted beside it:

```text
vouched::tests::a_path_in_conflict_is_not_vouched_for panicked at mock/crates/mockspace-store/src/vouched_tests.rs:181:5:
assertion failed: vouched(&store).is_empty()
test result: FAILED. 8 passed; 5 failed
```

## 5. Confirmation: the bytes read kept without asking the store, and the store not comparing them

`mockspace-registry/src/index/mod.rs`, `Pass::keep`: `self.stores.confirm(&claims)?` made `vec![true; claims.len()]`.

```text
index::cases_tests::a_write_between_the_listing_and_the_read_keeps_nothing_under_the_listed_id panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:295:5:
rows read after the listing were kept under the listed id: ["k0::a", "k0::b", "k0::written", "k1::c"]
test result: FAILED. 25 passed; 1 failed
```

`vouched.rs`, `confirm`: `kind == Some("blob") && &rest[.. size] == *bytes` made `||`.

```text
vouched::tests::the_object_store_confirms_only_the_bytes_of_an_id panicked at mock/crates/mockspace-store/src/vouched_tests.rs:227:5:
  left: [true, true, false, false, true]
 right: [true, false, false, false, true]
test result: FAILED. 12 passed; 1 failed
```

## 6. One reading of the headers: a name folded for hyphens alone

`mockspace-registry/src/index/headers.rs`, `Headers::of`: `fold_name(n)` made `n.replace('-', "_")`, the fold the trunk's needle made.

```text
index::cases_tests::a_partial_load_takes_every_spelling_of_a_wanted_header_through_the_index_and_from_nothing panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:404:5:
assertion `left == right` failed: through the index
  left: ["k_zero::z0", "k_zero::z2", "k_zero::z3", "k_zero::z4", "k_zero::z6"]
 right: ["k_zero::z0", "k_zero::z1", "k_zero::z2", "k_zero::z3", "k_zero::z4", "k_zero::z5", "k_zero::z6"]
test result: FAILED. 25 passed; 1 failed

the_registry_through_a_kept_index_equals_the_registry_rebuilt_from_nothing panicked at mock/crates/mockspace-registry/tests/the_index_rebuilds_equal.rs:495:13:
seed 1, step 0, partial {"k_zero", "reference"} through the kept index:
test result: FAILED. 1 passed; 1 failed
```

## 7. At most once a call: the bytes of a pass not held

`Pass::load`: `if !self.bytes.contains_key(&path)` made always true.

```text
index::cases_tests::a_partial_load_reads_each_source_at_most_once_a_call panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:340:5:
a source read twice in one call: {"one.toml": 2, "two.toml": 2, "zero.toml": 2}
test result: FAILED. 25 passed; 1 failed
```

## 8. A file off the disk: the sources listed from git's index as well as the walk

`mockspace-registry/src/stores.rs`, `RegistryStores::sources`: every vouched `*.toml` the walk did not meet added as a source, with the fault of 1 planted and `ls-files -d` left unasked, which is how the first round listed its sources.

```text
index::cases_tests::a_skip_worktree_row_file_off_disk_is_absent_as_from_nothing panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:105:5:
  left: ["k0::a", "k0::b", "k1::c"]
 right: ["k0::b", "k1::c"]
test result: FAILED. 23 passed; 3 failed
```

With `ls-files -m` left unasked too:

```text
index::cases_tests::a_deleted_row_file_is_absent panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:117:5:
["k0::a", "k0::b", "k1::c"]
test result: FAILED. 0 passed; 1 failed
```

## 9. What the walk meets: the listing cut to the files git vouches for

`RegistryStores::files`: the walk's paths kept only where the default store vouches for them, which is the first round's tracked listing narrowed further.

```text
stores::tests::a_row_file_written_and_not_staged_is_read_by_load_registry_for panicked at mock/crates/mockspace-registry/src/stores_tests.rs:203:5:
  left: []
 right: ["ticket::written"]
append::tests::an_append_reads_a_row_file_written_and_not_staged panicked at mock/crates/mockspace-registry/src/append/tests.rs:275:64:
called `Result::unwrap()` on an `Err` value: "no row ticket::one"
index::cases_tests::an_untracked_row_file_is_read_and_kept_nowhere panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:53:5:
["k0::a", "k0::b", "k1::c"]
index::cases_tests::an_ignored_row_file_is_read_and_a_dot_directory_holds_no_source panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:189:5:
["k0::a", "k0::b", "k1::c"]
index::cases_tests::a_row_file_reached_through_a_link_is_read_and_kept_nowhere panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:134:5:
["k0::a", "k0::b", "k1::c"]
index::cases_tests::a_row_file_inside_a_submodule_is_read_and_kept_nowhere panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:149:5:
["k0::a", "k0::b", "k1::c"]
index::cases_tests::a_row_file_in_conflict_is_read_as_it_stands_and_kept_nowhere panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:173:9:
[]
test result: FAILED. 298 passed; 13 failed
```

The engine built from the same copy, `cargo test --test the_registry_is_read_once_a_run`:

```text
a_run_reads_a_row_file_written_and_not_staged panicked at tests/the_registry_is_read_once_a_run.rs:166:5:
the row missing its question was not read
a_query_reads_a_row_file_written_and_not_staged panicked at tests/the_registry_is_read_once_a_run.rs:181:5:
id      question
------  --------
first   a
test result: FAILED. 2 passed; 3 failed
```

## 10. One store a run: a fresh store opened on every ask

`src/lint/verdicts.rs`, `DiskVerdicts::for_run`: the store opened anew on each ask and put in the map over the one before.

```text
lint::verdicts::tests::a_run_opens_the_store_once_and_every_ask_after_gets_that_store panicked at src/lint/verdicts_tests.rs:481:9:
a second ask opened a second store
test result: FAILED. 0 passed; 1 failed
```

## 11. The count of loads, and what a store vouches for at all

`Pass::open`: `LOADS.fetch_add(1, ...)` made `fetch_add(0, ...)`. `of_dir` answering an empty set where it found no work tree and keeping no path, `of_commit` keeping no path.

```text
every_load_through_any_function_is_counted_once panicked at mock/crates/mockspace-registry/tests/every_load_is_counted.rs:43:5:
assertion `left == right` failed: load_registry_from
  left: 0
 right: 1

vouched::tests::a_directory_outside_any_work_tree_vouches_for_nothing panicked at mock/crates/mockspace-store/src/vouched_tests.rs:189:5:
  left: Some({})
 right: None
vouched::tests::a_commit_vouches_for_every_file_of_its_tree panicked at mock/crates/mockspace-store/src/vouched_tests.rs:203:5:
  left: []
 right: ["reg/a.toml", "reg/s/b.toml"]
vouched::tests::a_staged_unchanged_file_is_vouched_for_by_its_index_id panicked at mock/crates/mockspace-store/src/vouched_tests.rs:78:5:
  left: 0
 right: 1
index::cases_tests::a_mounted_ref_is_read_once_and_then_from_the_index panicked at mock/crates/mockspace-registry/src/index/cases_tests.rs:431:5:
assertion `left == right` failed: read 1 of 1 sources, 0 from the index
  left: (1, 0)
 right: (0, 1)
```

## What no run here shows

- `a_source_gone_between_the_listing_and_the_read_has_no_entry`: a source whose read gives nothing leaves the load before anything of it waits to be kept, and the store confirms no bytes against an id they are not, so no one fault planted keeps an entry of it. Its claim stands unshown.
- The registry's link, submodule and conflict cases stay green with every check of `of_dir` and the comparison of `confirm` taken out together: what they hold is held by the walk's listing, which section 9 turns red, and not by the vouching alone.
- `a_keeper_finding_an_entry_by_its_path_alone_breaks_the_law` holds that the law can fail at all; it is red only where the law passes a keeper it should not, and no fault was planted for that.
- `a_run_that_generates_loads_the_registry_once` and `a_run_that_lints_and_generates_loads_the_registry_once` are shown red in the note beside this one.
