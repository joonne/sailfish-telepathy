#!/bin/sh
# Runs the built unit tests on a private session bus with a throwaway accounts
# database, as libaccounts needs both.
# Usage: run-tests.sh <bus-config> <test-name>...  (from the source tree)

[ "$#" -ge 2 ] || { printf 'usage: %s <bus-config> <test-name>...\n' "$0" >&2; exit 2; }
config=$1
shift
top=$(pwd)
tmp=$(mktemp -d)
export ACCOUNTS="$tmp" AG_PROVIDERS="$top/tests" AG_SERVICES="$top/tests" AG_SERVICE_TYPES="$top/tests"
export LD_LIBRARY_PATH="$top/src/lib" QT_QPA_PLATFORM=minimal
rc=0
for t in "$@"; do
    (cd "tests/tst_$t" && dbus-run-session --config-file="$config" -- "./tst_$t") || rc=1
done
rm -rf "$tmp"
exit $rc
