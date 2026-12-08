#!/usr/bin/env bash
# Where nextest's own profile is chosen, if not by --profile. A second script,
# so that probe.sh is not run again over the builds it shows being made.
#
#   CARGO_TARGET_DIR=<dir> CARGO_INCREMENTAL=0 bash probe_nextest_profile.sh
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

run 33_nextest_short_p "$runner" cargo nextest run --offline -P dev-nda
run 34_nextest_profile_in_the_environment "$runner" env NEXTEST_PROFILE=dev-nda cargo nextest run --offline
run 35_nextest_help_names_its_profile_flags "$runner" bash -c 'cargo nextest run --help | grep -i -- "profile"'
