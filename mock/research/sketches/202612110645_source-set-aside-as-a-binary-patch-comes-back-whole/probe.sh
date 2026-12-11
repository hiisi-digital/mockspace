#!/usr/bin/env nutshell
# Can uncommitted source, tracked edits and untracked files alike, be set aside as one binary patch
# file, the tree put back to HEAD by applying that patch in reverse, and the source brought back
# whole later by applying it forward with a three-way merge, including after a commit that changed
# another file and after one that changed the same line?
#
# Git only, in scratch repositories under work/. Each step writes one file under out/, ending in its
# exit status. Machine paths are folded to <sketch>.
#
#   nutshell probe.sh
set -u

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
work="$here/work"
out="$here/out"
rm -rf "$work" "$out"
mkdir -p "$work" "$out"
export GIT_AUTHOR_NAME=probe GIT_AUTHOR_EMAIL=probe@example.invalid
export GIT_COMMITTER_NAME=probe GIT_COMMITTER_EMAIL=probe@example.invalid

fold() {
    sed -e "s|$here|<sketch>|g"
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

# state <file> <repo>: git status, then every source file with its mode and text.
state() {
    {
        echo "== git status --porcelain"
        git -C "$2" status --porcelain --untracked-files=all
        for f in $(cd "$2" && find mock/crates -type f | sort); do
            echo "== $f $(stat -c %a "$2/$f")"
            if [ "${f##*.}" = bin ]; then od -An -tx1 "$2/$f"; else cat "$2/$f"; fi
        done
    } | fold >"$out/$1"
}

# A repository at IMPL with source edited and not committed: a tracked file changed, an untracked
# text file, an untracked executable script, an untracked binary file, and an ignored file that
# must not be taken.
fresh() {
    local r="$work/$1"
    mkdir -p "$r/mock/crates/x/src" "$r/mock/design_rounds"
    git -C "$r" init -q -b dev
    printf 'target/\n' >"$r/.gitignore"
    printf 'one\ntwo\nthree\n' >"$r/mock/crates/x/src/lib.rs"
    printf '# x\n' >"$r/mock/crates/x/DESIGN.md.tmpl"
    git -C "$r" add .gitignore mock
    git -C "$r" commit -q -m base
    printf 'one\nTWO EDITED\nthree\n' >"$r/mock/crates/x/src/lib.rs"
    printf 'pub struct New;\n' >"$r/mock/crates/x/src/new.rs"
    printf '#!/bin/sh\necho run\n' >"$r/mock/crates/x/run.sh"
    chmod 755 "$r/mock/crates/x/run.sh"
    printf '\000\001\002\377' >"$r/mock/crates/x/blob.bin"
    mkdir -p "$r/mock/crates/x/target"
    printf 'built\n' >"$r/mock/crates/x/target/ignored.txt"
    echo "$r"
}

# park <repo>: the diff of mock/crates from HEAD to the working tree, untracked files included and
# ignored ones not, written as a binary patch into design_rounds/, through a temporary index so the
# real one is not touched. Then the patch applied in reverse, which puts the tree back to HEAD.
park() {
    local r="$1" idx="$work/index.$$"
    cp "$r/.git/index" "$idx"
    GIT_INDEX_FILE="$idx" git -C "$r" add -A -- mock/crates
    local tree
    tree="$(GIT_INDEX_FILE="$idx" git -C "$r" write-tree)"
    rm -f "$idx"
    git -C "$r" diff --binary --full-index HEAD "$tree" -- mock/crates >"$r/mock/design_rounds/r_parked.1.patch"
    git -C "$r" apply -R --binary "$r/mock/design_rounds/r_parked.1.patch"
}

# 1. Park, and what the tree and the index hold after it.
r="$(fresh park-and-back)"
git -C "$r" diff --cached --name-only >"$work/index-before"
step 10_park.out park "$r"
cp "$r/mock/design_rounds/r_parked.1.patch" "$out/11_the_patch.out"
state 12_tree_after_park.out "$r"
{
    echo "== index before"
    cat "$work/index-before"
    echo "== index after"
    git -C "$r" diff --cached --name-only
} >"$out/13_index_untouched.out"

# 2. The patch committed with the round, then taken back on a clean tree.
git -C "$r" add mock/design_rounds/r_parked.1.patch
git -C "$r" commit -q -m "park"
step 20_take_back.out git -C "$r" apply --3way --binary mock/design_rounds/r_parked.1.patch
state 21_tree_after_take_back.out "$r"

# 2b. The same, taken back by a plain apply where it applies: tracked edits come back unstaged and
#     new files untracked, as they were before the park.
r="$(fresh park-and-back-plain)"
park "$r"
git -C "$r" add mock/design_rounds/r_parked.1.patch
git -C "$r" commit -q -m "park"
step 22_take_back_plain.out git -C "$r" apply --binary mock/design_rounds/r_parked.1.patch
state 23_tree_after_plain_take_back.out "$r"

# 3. Taken back after a commit that changed another file (a design template).
r="$(fresh other-file-moved)"
park "$r"
git -C "$r" add mock/design_rounds/r_parked.1.patch
git -C "$r" commit -q -m "park"
printf '# x\n\nCorrected.\n' >"$r/mock/crates/x/DESIGN.md.tmpl"
git -C "$r" commit -q -am "design corrected"
step 30_take_back_after_another_file_moved.out git -C "$r" apply --3way --binary mock/design_rounds/r_parked.1.patch
state 31_tree.out "$r"

# 4. Taken back after a commit that changed the same line of a parked file, as a merge from the
#    trunk can while the round is in its design window.
r="$(fresh same-line-moved)"
park "$r"
git -C "$r" add mock/design_rounds/r_parked.1.patch
git -C "$r" commit -q -m "park"
printf 'one\nTWO FROM THE TRUNK\nthree\n' >"$r/mock/crates/x/src/lib.rs"
git -C "$r" commit -q -am "trunk changed the line"
step 40_plain_apply_over_the_same_line.out git -C "$r" apply --check --binary mock/design_rounds/r_parked.1.patch
step 41_take_back_over_the_same_line.out git -C "$r" apply --3way --binary mock/design_rounds/r_parked.1.patch
state 42_tree.out "$r"

# 5. The check that can fail: a patch that does not match the tree is refused in reverse, so a park
#    whose patch was written wrong puts nothing back and says so.
r="$(fresh reverse-refused)"
cp "$work/park-and-back/mock/design_rounds/r_parked.1.patch" "$work/other.patch"
printf 'one\nSOMETHING ELSE\nthree\n' >"$r/mock/crates/x/src/lib.rs"
step 50_reverse_of_a_patch_that_does_not_match.out git -C "$r" apply -R --check --binary "$work/other.patch"
