#!/bin/sh

# Tests for sailfish-telepathy-uninstall with stand-in rpm, zypper and id
# commands that read a fake package database and log what they are asked.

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

mkdir -p "$work/bin" "$work/db"
# The fake database: one file per installed package, holding its Requires.
cat > "$work/bin/rpm" <<'STUB'
#!/bin/sh
db=$FAKE/db
case "$*" in
    "-q --requires "*) cat "$db/$3" ;;
    "-q "*) [ -f "$db/$2" ] ;;
    *) exit 2 ;;
esac
STUB
cat > "$work/bin/zypper" <<'STUB'
#!/bin/sh
printf '%s\n' "$*" >> "$FAKE/zypper.log"
exit "${FAKE_ZYPPER_STATUS:-0}"
STUB
cat > "$work/bin/id" <<'STUB'
#!/bin/sh
echo "${FAKE_UID:-0}"
STUB
chmod +x "$work/bin/"*

# installed <package> [requires...]
installed() {
    package=$1
    shift
    printf '%s\n' "$@" > "$work/db/$package"
}

uninstall() {
    rm -f "$work/zypper.log"
    FAKE="$work" FAKE_UID="${FAKE_UID:-0}" FAKE_ZYPPER_STATUS="${FAKE_ZYPPER_STATUS:-0}" PATH="$work/bin:$PATH" "$here/sailfish-telepathy-uninstall" "$@"
}

zypper_calls() {
    cat "$work/zypper.log" 2> /dev/null || :
}

installed sailfish-telepathy-messages "libcommhistory-qt5 = 1.13.1-1.22.2.2" "commhistory-daemon = 0.9.6-1.17.4.6" "rpmlib(CompressedFileNames) <= 3.0.4-1"
installed sailfish-telepathy-telegram "sailfish-telepathy-messages = 0.1.0-5" "libpurple = 2.14.14-2" "telepathy-haze = 0.8.1-14"
installed sailfish-telepathy-signal "sailfish-telepathy-messages = 0.1.0-5" "telepathy-signal = 0.1.0-54"

# One transaction: Jolla's builds back, the meta-packages and add-ons out.
uninstall > /dev/null || :
expect_eq "Jolla's packages come back as ours and the add-ons go" \
    "install --oldpackage --from jolla libcommhistory-qt5 commhistory-daemon !sailfish-telepathy-messages !sailfish-telepathy-telegram !libpurple !telepathy-haze !sailfish-telepathy-signal !telepathy-signal" \
    "$(zypper_calls)"

# A network that was never installed is left alone.
rm "$work/db/sailfish-telepathy-signal"
uninstall > /dev/null || :
expect_eq "only installed networks are removed" \
    "install --oldpackage --from jolla libcommhistory-qt5 commhistory-daemon !sailfish-telepathy-messages !sailfish-telepathy-telegram !libpurple !telepathy-haze" \
    "$(zypper_calls)"

# Options go to zypper, so the plan can be seen without a change.
uninstall --dry-run > /dev/null || :
expect_eq "options go to zypper" \
    "install --oldpackage --from jolla --dry-run libcommhistory-qt5 commhistory-daemon !sailfish-telepathy-messages !sailfish-telepathy-telegram !libpurple !telepathy-haze" \
    "$(zypper_calls)"

# Without root nothing is asked of zypper.
if (FAKE_UID=100000; uninstall > /dev/null 2>&1); then fail "a normal user is refused"; else printf 'ok: a normal user is refused\n'; fi
expect_eq "a normal user changes nothing" "" "$(zypper_calls)"

# A reboot finishes the job: removed managers stop, services run Jolla's code.
out=$(uninstall 2>&1) || :
case "$out" in *reboot*) printf 'ok: a finished run asks for a reboot\n' ;; *) fail "a finished run asks for a reboot"; printf "  output: %s\n" "$out" ;; esac
case "$(uninstall --dry-run 2>&1)" in *reboot*) fail "a dry run asks for no reboot" ;; *) printf 'ok: a dry run asks for no reboot\n' ;; esac
if out=$(FAKE_ZYPPER_STATUS=4; uninstall 2>&1); then fail "a failed transaction fails"; else printf 'ok: a failed transaction fails\n'; fi
case "$out" in *reboot*) fail "a failed transaction asks for no reboot" ;; *) printf 'ok: a failed transaction asks for no reboot\n' ;; esac

# Without the messages meta-package there is no set to undo.
rm "$work/db/sailfish-telepathy-messages"
if uninstall > /dev/null 2>&1; then fail "a missing set is refused"; else printf 'ok: a missing set is refused\n'; fi
expect_eq "a missing set changes nothing" "" "$(zypper_calls)"

[ "$failures" -eq 0 ] || { printf '%d failed\n' "$failures"; exit 1; }
