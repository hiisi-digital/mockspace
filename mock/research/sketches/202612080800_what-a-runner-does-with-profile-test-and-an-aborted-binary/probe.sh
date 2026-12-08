#!/usr/bin/env bash
# What cargo test and cargo nextest do with a profile flag, a repeated --test and a
# test binary that aborts, and whether two crates in two directories share a
# dependency's build in one target directory.
#
# Run from anywhere with CARGO_TARGET_DIR set, one cargo command at a time:
#   CARGO_TARGET_DIR=<dir> CARGO_INCREMENTAL=0 bash probe.sh
# Each probe writes its command line, its output and its exit status to out/<name>.out.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/out"
mkdir -p "$out"

# run <name> <dir> <command...>
run() {
    local name="$1" dir="$2"
    shift 2
    {
        echo "\$ (cd ${dir#"$here"/} && $*)"
        (cd "$dir" && "$@")
        echo "exit=$?"
    } > "$out/$name.out" 2>&1
}

runner="$here/runner"

{
    cargo --version
    rustc --version
    cargo nextest --version | head -1
} > "$out/00_versions.out" 2>&1

# The control: nothing aborts, so both binaries report.
run 10_control_cargo_test "$runner" cargo test --offline
# The fault: the first binary aborts. Does it report, and does the second run?
run 11_abort_cargo_test "$runner" env SKETCH_ABORT=1 cargo test --offline
run 12_abort_cargo_test_no_fail_fast "$runner" env SKETCH_ABORT=1 cargo test --offline --no-fail-fast
# A --test with no value, and with one.
run 13_cargo_test_bare_test_flag "$runner" cargo test --offline --test
run 14_cargo_test_test_with_a_value "$runner" cargo test --offline --test b_passes

# The same under nextest.
run 20_control_nextest "$runner" cargo nextest run --offline
run 21_abort_nextest_no_fail_fast "$runner" env SKETCH_ABORT=1 cargo nextest run --offline --no-fail-fast
# The profile flag, in nextest's spelling and cargo's.
run 22_nextest_profile "$runner" cargo nextest run --offline --profile dev-nda
run 23_nextest_cargo_profile "$runner" cargo nextest run --offline --cargo-profile dev-nda
run 24_cargo_test_profile "$runner" cargo test --offline --profile dev-nda
run 25_nextest_list_cargo_profile "$runner" cargo nextest list --offline --cargo-profile dev-nda
run 26_nextest_list_profile "$runner" cargo nextest list --offline --profile dev-nda
# --test given twice, and with an equals sign.
run 27_nextest_test_twice "$runner" cargo nextest run --offline --test b_passes --test a_aborts
run 28_nextest_test_equals "$runner" cargo nextest run --offline --test=b_passes
run 29_cargo_test_test_twice "$runner" cargo test --offline --test b_passes --test a_aborts

# Two directories, one dependency, one target directory. The first build compiles
# the dependency; the second names it and compiles nothing of it; the control
# differs in a setting and compiles it again.
run 30_share_one "$here/share/one" cargo build --offline
run 31_share_two "$here/share/two" cargo build --offline
run 32_share_three_the_control "$here/share/three" cargo build --offline
