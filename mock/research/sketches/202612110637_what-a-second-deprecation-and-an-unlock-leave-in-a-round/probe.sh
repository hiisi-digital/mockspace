#!/usr/bin/env nutshell
# What do `deprecate` and `unlock` leave in a round when a deprecated changelist of the same kind is
# already there, when a stray sits beside a lock, and when source is uncommitted at the unlock?
#
# Every case is a scratch repository under work/, with the engine binary given as the one argument,
# built from the tree under test. Each step writes one file under out/, ending in its exit status.
# Machine paths are folded to <sketch> and <engine>.
#
#   nutshell probe.sh <path to the mockspace binary>
set -u

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
engine="$1"
work="$here/work"
out="$here/out"
rm -rf "$work" "$out"
mkdir -p "$work" "$out"
export MOCKSPACE_NO_AUTO_ACTIVATE=1
export GIT_AUTHOR_NAME=probe GIT_AUTHOR_EMAIL=probe@example.invalid
export GIT_COMMITTER_NAME=probe GIT_COMMITTER_EMAIL=probe@example.invalid

fold() {
    sed -e "s|$here|<sketch>|g" -e "s|$engine|<engine>|g"
}

# step <file> <command...>: run it, keep stdout and stderr together, then the exit status.
step() {
    local file="$1"
    shift
    {
        echo "\$ ${*}"
        "$@" 2>&1
        echo "exit: $?"
    } | fold >"$out/$file"
}

# show <file> <repo>: the round's flat files, each with its text, and what git says changed.
show() {
    {
        for f in "$2"/mock/design_rounds/*; do
            echo "== $(basename "$f")"
            cat "$f"
        done
        echo "== git status --porcelain"
        git -C "$2" status --porcelain --untracked-files=all
    } | fold >"$out/$1"
}

# repo <name>: a repository with one crate under mock/crates and an empty design_rounds/.
repo() {
    local r="$work/$1"
    mkdir -p "$r/mock/design_rounds" "$r/mock/crates/x/src"
    git -C "$r" init -q -b dev
    printf '[workspace]\nmembers = ["crates/x"]\nresolver = "2"\n' >"$r/mock/Cargo.toml"
    printf '[package]\nname = "x"\nversion = "0.1.0"\nedition = "2021"\n' >"$r/mock/crates/x/Cargo.toml"
    printf '//! x\n' >"$r/mock/crates/x/src/lib.rs"
    printf '# x\n' >"$r/mock/crates/x/DESIGN.md.tmpl"
    echo "$r"
}

commit() {
    git -C "$1" add -A mock
    git -C "$1" commit -q -m "$2"
}

cl() {
    printf '%s' "$3" >"$1/mock/design_rounds/202601010000-abcd_changelist.$2"
}

mock() {
    local r="$1"
    shift
    "$engine" --dir "$r/mock" "$@"
}

# 1. Two deprecations of the doc changelist in the DOC phase, each committed.
r="$(repo two-deprecates)"
cl "$r" doc.md $'# doc changelist: first\n\n## A\nThe first text names `Alpha`.\n'
commit "$r" "doc changelist, first"
step 10_first_deprecate.out mock "$r" deprecate
commit "$r" "deprecate the first"
cl "$r" doc.md $'# doc changelist: second\n\n## B\nThe second text names `Beta`.\n'
commit "$r" "doc changelist, second"
step 11_second_deprecate.out mock "$r" deprecate
show 12_after_second_deprecate.out "$r"

# 2. Two unlocks in the IMPL phase, the src changelist rewritten between them.
r="$(repo two-unlocks)"
cl "$r" doc.lock.md $'# doc changelist: x\n\n## D\nThe design.\n'
cl "$r" src.md $'# src changelist: first plan\n\n## S1\nBuilds `One`.\n'
commit "$r" "IMPL, first src changelist"
step 20_first_unlock.out mock "$r" unlock
commit "$r" "unlock once"
step 21_relock_doc.out mock "$r" lock
commit "$r" "relock the doc"
cl "$r" src.md $'# src changelist: second plan\n\n## S2\nBuilds `Two`.\n'
commit "$r" "IMPL, second src changelist"
step 22_second_unlock.out mock "$r" unlock
show 23_after_second_unlock.out "$r"

# 3. One unlock in CLOSED with a src changelist that has text unlocked beside the src lock, which
#    the seal lint names and says `unlock` is the way out of.
r="$(repo stray-beside-lock)"
cl "$r" doc.lock.md $'# doc changelist: x\n\n## D\nThe design.\n'
printf '# src changelist: the lock\n\n## L\nLocked text.\n' >"$r/mock/design_rounds/202601010000-abcd_changelist.src.lock.md"
printf '# src changelist: the stray\n\n## T\nStray text with work in it.\n' >"$r/mock/design_rounds/202601010000-abcd_changelist.src.md"
commit "$r" "CLOSED, with a stray"
step 30_unlock_with_a_stray.out mock "$r" unlock
show 31_after_unlock_with_a_stray.out "$r"

# 4. An unlock in IMPL with source edited and not committed: a tracked file changed and an
#    untracked file added. Then the lints a commit runs, in the phase the unlock left.
r="$(repo unlock-over-uncommitted-source)"
cl "$r" doc.lock.md $'# doc changelist: x\n\n## D\nThe design.\n'
cl "$r" src.md $'# src changelist: x\n\n## S\nBuilds `Y` and `Z`.\n'
commit "$r" "IMPL"
printf '//! x\npub struct Y;\n' >"$r/mock/crates/x/src/lib.rs"
printf 'pub struct Z;\n' >"$r/mock/crates/x/src/z.rs"
step 40_unlock_over_uncommitted_source.out mock "$r" unlock
show 41_after_unlock_over_source.out "$r"
step 42_commit_lints_in_doc.out mock "$r" --lint-only --commit
# The design correction the unlock was for: the template edited and staged. Its commit runs the same
# lints, and the doc lock refuses while the template is not committed.
printf '# x\n\nCorrected.\n' >"$r/mock/crates/x/DESIGN.md.tmpl"
git -C "$r" add mock/crates/x/DESIGN.md.tmpl mock/design_rounds
step 43_commit_lints_over_the_staged_correction.out mock "$r" --lint-only --commit
step 44_doc_lock_before_the_correction_is_committed.out mock "$r" lock
