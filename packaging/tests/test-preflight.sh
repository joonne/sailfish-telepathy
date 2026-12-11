#!/bin/sh

# Tests for preflight.sh against fixture repositories, a fixture tdlib-purple
# tarball and stand-in sfdk and pins.sh commands.

set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    printf 'FAIL: %s\n' "$1"
    failures=$((failures + 1))
}

# expect <name> <0|1 expected status> <text expected in the output, or "">
expect() {
    if [ "$status" -ne "$2" ]; then
        fail "$1 (status $status)"
        printf '%s\n' "$output" | sed 's/^/  | /'
    elif [ -n "$3" ] && ! printf '%s' "$output" | grep -q -- "$3"; then
        fail "$1 (no \"$3\" in output)"
        printf '%s\n' "$output" | sed 's/^/  | /'
    else
        printf 'ok: %s\n' "$1"
    fi
}

git_quiet() {
    git -c user.name=t -c user.email=t@example.invalid -c init.defaultBranch=main "$@" > /dev/null 2>&1
}

# repo <name>: a committed repository, pushed to a bare remote
repo() {
    git_quiet init --bare "$work/remotes/$1.git"
    git_quiet clone "$work/remotes/$1.git" "$work/$1"
    printf 'x\n' > "$work/$1/README"
    git_quiet -C "$work/$1" add README
    git_quiet -C "$work/$1" commit -m init
    git_quiet -C "$work/$1" push -u origin HEAD
}

repo sailfish-telepathy
repo telepathy-signal
root=$work/sailfish-telepathy

# tdlib-purple's pinned tarball, with the sample key as its CMake default
mkdir -p "$work/tarball/tdlib-purple-abc" "$root/packaging/tdlib-purple/rpm" "$root/meta"
printf 'set(API_ID 12345 CACHE STRING "API id")\n' > "$work/tarball/tdlib-purple-abc/CMakeLists.txt"
tar -czf "$root/packaging/tdlib-purple/rpm/abc.tar.gz" -C "$work/tarball" tdlib-purple-abc
printf 'tdlib-purple 0000 https://example.invalid/archive/abc.tar.gz\n' > "$root/packaging/sources.txt"
printf 'tg_api_id 67890\ntg_api_hash 0123456789abcdef0123456789abcdef\n' > "$root/packaging/tdlib-purple/defines.local"
# Untracked, as in the real repository.
printf 'packaging/sources.txt\npackaging/tdlib-purple/\nmeta/\n' > "$root/.git/info/exclude"

# shellcheck disable=SC2016 # the stub expands it when it runs
printf '#!/bin/sh\nexit "${FAKE_PINS_STATUS:-0}"\n' > "$root/meta/pins.sh"
mkdir -p "$work/bin"
cat > "$work/bin/sfdk" <<'STUB'
#!/bin/sh
[ "$*" = "tools target list" ] || exit 2
printf '%s\n' ${FAKE_TARGETS:-SailfishOS-5.2.0.22-aarch64 SailfishOS-5.2.0.22-aarch64-rust}
STUB
chmod +x "$root/meta/pins.sh" "$work/bin/sfdk"

# preflight_with_env: as preflight, passing FAKE_TARGETS and FAKE_PINS_STATUS
# set in front of the call (a POSIX shell keeps such assignments after a
# function call, so the callers reset them).
preflight_with_env() {
    preflight
    unset FAKE_TARGETS FAKE_PINS_STATUS
}

preflight() {
    status=0
    output=$(ROOT="$root" SIGNAL_REPO="$work/telepathy-signal" PATH="$work/bin:$PATH" \
        FAKE_TARGETS="${FAKE_TARGETS:-}" FAKE_PINS_STATUS="${FAKE_PINS_STATUS:-0}" \
        "$here/preflight.sh" 2>&1) || status=$?
}

preflight
expect "everything in order passes" 0 "preflight ok"

printf 'y\n' >> "$root/README"
preflight
expect "an uncommitted change stops the release" 1 "sailfish-telepathy: uncommitted changes"
git -C "$root" checkout -q README

printf 'y\n' >> "$work/telepathy-signal/README"
git_quiet -C "$work/telepathy-signal" commit -am more
preflight
expect "an unpushed commit stops the release" 1 "telepathy-signal: commits not pushed"
git_quiet -C "$work/telepathy-signal" push

defines=$root/packaging/tdlib-purple/defines.local
mv "$defines" "$work/defines.saved"
preflight
expect "a missing key stops the release" 1 "no Telegram key"
cp "$work/defines.saved" "$defines"

printf 'tg_api_id 12345\ntg_api_hash 0123456789abcdef0123456789abcdef\n' > "$defines"
preflight
expect "the sample key stops the release" 1 "is tdlib-purple's sample"
case "$output" in *12345*) fail "the key is not printed" ;; *) printf 'ok: the key is not printed\n' ;; esac
cp "$work/defines.saved" "$defines"

FAKE_TARGETS=SailfishOS-5.2.0.22-aarch64 preflight_with_env
expect "a missing SDK target stops the release" 1 "SailfishOS-5.2.0.22-aarch64-rust: no such SDK target"

FAKE_PINS_STATUS=1 preflight_with_env
expect "stale pins stop the release" 1 "stale"

# Every problem is reported, not only the first.
printf 'y\n' >> "$root/README"
FAKE_PINS_STATUS=1 preflight_with_env
expect "every problem is reported" 1 "uncommitted changes"
expect "every problem is reported (pins too)" 1 "stale"
git -C "$root" checkout -q README

[ "$failures" -eq 0 ] || { printf '%d failed\n' "$failures"; exit 1; }
