#!/usr/bin/env bash
# Whether two crates in two directories share the build of a git dependency and of a path
# dependency in one target directory, and what a copy of a crate costs when it carries the
# lock the first was resolved with and when it carries none.
#
# Everything is generated under a scratch directory made here and removed on exit: a git
# repository for the dependency (a local one, so no network is used), a path dependency, and
# consumer crates. The cargo home and the target directory are scratch too, so nothing is
# found there from an earlier run. Run from anywhere, one cargo command at a time:
#   bash probe_dependency_sharing.sh
# Each probe writes its command line, its output and its exit status to out/<name>.out, cut to
# the part inside the repository.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
top="$(git -C "$here" rev-parse --show-toplevel)"
rel="${here#"$top"/}"
out="$here/out"
mkdir -p "$out"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo-home" CARGO_TARGET_DIR="$tmp/target" CARGO_INCREMENTAL=0
mkdir -p "$CARGO_HOME"

cut_paths() { sed -e "s#$tmp#<scratch>#g" -e "s#$here#$rel#g"; }

# run <name> <dir> <command...>
run() {
    local name="$1" dir="$2"
    shift 2
    local all code
    all="$(mktemp)"
    (cd "$dir" && "$@") >"$all" 2>&1
    code=$?
    {
        echo "\$ (cd ${dir#"$tmp"/} && $*)"
        cut_paths <"$all"
        echo "exit=$code"
    } >"$out/$name.out"
    rm -f "$all"
}

# consumer <dir> <name> <dependency table line>
consumer() {
    mkdir -p "$1/src"
    printf '[workspace]\n\n[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[dependencies]\n%s\n' "$2" "$3" >"$1/Cargo.toml"
    printf 'pub fn f() -> u32 { depx::one() }\n' >"$1/src/lib.rs"
}

git_in() { git -C "$tmp/dep" -c user.name=probe -c user.email=probe@example.com -c commit.gpgsign=false "$@"; }

# the dependency, as a local git repository on branch main, and as a plain directory
mkdir -p "$tmp/dep/src" "$tmp/pathdep/src"
for d in dep pathdep; do
    printf '[package]\nname = "depx"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n' >"$tmp/$d/Cargo.toml"
    printf 'pub fn one() -> u32 { 1 }\n' >"$tmp/$d/src/lib.rs"
done
git init -q -b main "$tmp/dep"
git_in add Cargo.toml src
git_in commit -q -m "chore: first"

gitdep="depx = { git = \"file://$tmp/dep\", branch = \"main\" }"
consumer "$tmp/a" probe-a "$gitdep"
consumer "$tmp/b" probe-b "$gitdep"

# one git dependency, two directories, one target directory
run 60_git_dependency_first_directory "$tmp/a" cargo build
run 61_git_dependency_second_directory "$tmp/b" cargo build

# the dependency moves on; a copy that carries the first lock, and a copy that carries none
printf 'pub fn one() -> u32 { 2 }\n' >"$tmp/dep/src/lib.rs"
git_in add src
git_in commit -q -m "chore: second"
mkdir -p "$tmp/c/src" "$tmp/d/src"
cp "$tmp/a/Cargo.toml" "$tmp/a/Cargo.lock" "$tmp/c/"
cp "$tmp/a/src/lib.rs" "$tmp/c/src/"
cp "$tmp/a/Cargo.toml" "$tmp/d/"
cp "$tmp/a/src/lib.rs" "$tmp/d/src/"
sed -i 's/probe-a/probe-c/' "$tmp/c/Cargo.toml"
sed -i 's/probe-a/probe-d/' "$tmp/d/Cargo.toml"
sed -i 's/probe-a/probe-c/' "$tmp/c/Cargo.lock"
run 62_copy_with_the_first_lock "$tmp/c" cargo build
run 63_copy_with_no_lock "$tmp/d" cargo build

# one path dependency, two directories, one target directory
consumer "$tmp/e" probe-e "depx = { path = \"../pathdep\" }"
consumer "$tmp/f" probe-f "depx = { path = \"../pathdep\" }"
run 64_path_dependency_first_directory "$tmp/e" cargo build
run 65_path_dependency_second_directory "$tmp/f" cargo build
