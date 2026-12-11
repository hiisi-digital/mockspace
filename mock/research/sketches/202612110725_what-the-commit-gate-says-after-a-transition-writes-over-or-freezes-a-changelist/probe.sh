#!/usr/bin/env nutshell
# What does the commit gate say of the tree a transition leaves, where the transition wrote one
# changelist over another, or renamed a changelist that had an uncommitted edit?
#
# Follows 202612110637_what-a-second-deprecation-and-an-unlock-leave-in-a-round, whose cases did not
# run the gate after the overwrite. Each case is a scratch repository under work/, with the engine
# binary given as the one argument; each step writes one file under out/, ending in its exit status.
# Machine paths are folded to <sketch> and <engine>. The body is plain bash and runs as
# `bash probe.sh <engine>` as well.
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

step() {
    local file="$1"
    shift
    {
        echo "\$ ${*}"
        "$@" 2>&1
        echo "exit: $?"
    } | fold >"$out/$file"
}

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

# 1. A second deprecation in DOC, staged as the engine prints it, then the commit lints.
r="$(repo second-deprecate)"
cl "$r" doc.md $'# doc changelist: first\n\n## A\nThe first text names `Alpha`.\n'
commit "$r" "doc changelist, first"
mock "$r" deprecate >/dev/null 2>&1
commit "$r" "deprecate the first"
cl "$r" doc.md $'# doc changelist: second\n\n## B\nThe second text names `Beta`.\n'
commit "$r" "doc changelist, second"
mock "$r" deprecate >/dev/null 2>&1
git -C "$r" add mock/design_rounds
show 10_staged_after_second_deprecate.out "$r"
step 11_commit_lints.out mock "$r" --lint-only --commit

# 2. An unlock in CLOSED with a doc changelist holding text unlocked beside the doc lock, the shape
#    `deprecate` and the seal lint send to `unlock`.
r="$(repo doc-stray-beside-doc-lock)"
printf '# doc changelist: the lock\n\n## L\nLocked design.\n' >"$r/mock/design_rounds/202601010000-abcd_changelist.doc.lock.md"
printf '# doc changelist: the stray\n\n## T\nStray design text.\n' >"$r/mock/design_rounds/202601010000-abcd_changelist.doc.md"
cl "$r" src.lock.md $'# src changelist: x\n\n## S\nBuilt.\n'
commit "$r" "CLOSED, with a doc stray"
step 20_deprecate_refuses_the_stray.out mock "$r" deprecate
step 21_unlock_with_a_doc_stray.out mock "$r" unlock
show 22_after_unlock_with_a_doc_stray.out "$r"

# 3. A deprecate in DOC while the doc changelist has an edit not committed, staged as printed, then
#    the commit lints.
r="$(repo deprecate-over-an-uncommitted-edit)"
cl "$r" doc.md $'# doc changelist: x\n\n## A\nCommitted.\n'
commit "$r" "doc changelist"
cl "$r" doc.md $'# doc changelist: x\n\n## A\nCommitted.\n\n## B\nNot committed.\n'
step 30_deprecate_over_an_uncommitted_edit.out mock "$r" deprecate
git -C "$r" add mock/design_rounds
show 31_staged.out "$r"
step 32_commit_lints.out mock "$r" --lint-only --commit
