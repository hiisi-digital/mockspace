#!/usr/bin/env bash
# How a test binary that does not finish shows up on each stream, for cargo test, for
# libtest's own event output and for cargo nextest, over the fixture in shapes/.
#
# Run from anywhere with CARGO_TARGET_DIR set, one cargo command at a time:
#   CARGO_TARGET_DIR=<dir> CARGO_INCREMENTAL=0 bash probe_abort_shapes.sh
# Each probe writes its command line, its standard output, its standard error and its exit
# status to out/<name>.out, the two streams apart as `mock bench test` captures them.
# Outputs are cut to the part inside the repository and to the target directory's own name.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
top="$(git -C "$here" rev-parse --show-toplevel)"
rel="${here#"$top"/}"
out="$here/out"
mkdir -p "$out"
tgt="${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"

cut_paths() { sed -e "s#$here#$rel#g" -e "s#$tgt#target#g"; }

# run <name> <command...>   (run in shapes/)
run() {
    local name="$1"
    shift
    local so se code
    so="$(mktemp)"
    se="$(mktemp)"
    (cd "$here/shapes" && "$@") >"$so" 2>"$se"
    code=$?
    {
        echo "\$ (cd $rel/shapes && $*)"
        echo "--- stdout ---"
        cut_paths <"$so"
        echo "--- stderr ---"
        cut_paths <"$se"
        echo "exit=$code"
    } >"$out/$name.out"
    rm -f "$so" "$se"
}

# runm <name> <command...>: the two streams on one pipe, in the order they were written
runm() {
    local name="$1"
    shift
    local all code
    all="$(mktemp)"
    (cd "$here/shapes" && "$@") >"$all" 2>&1
    code=$?
    {
        echo "\$ (cd $rel/shapes && $* 2>&1)"
        cut_paths <"$all"
        echo "exit=$code"
    } >"$out/$name.out"
    rm -f "$all"
}

# every target at once on one pipe, as a verb that reads one stream sees it
runm 56_all_targets_one_aborts_one_stream env SKETCH_SHAPE=abort cargo test --offline --no-fail-fast
runm 57_all_targets_noharness_aborts_one_stream env SKETCH_SHAPE=abort-noharness cargo test --offline --no-fail-fast

# a flag given twice, as a caller who passes `--no-fail-fast` meets when the verb gives it too
run 48_no_fail_fast_twice_cargo_test env cargo test --offline --no-fail-fast --no-fail-fast --test c_three
run 49_no_fail_fast_twice_nextest env cargo nextest run --offline --no-fail-fast --no-fail-fast --test c_three

# cargo test: three tests, one aborting; and the control
run 40_three_tests_one_aborts_cargo_test env SKETCH_SHAPE=abort cargo test --offline --no-fail-fast --test c_three
run 41_three_tests_control_cargo_test env cargo test --offline --no-fail-fast --test c_three
# a test that ends the binary with an exit code of its own
run 42_exit_zero_cargo_test env SKETCH_EXIT=0 cargo test --offline --no-fail-fast --test d_exits
run 43_exit_three_cargo_test env SKETCH_EXIT=3 cargo test --offline --no-fail-fast --test d_exits
# a target with no libtest harness
run 44_noharness_control_cargo_test env cargo test --offline --no-fail-fast --test e_noharness
run 45_noharness_abort_cargo_test env SKETCH_SHAPE=abort-noharness cargo test --offline --no-fail-fast --test e_noharness
# libtest's own event output
run 46_three_tests_one_aborts_libtest_json env SKETCH_SHAPE=abort cargo test --offline --no-fail-fast --test c_three -- -Z unstable-options --format json
run 47_three_tests_control_libtest_json env cargo test --offline --no-fail-fast --test c_three -- -Z unstable-options --format json
# cargo nextest over the same targets
run 50_three_tests_one_aborts_nextest env SKETCH_SHAPE=abort cargo nextest run --offline --no-fail-fast --test c_three
run 51_exit_zero_nextest env SKETCH_EXIT=0 cargo nextest run --offline --no-fail-fast --test d_exits
run 52_exit_three_nextest env SKETCH_EXIT=3 cargo nextest run --offline --no-fail-fast --test d_exits
run 53_noharness_control_nextest env cargo nextest run --offline --no-fail-fast --test e_noharness
run 54_noharness_abort_nextest env SKETCH_SHAPE=abort-noharness cargo nextest run --offline --no-fail-fast --test e_noharness
run 55_three_tests_one_aborts_nextest_json env NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 SKETCH_SHAPE=abort cargo nextest run --offline --no-fail-fast --test c_three --message-format libtest-json
