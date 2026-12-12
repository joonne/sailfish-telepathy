#!/bin/sh

# Tests for cached-build.sh against a fixture package and a stand-in build.sh
# that counts its runs.

set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    printf 'FAIL: %s\n' "$1"
    failures=$((failures + 1))
}

# check <name> <command...>
check() {
    name=$1
    shift
    if "$@"; then printf 'ok: %s\n' "$name"; else fail "$name"; fi
}

packaging=$work/packaging
cache=$work/cache
mkdir -p "$packaging/lib/rpm"
cp "$here/cached-build.sh" "$packaging/"
printf 'Version: 1\n' > "$packaging/lib/rpm/lib.spec"
printf 'tarball\n' > "$packaging/lib/rpm/lib.tar.gz"
# shellcheck disable=SC2016 # the stand-in expands them when it runs
printf '#!/bin/sh\nprintf "%%s %%s\\n" "$1" "$2" >> "%s/runs"\n[ -z "${FAKE_BUILD_FAILS:-}" ] || exit 1\nmkdir -p "%s/RPMS"\nprintf "built\\n" > "%s/RPMS/$1-devel-1.aarch64.rpm"\n' \
    "$work" "$packaging" "$packaging" > "$packaging/build.sh"
chmod +x "$packaging/build.sh"

runs() { if [ -f "$work/runs" ]; then wc -l < "$work/runs" | tr -d ' '; else echo 0; fi; }

"$packaging/cached-build.sh" "$cache" lib T > /dev/null
check "a first build runs build.sh with the target" [ "$(cat "$work/runs")" = "lib T" ]
check "its RPMs are kept in the cache" [ "$(find "$cache" -name "lib-devel-1.aarch64.rpm" | wc -l)" -eq 1 ]

rm -rf "$packaging/RPMS"
output=$("$packaging/cached-build.sh" "$cache" lib T)
check "the same inputs again do not build" [ "$(runs)" -eq 1 ]
check "they bring back the kept RPMs" [ -f "$packaging/RPMS/lib-devel-1.aarch64.rpm" ]
said=$(printf '%s' "$output" | grep -c reused || :)
check "and say so" [ "$said" -eq 1 ]

"$packaging/cached-build.sh" "$cache" lib U > /dev/null
check "another target builds" [ "$(runs)" -eq 2 ]

printf 'Version: 2\n' > "$packaging/lib/rpm/lib.spec"
"$packaging/cached-build.sh" "$cache" lib T > /dev/null
check "a changed spec builds" [ "$(runs)" -eq 3 ]

printf 'Patch0: x.patch\n' >> "$packaging/lib/rpm/lib.spec"
printf 'patch\n' > "$packaging/lib/rpm/x.patch"
rm -rf "$packaging/RPMS"
status=0
FAKE_BUILD_FAILS=1 "$packaging/cached-build.sh" "$cache" lib T > /dev/null 2>&1 || status=$?
check "a failed build fails" [ "$status" -ne 0 ]
"$packaging/cached-build.sh" "$cache" lib T > /dev/null
check "and keeps nothing to reuse" [ "$(runs)" -eq 5 ]

[ "$failures" -eq 0 ] || { printf '%s failed\n' "$failures"; exit 1; }
