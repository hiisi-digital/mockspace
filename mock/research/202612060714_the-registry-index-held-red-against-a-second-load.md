# The registry read once a run, held red against a second load

Beside `202612060714_the-registry-index-what-the-trunk-holds.md`. The root test `tests/the_registry_is_read_once_a_run.rs` counts every load a run makes, through whichever function, by the count the registry crate keeps and the engine says when a run ends. To show the test fails when a run loads twice, a copy of the tree at the commit that added it was made outside the repository, one load planted before the run's own in `src/entry/dispatch.rs`, and the test run there with `cargo test --test the_registry_is_read_once_a_run --no-fail-fast`:

```diff
     // documents writes a registry file.
+    // planted: a second load of the registry in the run
+    let _ = registry::load_registry_for(&cfg);
     let registry = match registry::load_for_run(&cfg, &pack.identity) {
```

The planted load goes through `load_registry_for`, which prints nothing, and the count still moves. The last lines of that run, the stack trace left out:

```text
thread 'a_second_run_over_an_unchanged_tree_reads_no_source_and_a_changed_file_is_read' (23462) panicked at tests/the_registry_is_read_once_a_run.rs:107:5:
assertion `left == right` failed: --- autofix: re-staged 4 file(s) after fixers ---
--- cargo check skipped (lint-only mode) ---
--- parsing crates ---
--- registry index: read 2 of 2 sources, 0 from the index ---
--- running lints ---
--- registry ---
  generated 2 schema files
  2 rows across 1 namespaces
  scope: infra (repo lints only)
  all repo lints passed
--- lint-only mode, skipping generation ---
--- registry loads this run: 2 ---

  left: 2
 right: 1

failures:
    a_run_that_generates_loads_the_registry_once
    a_run_that_lints_and_generates_loads_the_registry_once
    a_second_run_over_an_unchanged_tree_reads_no_source_and_a_changed_file_is_read

test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.28s
```

The two that pass read a row file written and not staged, which a second load does not change. The same test on the tree without the plant passes all five.
