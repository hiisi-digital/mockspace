#!/bin/bash
# run.sh <directory>: each mutant by each way of setting it, in a copy of the fixture made at
# <directory>, which is one no cargo configuration above it speaks for.
S=$(cd "$(dirname "$0")" && pwd); T=${1:?a directory to work in}
mkdir "$T" || exit 1
cp -r "$S/fixture/." "$T/"; cp -r "$S/wrappers" "$T/w"; cd "$T" || exit 1; T=$PWD
for m in probe-shared pm-open; do
    printf '[env]\nRUSTC_WRAPPER = { value = "%s", force = true }\n' "$T/w/$m" > "w/$m.wrapper.toml"
done
run() {
    RUSTC_WORKSPACE_WRAPPER="$T/w/$1" cargo test -p "${1%-*}" --config "$2" > out.log 2>&1
    printf '%-14s %-34s %s\n' "$1" "$3" "$(awk '/^test refused.*(ok|FAILED)$/' out.log | tail -1)"
}
cargo test -p probe -p pm 2>&1 | awk '/^test refused/'
run probe-shared w/probe-shared.flags.toml "rustflags"
run pm-open w/pm-open.flags.toml "rustflags"
run pm-open w/pm-open.wrapper.toml "wrapper, over a build"
rm -rf "$T"/target/tests; run pm-open w/pm-open.wrapper.toml "wrapper, tests/ cleared"
rm -rf "$T"/target/tests; run probe-shared w/probe-shared.wrapper.toml "wrapper, tests/ cleared"
echo "== with a build-dir in the configuration"
mkdir -p .cargo; printf '[build]\nbuild-dir = "%s"\n' "$T/kept" > .cargo/config.toml
rm -rf "$T"/target; cargo test -p pm 2>&1 | awk '/^test refused/'
rm -rf "$T"/target/tests; run pm-open w/pm-open.wrapper.toml "wrapper, tests/ cleared"
{ cat w/pm-open.wrapper.toml; printf 'CARGO_BUILD_BUILD_DIR = { value = "%s", force = true }\n' "$T/inner"; } > w/both.toml
rm -rf "$T"/target/tests; run pm-open w/both.toml "wrapper, a build-dir of its own"
RUSTC_WORKSPACE_WRAPPER="$T/w/pm-open" cargo nextest run -p pm --config w/both.toml 2>&1 | awk '/FAIL|PASS/' | sort -u | head -2
