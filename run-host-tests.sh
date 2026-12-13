#!/bin/sh

# Runs the test suites that run on this computer, not in an RPM build:
# signal-register's (they need a dbus-daemon), telepathy-signal's Rust back
# end (cross-built tests would need an emulator), from a telepathy-signal
# checkout next to this one, the meta-packages' pins (they read the specs
# of both repositories) and the uninstaller, the release manifest and
# preflight checks, and shellcheck and ruff over the scripts. The RPM builds run every other suite in %check.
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

echo "== shell scripts"
command -v shellcheck > /dev/null || { echo "error: needs shellcheck: uv tool install shellcheck-py" >&2; exit 1; }
# shellcheck disable=SC2046 # one file name per word
(cd "$here" && shellcheck -s sh $(git ls-files '*.sh' meta/sailfish-telepathy-uninstall))

echo "== release manifest"
command -v ruff > /dev/null || { echo "error: needs ruff: uv tool install ruff" >&2; exit 1; }
(cd "$here" && ruff check packaging && ruff format --check packaging)
(cd "$here/packaging" && python3 -m unittest --quiet tests/test_manifest.py tests/test_release_facts.py)

echo "== release preflight"
"$here/packaging/tests/test-preflight.sh"
"$here/packaging/tests/test-cached-build.sh"
"$here/packaging/tests/test-publish.sh"
