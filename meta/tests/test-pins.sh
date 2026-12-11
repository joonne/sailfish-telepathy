#!/bin/sh

# Tests for pins.sh against fixture specs in a temporary directory.

set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    printf 'FAIL: %s\n' "$1"
    failures=$((failures + 1))
}

# expect_eq <name> <expected> <actual>
expect_eq() {
    if [ "$2" = "$3" ]; then
        printf 'ok: %s\n' "$1"
    else
        fail "$1"
        printf '  expected: %s\n  actual:   %s\n' "$2" "$3"
    fi
}

# spec <path> <name> <version> <release>
spec() {
    mkdir -p "$(dirname "$work/$1")"
    printf 'Name:       %s\nVersion:    %s\nRelease:    %s\nSummary:    x\n' "$2" "$3" "$4" > "$work/$1"
}

pins() {
    ROOT="$work" PINS="$work/pins.txt" SPEC="$work/meta.spec" "$here/pins.sh" "$@"
}

# A package is pinned to its spec's exact version-release.
spec a/a.spec liba 1.2.3 4.5
printf 'messages a/a.spec liba liba-declarative\n' > "$work/pins.txt"
expect_eq "pins name each package at its spec's version-release" \
    "messages liba = 1.2.3-4.5
messages liba-declarative = 1.2.3-4.5" "$(pins --print)"

# A tag rpm would expand cannot be pinned from the text.
spec b/b.spec libb 1.0 '1%{?dist}'
printf 'telegram b/b.spec libb\n' > "$work/pins.txt"
if pins --print > /dev/null 2>&1; then fail "a macro in a version stops pinning"; else printf 'ok: a macro in a version stops pinning\n'; fi

# Nor can a spec without a version.
printf 'Name: libc\nRelease: 1\n' > "$work/c.spec"
printf 'telegram c.spec libc\n' > "$work/pins.txt"
if pins --print > /dev/null 2>&1; then fail "a missing version stops pinning"; else printf 'ok: a missing version stops pinning\n'; fi

# The meta spec's pins are rewritten between each group's markers.
spec a/a.spec liba 1.2.4 1
spec b/b.spec libb 2.0 3
printf 'messages a/a.spec liba\ntelegram b/b.spec libb\n' > "$work/pins.txt"
cat > "$work/meta.spec" <<'SPEC'
%package messages
Summary:    m
# pins messages
Requires:   liba = 1.2.3-1
# end pins

%package telegram
Summary:    t
Requires:   %{name}-messages = %{version}-%{release}
# pins telegram
# end pins
SPEC
pins --write
expect_eq "writing replaces only the pins between the markers" "%package messages
Summary:    m
# pins messages
Requires:   liba = 1.2.4-1
# end pins

%package telegram
Summary:    t
Requires:   %{name}-messages = %{version}-%{release}
# pins telegram
Requires:   libb = 2.0-3
# end pins" "$(cat "$work/meta.spec")"

# Checking passes on current pins and fails on stale ones, changing nothing.
if pins --check > /dev/null 2>&1; then printf 'ok: current pins pass the check\n'; else fail "current pins pass the check"; fi
spec b/b.spec libb 2.0 4
before=$(cat "$work/meta.spec")
if pins --check > /dev/null 2>&1; then fail "stale pins fail the check"; else printf 'ok: stale pins fail the check\n'; fi
expect_eq "checking leaves the spec alone" "$before" "$(cat "$work/meta.spec")"

[ "$failures" -eq 0 ] || { printf '%d failed\n' "$failures"; exit 1; }
