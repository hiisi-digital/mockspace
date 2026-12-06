#!/usr/bin/env nutshell
# Does cargo keep a branch dependency at the revision a lock pinned, when the manifest beside that
# lock is rewritten to name another revision of the crate that depends on the branch?
#
# Everything is made under work/, from local repositories and with a cargo home of its own, so the
# probe reaches no network and leaves nothing in the machine's cargo home. Each step writes one file
# under out/, ending in the step's exit status. Machine paths are folded to <sketch>.
#
#   nutshell probe.sh
set -u

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
toolchain="+nightly-2026-05-28"
work="$here/work"
out="$here/out"
rm -rf "$work" "$out"
mkdir -p "$work" "$out"
export CARGO_HOME="$work/cargo-home"
export CARGO_TARGET_DIR="$work/target"

fold() {
    sed -e "s|$here|<sketch>|g"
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

g() {
    git -C "$1" -c user.name=probe -c user.email=probe@example.invalid "${@:2}"
}

# commit <repo> <message>: commit the manifest and the source, print the commit.
commit() {
    g "$1" add Cargo.toml lib.rs
    g "$1" commit -q -m "$2"
    g "$1" rev-parse HEAD
}

manifest() {
    printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\n\n[lib]\npath = "lib.rs"\n%s' "$1" "$2"
}

# The branch dependency, as the lint pack's dependencies on the engine's repository are taken.
mkdir -p "$work/dep"
g "$work/dep" init -q -b dev
manifest dep "" >"$work/dep/Cargo.toml"
printf 'pub fn old() {}\n' >"$work/dep/lib.rs"
dep_first="$(commit "$work/dep" "dep: old")"

# The pack, which takes the dependency by branch.
mkdir -p "$work/pack"
g "$work/pack" init -q -b dev
manifest pack "
[dependencies]
dep = { git = \"file://$work/dep\", branch = \"dev\" }
" >"$work/pack/Cargo.toml"
printf 'pub fn call() { dep::old() }\n' >"$work/pack/lib.rs"
pack_first="$(commit "$work/pack" "pack: calls old")"

# The generated crate, which names the pack by rev, as the engine writes it.
generated() {
    mkdir -p "$1"
    printf '[workspace]\n\n' >"$1/Cargo.toml"
    manifest gen "
[dependencies]
pack = { git = \"file://$work/pack\", rev = \"$2\" }
" >>"$1/Cargo.toml"
    printf 'pub fn run() { pack::call() }\n' >"$1/lib.rs"
}

generated "$work/key" "$pack_first"
step 10_first_build.out cargo "$toolchain" check --quiet --manifest-path "$work/key/Cargo.toml"
step 11_first_lock_pins_dep.out grep -A2 '^name = "dep"' "$work/key/Cargo.lock"

# The branch moves on, and the pack's next revision needs what only the new tip has.
printf 'pub fn old() {}\npub fn new() {}\n' >"$work/dep/lib.rs"
dep_second="$(commit "$work/dep" "dep: new")"
printf 'pub fn call() { dep::new() }\n' >"$work/pack/lib.rs"
pack_second="$(commit "$work/pack" "pack: calls new")"
{
    echo "dep first:   $dep_first"
    echo "dep second:  $dep_second"
    echo "pack first:  $pack_first"
    echo "pack second: $pack_second"
} >"$out/00_revisions.out"

# The same directory, its manifest rewritten to the pack's next revision, its lock left in place.
generated "$work/key" "$pack_second"
step 20_rewritten_manifest_old_lock.out cargo "$toolchain" check --quiet --manifest-path "$work/key/Cargo.toml"
step 21_rewritten_lock_pins_dep.out grep -A2 '^name = "dep"' "$work/key/Cargo.lock"

# The control: the same manifest in a directory of its own, with no lock from before.
generated "$work/fresh" "$pack_second"
step 30_fresh_directory.out cargo "$toolchain" check --quiet --manifest-path "$work/fresh/Cargo.toml"
step 31_fresh_lock_pins_dep.out grep -A2 '^name = "dep"' "$work/fresh/Cargo.lock"

# The repair made by hand on the machine where this was seen.
step 40_update_the_old_lock.out cargo "$toolchain" update --quiet --manifest-path "$work/key/Cargo.toml"
step 41_rebuild_after_update.out cargo "$toolchain" check --quiet --manifest-path "$work/key/Cargo.toml"
step 42_updated_lock_pins_dep.out grep -A2 '^name = "dep"' "$work/key/Cargo.lock"
