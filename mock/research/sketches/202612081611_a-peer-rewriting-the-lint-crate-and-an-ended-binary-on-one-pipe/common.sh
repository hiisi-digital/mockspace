#!/usr/bin/env bash
# Shared by the probes of this sketch. Sourced, never run.
#
# The fixture of the shapes of an ended binary is the first sketch's own, named below by its
# directory and rewritten by nothing here. Every output is cut to the part inside the repository,
# to the target directory's own name as `target`, and to `scratch` for the scratch directory
# the probes build their fixtures in; no path of the machine that ran them is kept.
#
# The machine's cargo configuration names a build directory apart from the target directory, so a
# probe sets both: CARGO_TARGET_DIR and CARGO_BUILD_BUILD_DIR to one scratch directory.
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
top="$(git -C "$here" rev-parse --show-toplevel)"
rel="${here#"$top"/}"
first="202612080800_what-a-runner-does-with-profile-test-and-an-aborted-binary"
shapes="$top/mock/research/sketches/$first/shapes"
out="$here/out"
mkdir -p "$out"

# cut_paths <text on stdin>: the machine's paths out of an output, one sed over the stream.
cut_paths() {
    sed -e "s#${shapes}#shapes#g" \
        -e "s#${here}#${rel}#g" \
        -e "s#${top}#.#g" \
        -e "s#${CARGO_TARGET_DIR:-/nonexistent-target}#target#g" \
        -e "s#${CARGO_BUILD_BUILD_DIR:-/nonexistent-build}#target#g" \
        -e "s#${SCRATCH:-/nonexistent-scratch}#scratch#g" \
        -e "s#${CARGO_HOME:-$HOME/.cargo}#cargo-home#g" \
        -e 's#`/[^`]*/\.cargo/config\.toml`#`.cargo/config.toml`#g' \
        -e "s#${HOME}#~#g"
}
