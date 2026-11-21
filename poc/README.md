# Telegram Haze proof of concept

This directory starts Milestone 0/1 from the [architecture plan](../docs/telepathy-architecture.md).
It uses Sailfish's existing Telepathy Mission Control and Haze manager; it does
not implement a new manager or alter Messages.

## On a Sailfish target

Copy `telegram-haze-poc.sh` to the device or emulator and run:

```sh
./telegram-haze-poc.sh inspect
```

The non-configuring inspection reports target architecture/release, selected
package versions, Telepathy account/dispatcher and Messages/history client bus
names, and whether Haze advertises `telegram-tdlib`. D-Bus introspection may
activate Haze briefly. Missing packages are not installed automatically.
Package naming can vary by Sailfish release.

After installing compatible `telepathy-haze`, `libpurple`, TDLib, and a
TDLib-based `telegram-tdlib` libpurple plugin, create and connect a temporary
account. Use the Maemo-used `BenWiederhake/tdlib-purple` fork as the initial
build candidate; the original `ars3niy` source requires exactly TDLib 1.7.9,
and the fork is archived, so pin and validate the plugin/TDLib pair before
using this account step. Successful compilation alone is not enough: confirm
that Telegram login completes.

```sh
./telegram-haze-poc.sh add-account "Telegram PoC" +358401234567
```

The script creates a Mission Control account, enables it, and requests online
presence. Authentication-code entry is intentionally left to Haze's supported
authentication flow. The script does not read passwords, codes, session files,
or message contents. Do not share the printed Telepathy account path: account
identifiers can include the phone number.

The acceptance gate is a direct inbound text shown by stock Messages and a
reply sent from stock Messages and received by the Telegram peer. Retention in
communications history should also be checked. If the account cannot
authenticate without Pidgin state copying, or either message direction fails,
record the failing layer before adding account UI or other features.

## Current status

This is setup and preflight tooling only. It does not package TDLib or
tdlib-purple, prove stock Messages compatibility, or provide a production
account settings page. The current backend candidate carries upstream
maintenance and authentication compatibility risks; the build/login gate is
still outstanding.
