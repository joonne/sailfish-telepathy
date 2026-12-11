#!/bin/sh

# Checks that a release can be built: every repository committed and pushed,
# the Telegram key set and not tdlib-purple's sample, the SDK targets
# present and the meta-packages' pins current. Reports every failure, then
# exits 1. Prints no key.
#
# Usage: packaging/preflight.sh

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=${ROOT:-$(dirname "$here")}
signal_repo=${SIGNAL_REPO:-$root/../telepathy-signal}
problems=0

problem() {
    printf 'error: %s\n' "$1" >&2
    problems=$((problems + 1))
}

# A release is built from what is committed and pushed, so that its
# manifest's commits name sources anyone can fetch.
for repo in "$root" "$signal_repo"; do
    name=$(basename "$(cd "$repo" && pwd)")
    if [ -n "$(git -C "$repo" status --porcelain)" ]; then
        problem "$name: uncommitted changes"
    fi
    if [ -n "$(git -C "$repo" rev-list '@{upstream}..HEAD' 2> /dev/null || echo none)" ]; then
        problem "$name: commits not pushed (or no upstream branch)"
    fi
done

# The Telegram key, from the untracked defines.local, must be set and must
# not be tdlib-purple's sample (its CMake default), which Telegram throttles.
defines=$root/packaging/tdlib-purple/defines.local
key_id=$(awk '$1 == "tg_api_id" { print $2 }' "$defines" 2> /dev/null || :)
key_hash=$(awk '$1 == "tg_api_hash" { print $2 }' "$defines" 2> /dev/null || :)
if [ -z "$key_id" ] || [ -z "$key_hash" ]; then
    problem "no Telegram key: set tg_api_id and tg_api_hash in $defines"
else
    url=$(awk '$1 == "tdlib-purple" { print $3; exit }' "$root/packaging/sources.txt")
    tarball=$root/packaging/tdlib-purple/rpm/${url##*/}
    if [ ! -f "$tarball" ]; then
        problem "tdlib-purple's tarball is missing: run packaging/fetch-sources.sh"
    else
        sample=$(tar -xzOf "$tarball" --wildcards '*/CMakeLists.txt' |
            sed -n 's/^set(API_ID \([0-9]*\) .*/\1/p' | head -n 1)
        if [ "$key_id" = "$sample" ]; then
            problem "the Telegram key in $defines is tdlib-purple's sample"
        fi
    fi
fi

# The toolchain is a prerequisite, not rebuilt: the plain target builds the
# C++ packages, the -rust one the Rust ones.
targets=$(sfdk tools target list 2> /dev/null | awk '{ print $1 }')
for target in ${TARGETS:-SailfishOS-5.2.0.22-aarch64 SailfishOS-5.2.0.22-aarch64-rust}; do
    if ! printf '%s\n' "$targets" | grep -qx "$target"; then
        problem "$target: no such SDK target"
    fi
done

if ! "$root/meta/pins.sh" --check > /dev/null 2>&1; then
    problem "the meta-packages' pins are stale: run meta/pins.sh --write"
fi

[ "$problems" -eq 0 ] || exit 1
echo "preflight ok"
