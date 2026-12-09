# Source changelist: a run leaves in the tree only what it is for

**Date:** 2026-12-09
**Doc changelist:** `202612090640-kxqp_changelist.doc.lock.md`

Each change has a test that fails on the tree as it stands, shown failing before the change is made, and a mutant that puts the old behaviour back where the test does not name it.

## CHANGE: `src/autofix.rs`, `run_rustfmt`

Each staged file is formatted by its path: `rustfmt --quiet --config skip_children=true` is given the file, runs in the file's directory, and takes the edition flag as before. The path is what the repository's own configuration keys on, so a file its `rustfmt.toml` lists under `ignore`, and a generated file under `format_generated_files = false`, are left alone as they are by rustfmt itself; the text on standard input has no path and was formatted whatever the configuration said. `skip_children` makes a file the staged one declares with `mod` neither read nor written, and a declared module that is missing or does not parse is no fault of the staged file. It holds on the pinned toolchain, which is the one the tests run on. The result is `Ok` where every file was formatted, otherwise each refusal as the file it is about with the first line of what rustfmt said, after every file has been tried. The caller counts and names the refused files in one action line and counts as formatted the files of a group that were not refused.

Tests:
- `a_staged_file_does_not_format_the_files_it_declares`, in the unit tests of `autofix.rs`: a library file declaring a child module written under a different wrapping, `run_rustfmt` over the library file alone; the library file is formatted and the child's bytes are as they were. Fails today, where the child is rewritten.
- `the_commit_fixers_touch_only_the_staged_files`, in `tests/the_commit_fixers_touch_only_the_commit.rs`: a repository the test makes, with a `rustfmt.toml`, a manifest, a committed library file declaring a module and the module's file, both committed unformatted; the library file is edited and staged and `autofix::run` runs with the formatter on. `git status --porcelain` names the staged library file and nothing else, and the module's file is as committed. Fails today with the module's file listed as modified. A control in the same test: the staged file is formatted.
- `a_formatted_file_is_not_written`, in the same unit tests: a file that is already formatted keeps its modification time. It holds today and is the control that the new form writes only where the text differs.
- `a_file_the_config_ignores_is_left_alone` and `a_generated_file_is_left_alone_under_the_option`, in the same unit tests: a `rustfmt.toml` listing a file under `ignore`, and another with `format_generated_files = false` over a file carrying the generated marker; the file is as it was and a file beside it that the configuration does not cover is formatted. They fail on the form that hands rustfmt the text, where the file is formatted.
- `a_declared_module_that_is_missing_does_not_fail_the_file` and `a_declared_module_that_does_not_parse_does_not_fail_the_file`, in the same unit tests: the staged file is formatted and the result is `Ok`, the module as it was. They hold on the form that hands rustfmt the text and fail on a path given without `skip_children`, where the missing module is a refusal.
- `a_refused_file_is_counted_and_named_and_the_rest_are_formatted`, in the same unit tests: three staged files of one edition group, one of them refused; `run` says one file was refused and names it, counts the other two as formatted, names neither of them, and formats them. Fails where a refusal counts the whole group as skipped and names no file.
- The test of the refusal's reason also holds the refused file's name.
- The tests already there for the edition keep passing. The tests for the edition and the configuration do not by themselves show that the two forms read the same configuration, since neither names a file by path in a list; the tests above are the ones that do.

## CHANGE: `src/autofix.rs`, `run`

A staged file that also holds an unstaged edit is not given to the formatter, so its working copy is not rewritten and the commit records it as staged. Only the files that are staged whole are formatted and re-staged. The action line names the partly staged files, counts them, and says they were not formatted and not re-staged. Clippy is crate-level and rewrites the working copy of a partly staged `.rs` file in a package like any other, and the step that puts back files the commit does not carry puts back only files that were neither staged nor dirty before. So the working bytes of each partly staged `.rs` file are kept before clippy runs and written back after it where clippy changed them. Its working copy and its index are then as they were.

Tests, in the unit tests of `autofix.rs`:
- `a_partially_staged_file_clippy_would_fix_is_left_as_it_was`: a package the test makes, with a library file and a module file, both committed, both edited to a form clippy rewrites and staged, the library file edited again after staging; `run` with clippy on. The module file is fixed (the control, which shows clippy ran), and the library file keeps its working copy and its staged content byte for byte. Fails on the tree as it stood, where clippy rewrites the working copy.
- `a_partially_staged_file_is_not_formatted`: a repository the test makes with two committed files, both edited and staged unformatted, one edited again after staging; `run` with the formatter on. The file staged whole is formatted (the control), the partly staged one keeps its working copy and its staged content byte for byte, and an action line names it and says it was not formatted. Fails on the tree as it stood, where the working copy is rewritten.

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
- `a_test_name_narrows_and_filters`: a bare name makes `filtered()` and `narrowed()` true, and a value of a flag does not, whichever way the flag is written (`--features editor`, `--cargo-profile release` and `--cargo-profile=release`, `--profile release` and `--profile=release`, `-j 4`, `--partition count:1/2` and `--partition=hash:3/4`). The first fails today; the second holds today and is the control.

And in `tests/mock_test_names_leave_no_directory.rs`, over a repository the test makes, with the verb run as the executable runs it where nextest is installed (the test says so and passes where it is not): a first run is committed; then a run naming both of two tests of one member, which holds a third that no run names, first without `--full` and then with it, leaves `git status --porcelain` empty and no directory beside `default/`, and the first of them runs nothing, as a run with a filter after `--` does, while the second runs the two and not the third; a run naming the only test of another member, a name longer than a file name allows, leaves the same and prints no "could not keep" note. It fails today, with the member run again and a directory named for the names, and where the long name is concerned with the note.

## CHANGE: `src/bootstrap/shook.rs`, `test_shook_dir`

The helper is the name search in a pure function, `shook_dir_in(named, path)`, over the directory the variable `GIT_SHOOK_DIR` names and the entries of `PATH`, which the test helper calls with the process's values. The fixed absolute directory is gone from it, and from the two skip messages of `data_refs/hook_shook_tests.rs`, which name the variable and the `PATH` only. Where neither has the script the helper answers `None` and the tests that use it say so and skip, as they do.

Tests, in `shook_tests.rs`:
- `a_script_is_found_in_the_named_directory_and_on_the_path`: a directory the test makes with a `git-shook` file, offered as the name, then as a `PATH` entry; found both times. Holds today.
- `the_named_directory_is_taken_before_the_path`: a directory with a script offered as the name and another as the only `PATH` entry; the named one is the answer. Fails under a mutant that puts the entries of the `PATH` before the name, on any machine.
- `no_directory_is_searched_but_the_two_it_is_given`: with no name and a `PATH` that has no script, `shook_dir_in` answers `None`. Fails today on a machine that holds a copy at the fixed directory, and holds on one that does not: a fixed directory cannot be made inside a temporary one, so a mutant that puts one back into the search is not shown to fail on every machine.

## What the round leaves out

- A lockfile that `cargo deny` rewrites where one is tracked.
- The files clippy rewrites in a package, which the fixer already reverts through `git checkout`.
- Dropping the timings of a run narrowed by names from the flavour's history; they are kept as those of a run narrowed by `--` are.
