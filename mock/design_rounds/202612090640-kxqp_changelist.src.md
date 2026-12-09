# Source changelist: a run leaves in the tree only what it is for

**Date:** 2026-12-09
**Doc changelist:** `202612090640-kxqp_changelist.doc.lock.md`

Each change has a test that fails on the tree as it stands, shown failing before the change is made, and a mutant that puts the old behaviour back where the test does not name it.

## CHANGE: `src/autofix.rs`, `run_rustfmt`

Each staged file is formatted from its own text: `rustfmt --emit stdout --quiet` is given the file on its standard input, runs in the file's directory so the configuration is found from there, takes the edition flag as before, and the output replaces the file where it differs. A file the staged one declares with `mod` is neither read nor written. The function keeps its signature and the meaning of its result: `Ok` where every file was formatted, otherwise the first line of the first refusal, after every file has been tried.

Tests:
- `a_staged_file_does_not_format_the_files_it_declares`, in the unit tests of `autofix.rs`: a library file declaring a child module written under a different wrapping, `run_rustfmt` over the library file alone; the library file is formatted and the child's bytes are as they were. Fails today, where the child is rewritten.
- `the_commit_fixers_touch_only_the_staged_files`, in `tests/the_commit_fixers_touch_only_the_commit.rs`: a repository the test makes, with a `rustfmt.toml`, a manifest, a committed library file declaring a module and the module's file, both committed unformatted; the library file is edited and staged and `autofix::run` runs with the formatter on. `git status --porcelain` names the staged library file and nothing else, and the module's file is as committed. Fails today with the module's file listed as modified. A control in the same test: the staged file is formatted.
- `a_formatted_file_is_not_written`, in the same unit tests: a file that is already formatted keeps its modification time. It holds today and is the control that the new form writes only where the text differs.
- The tests already there for the edition, the refusal's reason and the configuration keep passing: they are the control that the stdin form reads the same configuration and refuses the same source.

## CHANGE: `src/deny.rs`, `run_deny_with`

The function notes whether `Cargo.lock` stands in the root before it runs the check, and removes the file afterwards where it did not stand before and does after, on a pass and on a failure alike. A lockfile that stood is left as the check left it. The removal is the whole of it: no other path is read or written.

Tests, in `src/deny_lock_tests.rs`, each with a stand-in `cargo` that writes a `Cargo.lock` into its working directory as cargo-deny does:
- `a_lockfile_the_check_created_is_removed`: over a repository the test makes, with the root's manifest committed, a pass leaves `git status --porcelain` empty. Fails today with `?? Cargo.lock`.
- `a_lockfile_a_failed_check_created_is_removed`: the same with the stand-in exiting non-zero, and the error text unchanged. Fails today.
- `a_lockfile_that_stood_is_left_as_the_check_left_it`: a committed lockfile stays, and so do the bytes the stand-in wrote over it. Holds today; shown to fail by a mutant that removes the file whether or not it stood.

## CHANGE: `src/suite/args.rs`, `Invocation`

A word of `passed` that is no flag and no flag's value is a test name filter, read from `passed` by the table's own splitting of it, so `passed` still carries every word as written and is forwarded as before. Three readers change:
- `flavour` leaves the names out, as it leaves out the partition.
- `filtered` is true where a name is present, beside the filterset and the words after `--`.
- `narrowed` is true where a name is present.

Tests, in the unit tests of `args.rs`:
- `a_test_name_is_no_part_of_the_flavour`: runs with names, with one name and with a name beside a feature flag have the flavour of the same run without them. Fails today.
- `a_test_name_narrows_and_filters`: a bare name makes `filtered()` and `narrowed()` true, and a value of a flag does not (`--features editor`, `--cargo-profile release`, `-j 4`). The first fails today; the second holds today and is the control.
- `a_flag_value_is_not_taken_for_a_name`: every spelling of the profile and a partition leave no name.

And in `tests/mock_test_names_leave_no_directory.rs`, over a repository the test makes, with the verb run as the executable runs it where nextest is installed (the test says so and passes where it is not): a first run is committed; then a run naming both tests of one member, first without `--full` and then with it, leaves `git status --porcelain` empty and no directory beside `default/`, and the first of them runs nothing, as a run with a filter after `--` does; a run naming the only test of another member, a name longer than a file name allows, leaves the same and prints no "could not keep" note. It fails today, with the member run again and a directory named for the names, and where the long name is concerned with the note.

## CHANGE: `src/bootstrap/shook.rs`, `test_shook_dir`

The helper is the name search in a pure function, `shook_dir_in(named, path)`, over the directory the variable `GIT_SHOOK_DIR` names and the entries of `PATH`, which the test helper calls with the process's values. The fixed absolute directory is gone from it, and from the two skip messages of `data_refs/hook_shook_tests.rs`, which name the variable and the `PATH` only. Where neither has the script the helper answers `None` and the tests that use it say so and skip, as they do.

Tests, in `shook_tests.rs`:
- `a_script_is_found_in_the_named_directory_and_on_the_path`: a directory the test makes with a `git-shook` file, offered as the name, then as a `PATH` entry; found both times. Holds today.
- `no_directory_is_searched_but_the_two_it_is_given`: with no name and a `PATH` that has no script, `shook_dir_in` answers `None`, whatever the machine holds. Fails today on a machine that holds a copy at the fixed directory; shown to fail on any machine by a mutant that puts a fixed directory back into the search.

## What the round leaves out

- A lockfile that `cargo deny` rewrites where one is tracked.
- The files clippy rewrites in a package, which the fixer already reverts through `git checkout`.
- Dropping the timings of a run narrowed by names from the flavour's history; they are kept as those of a run narrowed by `--` are.
