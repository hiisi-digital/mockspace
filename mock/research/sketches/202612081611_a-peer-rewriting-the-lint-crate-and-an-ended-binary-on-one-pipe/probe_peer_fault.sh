#!/usr/bin/env bash
# The fault the round rests on, shown with the installed launcher over a fixture of the
# repository's own test-fixtures kind: a repository with a mock directory, one member whose test
# can be held open, and a lint file that declares no lint and carries one `#[test]`. Two
# worktrees of it, the first's lint test passing and the second's failing.
#
#   SCRATCH=<an empty directory> bash probe_peer_fault.sh
#
# Everything the probe builds goes under SCRATCH (the target directory, the build directory and
# so the store of generated lint crates, which sits under the target directory when one is set).
# Each probe writes out/<name>.out: the command, what it printed on both streams in order, and
# the exit code; and the key directory's owner and the lint files its `src/lib.rs` names, which
# is what says whose lints a test run would read there. Paths are cut as in common.sh.
set -u
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
scratch="${SCRATCH:?set SCRATCH to an empty directory}"
export CARGO_TARGET_DIR="$scratch/target"
export CARGO_BUILD_BUILD_DIR="$scratch/target"
export CARGO_INCREMENTAL=0
a="$scratch/fixture"
b="$scratch/fixture-second"

gitq() {
    GIT_AUTHOR_NAME=probe GIT_AUTHOR_EMAIL=probe@example.invalid \
        GIT_COMMITTER_NAME=probe GIT_COMMITTER_EMAIL=probe@example.invalid \
        git -C "$1" "${@:2}"
}

# the fixture: a repository, a remote name so the store key exists, one commit, a second worktree
mkdir -p "$a"
cp -R "$here/fixture/mock" "$a/mock"
mkdir -p "$a/mock/lints"
cp "$here/fixture/lints-a/probe_check.rs" "$a/mock/lints/probe_check.rs"
gitq "$a" init -q
gitq "$a" remote add origin ssh://git@example.invalid/o/probe-peer-fault.git
gitq "$a" add .
gitq "$a" commit -q -m one
gitq "$a" worktree add -q "$b" -b second
cp "$here/fixture/lints-b/probe_check.rs" "$b/mock/lints/probe_check.rs"

# what the key directory holds now: its owner and the lint files its crate names
key_state() {
    local d
    for d in "$CARGO_TARGET_DIR"/mockspace-lints/*/; do
        [ -f "$d/.owner" ] || continue
        echo "key directory owner: $(cat "$d/.owner")"
        echo "lint files its src/lib.rs names:"
        grep -o 'path = "[^"]*"' "$d/src/lib.rs"
    done
}

# run <name> <dir> <command...>: one launcher call, both streams on one pipe, then the key state
run() {
    local name="$1" dir="$2"
    shift 2
    local code
    {
        echo "\$ (cd ${dir#"$scratch"/} && $*)"
        (cd "$dir" && "$@" 2>&1)
        echo "exit=$?"
        key_state
        echo "copy of the crate in the worktree: $(ls "$dir/mock/target/mockspace-lints" 2>/dev/null | tr '\n' ' ')"
    } | cut_paths >"$out/$name.out"
}

# a test run held open until the driver releases it; $3 is what the driver does meanwhile
held() {
    local name="$1" dir="$2" meanwhile="$3"
    hold="$scratch/hold-$name"
    mkdir -p "$hold"
    (cd "$dir" && SKETCH_HOLD_DIR="$hold" cargo mock test --full >"$scratch/held.log" 2>&1; echo "exit=$?" >>"$scratch/held.log") &
    local pid=$!
    local n=0
    while [ ! -e "$hold/started" ] && [ "$n" -lt 900 ]; do
        sleep 1
        n=$((n + 1))
    done
    {
        echo "\$ (cd ${dir#"$scratch"/} && SKETCH_HOLD_DIR=<dir> cargo mock test --full)   [held open; meanwhile: $meanwhile]"
        echo "the member test said it started: $([ -e "$hold/started" ] && echo yes || echo no)"
    } >"$scratch/held.head"
    case "$meanwhile" in
        "a lint run in the second worktree")
            (cd "$b" && cargo mock --lint-only >"$scratch/meanwhile.log" 2>&1; echo "the second worktree's lint run: exit=$?" >>"$scratch/meanwhile.log")
            ;;
        *) : >"$scratch/meanwhile.log" ;;
    esac
    : >"$hold/release"
    wait "$pid"
    {
        cat "$scratch/held.head"
        cat "$scratch/meanwhile.log"
        echo "--- the held test run's output ---"
        cat "$scratch/held.log"
        key_state
    } | cut_paths >"$out/$name.out"
}

run 01_lint_run_in_the_first_worktree "$a" cargo mock --lint-only
run 02_lint_run_in_the_second_worktree "$b" cargo mock --lint-only
run 03_test_run_after_two_lint_runs "$a" cargo mock test --full
held 04_control_test_run_held_open_and_no_peer_writes "$a" "nothing"
held 05_test_run_held_open_while_a_peer_runs_a_lint_verb "$a" "a lint run in the second worktree"
