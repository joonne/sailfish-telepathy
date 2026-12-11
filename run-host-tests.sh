#!/bin/sh

# Runs the test suites that run on this computer, not in an RPM build:
# signal-register's (they need a dbus-daemon), telepathy-signal's Rust back
# end (cross-built tests would need an emulator), from a telepathy-signal
# checkout next to this one, and the meta-packages' pins (they read the specs
# of both repositories). The RPM builds run every other suite in %check.
#
# Usage: ./run-host-tests.sh

set -eu

here=$(cd "$(dirname "$0")" && pwd)
backend="$here/../telepathy-signal/backend"

echo "== signal-register"
(cd "$here/signal-register" && cargo test --quiet)

if [ -d "$backend" ]; then
    echo "== telepathy-signal back end"
    (cd "$backend" && cargo test --quiet && cargo test --quiet --features scripted --test scripted)
else
    printf 'error: no telepathy-signal checkout at %s\n' "$backend" >&2
    exit 1
fi

echo "== meta-package pins"
"$here/meta/tests/test-pins.sh"
"$here/meta/tests/test-uninstall.sh"
"$here/meta/pins.sh" --check
