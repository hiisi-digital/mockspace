#!/usr/bin/env bash
# The shapes of a test binary that does not finish, each with the two streams on ONE pipe, as a
# verb that reads one stream sees them. The fixture is the first sketch's `shapes/`.
#
#   CARGO_TARGET_DIR=<dir> CARGO_INCREMENTAL=0 bash probe_one_pipe.sh
#
# Each probe writes three files under out/:
#   <name>.pipe  what cargo wrote, standard output and standard error on one pipe, nothing added
#   <name>.cmd   the command line
#   <name>.exit  cargo's exit code
# so the `.pipe` file is a fixture as written: it has no header and no footer.
set -u
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"

# pipe <name> <command...>: run in the fixture, both descriptors the same pipe into the cutter.
pipe() {
    local name="$1"
    shift
    local code
    (cd "$shapes" && "$@" 2>&1) | cut_paths >"$out/$name.pipe"
    code="${PIPESTATUS[0]}"
    echo "$* 2>&1" | cut_paths >"$out/$name.cmd"
    echo "$code" >"$out/$name.exit"
}

# one target at a time
pipe 70_one_of_three_aborts env SKETCH_SHAPE=abort cargo test --offline --no-fail-fast --test c_three
pipe 71_three_pass env cargo test --offline --no-fail-fast --test c_three
pipe 72_exit_with_code_zero env SKETCH_EXIT=0 cargo test --offline --no-fail-fast --test d_exits
pipe 73_exit_with_code_three env SKETCH_EXIT=3 cargo test --offline --no-fail-fast --test d_exits
pipe 74_no_harness_passes env cargo test --offline --no-fail-fast --test e_noharness
pipe 75_no_harness_aborts env SKETCH_SHAPE=abort-noharness cargo test --offline --no-fail-fast --test e_noharness

# every target at once, so a section is told from the next by its `Running` line
pipe 76_all_targets_one_of_three_aborts env SKETCH_SHAPE=abort cargo test --offline --no-fail-fast
pipe 77_all_targets_exit_with_code_zero env SKETCH_EXIT=0 cargo test --offline --no-fail-fast
pipe 78_all_targets_exit_with_code_three env SKETCH_EXIT=3 cargo test --offline --no-fail-fast
pipe 79_all_targets_no_harness_aborts env SKETCH_SHAPE=abort-noharness cargo test --offline --no-fail-fast
