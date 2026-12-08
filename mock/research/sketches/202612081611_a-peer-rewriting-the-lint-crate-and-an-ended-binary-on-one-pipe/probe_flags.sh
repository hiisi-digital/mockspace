#!/usr/bin/env bash
# What each tool's own help prints for a flag whose value is optional, what each does with the
# attached short form of a valued flag, and what nextest does with its own words for stopping at
# a failure beside `--no-fail-fast`. The fixture is the first sketch's `shapes/`.
#
#   CARGO_TARGET_DIR=<dir> CARGO_INCREMENTAL=0 bash probe_flags.sh
#
# Each probe writes out/<name>.out: the command, standard output, standard error and the exit
# code, the streams apart.
set -u
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"

run() {
    local name="$1"
    shift
    local so se code
    so="$(mktemp)"
    se="$(mktemp)"
    (cd "$shapes" && "$@") >"$so" 2>"$se"
    code=$?
    {
        echo "\$ (cd shapes && $*)"
        echo "--- stdout ---"
        cut_paths <"$so"
        echo "--- stderr ---"
        cut_paths <"$se"
        echo "exit=$code"
    } >"$out/$name.out"
    rm -f "$so" "$se"
}

# the helps, whole
run 80_cargo_test_help cargo test --help
run 81_nextest_run_help cargo nextest run --help
run 82_nextest_list_help cargo nextest list --help

# the lines of each help that write a value in brackets, which is how an optional value is written
for tool in 80_cargo_test_help 81_nextest_run_help 82_nextest_list_help; do
    {
        echo "\$ grep -n '\\[<' out/$tool.out"
        grep -n '\[<' "$out/$tool.out"
    } >"$out/83_optional_values_in_${tool#*_}.out"
done

# a bare optional-value flag, then one followed by a flag, then one followed by a name
run 84_bare_test_flag_is_refused cargo test --offline --no-run --test
run 85_test_flag_then_a_flag cargo test --offline --no-run --test --no-fail-fast
run 86_test_flag_then_a_name cargo test --offline --no-run --test c_three
run 87_test_flag_with_equals cargo test --offline --no-run --test=c_three

# the attached short form of a valued flag, under cargo and under nextest
run 88_cargo_attached_jobs cargo test --offline --no-run -j2
run 89_cargo_attached_package cargo test --offline --no-run -pshapes-fixture
run 90_nextest_attached_package cargo nextest run --offline --test c_three --test d_exits -pshapes-fixture
run 91_nextest_attached_jobs cargo nextest run --offline --test c_three --test d_exits -j2
run 91b_nextest_with_the_target_with_no_harness_cannot_list cargo nextest run --offline --no-run -pshapes-fixture
run 92_cargo_short_equals cargo test --offline --no-run -j=2

# nextest's own words for stopping, alone and beside the one the verb gives; c_three aborts
# its middle test, d_exits passes
run 93_nextest_no_fail_fast_alone env SKETCH_SHAPE=abort cargo nextest run --offline --no-fail-fast --test c_three --test d_exits
run 94_nextest_fail_fast_alone env SKETCH_SHAPE=abort cargo nextest run --offline --fail-fast --test c_three --test d_exits
run 95_nextest_max_fail_alone env SKETCH_SHAPE=abort cargo nextest run --offline --max-fail 1 --test c_three --test d_exits
run 96_nextest_no_fail_fast_then_fail_fast env SKETCH_SHAPE=abort cargo nextest run --offline --no-fail-fast --fail-fast --test c_three --test d_exits
run 97_nextest_fail_fast_then_no_fail_fast env SKETCH_SHAPE=abort cargo nextest run --offline --fail-fast --no-fail-fast --test c_three --test d_exits
run 98_nextest_no_fail_fast_and_max_fail env SKETCH_SHAPE=abort cargo nextest run --offline --no-fail-fast --max-fail 1 --test c_three --test d_exits
run 99_cargo_test_fail_fast cargo test --offline --no-run --fail-fast
