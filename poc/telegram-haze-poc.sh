#!/bin/sh

# Milestone 0/1 helper for the Haze + tdlib-purple Sailfish proof of concept.
# This does not install packages or capture authentication codes/messages.

set -eu

usage() {
    cat >&2 <<'EOF'
Usage:
  telegram-haze-poc.sh inspect
  telegram-haze-poc.sh add-account <display-name> <+E.164-number>

Run on the Sailfish device or emulator. `inspect` does not change account or
package configuration, though D-Bus introspection may activate Haze briefly.
`add-account` creates a Mission Control account and requests it online; it
requires a Haze protocol named `telegram-tdlib` supplied by a compatible
tdlib-purple plugin.
EOF
    exit 2
}

fail() {
    printf 'error: %s\n' "$1" >&2
    exit 1
}

has_command() {
    command -v "$1" >/dev/null 2>&1
}

is_e164() {
    case "$1" in
        +[1-9]*) ;;
        *) return 1 ;;
    esac

    digits=${1#?}
    case "$digits" in
        *[!0-9]*|'') return 1 ;;
    esac

    [ "${#digits}" -ge 7 ] && [ "${#digits}" -le 15 ]
}

query_dbus_names() {
    method=$1
    dbus-send --session --dest=org.freedesktop.DBus --type=method_call \
        --print-reply /org/freedesktop/DBus "org.freedesktop.DBus.$method" 2>/dev/null
}

haze_protocols() {
    dbus-send --session --dest=org.freedesktop.Telepathy.ConnectionManager.haze \
        --type=method_call --print-reply \
        /org/freedesktop/Telepathy/ConnectionManager/haze \
        org.freedesktop.Telepathy.ConnectionManager.ListProtocols 2>/dev/null
}

inspect() {
    printf '%s\n' 'Sailfish target:'
    printf '  architecture: '
    uname -m
    if has_command ssu; then
        printf '  release: '
        ssu release 2>/dev/null || printf '%s\n' 'unavailable'
    else
        printf '%s\n' '  release: ssu command unavailable'
    fi

    printf '\n%s\n' 'Package status:'
    if ! has_command rpm; then
        printf '%s\n' '  rpm command unavailable'
    else
        for package in \
            telepathy-mission-control \
            telepathy-haze \
            libpurple \
            telepathy-accounts-signon \
            telepathy-gabble \
            telepathy-ring \
            commhistory-daemon \
            libcommhistory-qt5 \
            nemo-qml-plugin-messages-internal-qt5 \
            jolla-messages \
            tdlib
        do
            if rpm -q --qf '%{NAME} %{VERSION}-%{RELEASE}.%{ARCH}\n' "$package" 2>/dev/null; then
                :
            else
                printf '  %s: not installed under this package name\n' "$package"
            fi
        done
    fi

    printf '\n%s\n' 'Telepathy D-Bus clients (running or activatable):'
    if ! has_command dbus-send; then
        printf '%s\n' '  dbus-send command unavailable'
    else
        for method in ListNames ListActivatableNames; do
            printf '  %s:\n' "$method"
            names=$(query_dbus_names "$method" || true)
            matches=$(printf '%s\n' "$names" | grep -E \
                'org\.freedesktop\.Telepathy\.(AccountManager|MissionControl5|ChannelDispatcher|ConnectionManager\..*|Client\..*(Messages|CommHistory))|org\.nemomobile\.qmlmessages' || true)
            if [ -n "$matches" ]; then
                printf '%s\n' "$matches" | sed 's/^/    /'
            else
                printf '%s\n' '    no matching names reported'
            fi
        done

        printf '\n%s\n' 'Installed Messages and history Telepathy client filters:'
        for manifest in \
            /usr/share/telepathy/clients/qmlmessages.client \
            /usr/share/telepathy/clients/CommHistory.client
        do
            if [ -r "$manifest" ]; then
                printf '  %s:\n' "$manifest"
                sed 's/^/    /' "$manifest"
            else
                printf '  %s: not present\n' "$manifest"
            fi
        done

        printf '\n%s\n' 'Haze Telegram protocol:'
        protocols=$(haze_protocols || true)
        if [ -z "$protocols" ]; then
            printf '%s\n' '  unable to query Haze; check telepathy-haze and the session D-Bus'
        elif printf '%s\n' "$protocols" | grep -F 'telegram-tdlib' >/dev/null; then
            printf '%s\n' '  telegram-tdlib is advertised'
        else
            printf '%s\n' '  telegram-tdlib is not advertised; install/check the libpurple plugin'
        fi
    fi

    printf '\n%s\n' 'No Telepathy account data or message content was queried.'
}

add_account() {
    [ "$#" -eq 2 ] || usage
    display_name=$1
    phone_number=$2

    [ -n "$display_name" ] || fail 'display name must not be empty'
    is_e164 "$phone_number" || fail 'number must be E.164, for example +358401234567'
    has_command mc-tool || fail 'mc-tool is unavailable on this target'
    has_command dbus-send || fail 'dbus-send is unavailable on this target'

    protocols=$(haze_protocols || true)
    printf '%s\n' "$protocols" | grep -F 'telegram-tdlib' >/dev/null || \
        fail 'Haze does not advertise telegram-tdlib; install a compatible tdlib-purple plugin first'

    account_path=$(mc-tool add haze/telegram-tdlib "$display_name" "string:account=$phone_number") || \
        fail 'Mission Control could not create the Haze account'
    [ -n "$account_path" ] || fail 'Mission Control returned no account identifier'

    printf 'Created Telepathy account: %s\n' "$account_path"
    mc-tool enable "$account_path" || fail 'account was created but could not be enabled'
    mc-tool request "$account_path" online || fail 'account was enabled but could not be requested online'

    printf '%s\n' 'Account requested online.'
    cat <<'EOF'

Next, complete any authentication prompt surfaced by Haze, then send a direct
Telegram text to this account. Confirm it appears in the stock Messages app,
reply there, and verify Telegram receives the reply. If Haze requires Pidgin
session copying or no code prompt is surfaced, record that as a PoC blocker.
EOF
}

[ "$#" -ge 1 ] || usage
command=$1
shift

case "$command" in
    inspect)
        [ "$#" -eq 0 ] || usage
        inspect
        ;;
    add-account)
        add_account "$@"
        ;;
    *)
        usage
        ;;
esac
