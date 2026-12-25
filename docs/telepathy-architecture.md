# Sailfish Telepathy messaging: architecture and Telegram proof of concept

**Status:** research complete; authentication spike complete; PoC preflight/account tooling started  
**Research checked:** 2026-11-21  
**Scope:** establish Telegram text messaging in the stock Sailfish Messages experience before starting Signal work.

## Decision summary

Use Sailfish's existing Telepathy Mission Control and channel dispatcher, and first evaluate **telepathy-haze + the Maemo Leste `maemo-leste-upstream-forks/tdlib-purple` fork** as the Telegram backend. Haze is part of the Sailfish Telepathy package set and Maemo Leste has documented Telegram working through Haze and tdlib-purple. This reuses an existing connection manager and avoids a new protocol UI. Treat the plugin as an experimental dependency: the original repository is pinned to TDLib 1.7.9, the `BenWiederhake` fork is archived, and the Maemo Leste fork is a downstream packaging fork. A target-compatible build and login are required before this route is accepted. Stock Haze cannot carry Telegram's login-code prompt (see [Authentication and session persistence](#authentication-and-session-persistence)), so the PoC bootstraps the TDLib session outside Haze.

Treat stock Messages integration as a testable requirement, not an automatic consequence of installing Haze. Sailfish's documented path is Telepathy text channels → the Sailfish Telepathy clients and communications-history service → `libcommhistory` and the Messages UI models. The platform's D-Bus API inventory lists both `org.freedesktop.Telepathy.Client.qmlmessages` and `org.freedesktop.Telepathy.Client.CommHistory`; the former is the Messages-side client entry, while the latter is the history client. A 2020 Morse Sailfish guide also names Jolla Messages as a compatible Telepathy client, but its installation instructions recommend a custom `commhistory-daemon` build. Therefore, only a receive-and-reply test on the target's unmodified stock image proves the required integration for this project.

Do not start Signal work until Milestone 1 below passes. If Haze cannot present a usable authentication flow or its channels fail the Messages/history test, compare with the old direct-manager Morse route before deciding whether to write a new manager.

## Architecture and integration contract

```text
Telegram service
    ↕ TDLib
tdlib-purple (libpurple protocol plugin)
    ↕ libpurple
telepathy-haze (Telepathy connection manager)
    ↕ Telepathy Connection and Text channels over D-Bus
Mission Control / Channel Dispatcher
    ├── Messages-side Telepathy client → Sailfish Messages conversation UI
    └── CommHistory Telepathy observer → commhistoryd → libcommhistory
                                               ↕
                                  Messages history and QML models
```

Mission Control owns Telepathy accounts and starts the manager selected by each account's `manager/protocol` pair. The connection manager creates a connection and announces channels; Mission Control dispatches those channels to clients registered for them. Incoming text should be offered as an unrequested channel. Outgoing conversation creation must be requestable through the dispatcher. Sailfish records IM events in `commhistoryd`, exposes them through `libcommhistory`, and provides open-source QML models and exchange abstractions. The platform docs explicitly describe Telepathy plugins as a route for adding currently unsupported services, while requiring history integration for retained messages.

The connection manager is a backend. A Telepathy `Client.Handler` is implemented by the receiving client, not by the manager. The stock client must accept the manager's generic Text channels, and the history observer must be able to record them. The Telepathy D-Bus API inventory showing the Sailfish `qmlmessages` and `CommHistory` clients, plus the Morse project's explicit Jolla Messages compatibility statement, supports this route. Neither fact guarantees every current device build accepts every third-party manager's channel properties, authentication flow, or message features.

### Minimum Telepathy interfaces for a one-to-one text proof of concept

| Object / role | Minimum contract | Why it matters |
| --- | --- | --- |
| Connection manager / protocol | Standard Telepathy ConnectionManager and Protocol discovery, with protocol parameters and D-Bus activation metadata installed | Mission Control must discover the manager and create its account connection. |
| Connection | `org.freedesktop.Telepathy.Connection`, plus `org.freedesktop.Telepathy.Connection.Interface.Requests` for requestable and ensured channels | Incoming channels can be announced; Messages needs a standard route to request a one-to-one conversation for replies. |
| Text channel | `org.freedesktop.Telepathy.Channel`, `org.freedesktop.Telepathy.Channel.Type.Text`, and `org.freedesktop.Telepathy.Channel.Interface.Messages` | Text is the standard conversation channel. The modern Messages interface is mandatory for Text channels in the Telepathy specification; legacy `Send`/`Received` methods are deprecated. |
| Contact targeting | Contact handle type and stable `TargetID`/contact identity on each one-to-one Text channel | Messages and history need to group a conversation with the right remote party. |
| Message lifecycle | `SendMessage`, incoming `MessageReceived`, message IDs/timestamps/parts, and acknowledgement behavior; preserve delivery reports where supported | Required for receiving and sending from the generic client and avoiding duplicate/unacknowledged messages. |

`Connection.Interface.Contacts` should provide contact attributes/identifiers. Aliasing and avatars, and roster/list interfaces used by `contactsd`, are follow-up work for the first-class Contacts experience; they are not prerequisites for the narrow one-to-one text test if the channel exposes a stable target identity. Implement `Channel.Interface.Destroyable` as recommended by the Text specification so the dispatcher can stop a channel that would otherwise respawn with pending messages. Typing state, richer delivery/read receipts, group chat, and media are useful but outside the initial gate.

The account setup UI is a separate integration layer: a Sailfish Accounts plugin (provider, service, and QML pages) that creates the Telepathy account and runs the Telegram login. See [Account setup](#account-setup).

## Existing implementations and maintenance findings

### Sailfish OS

- Sailfish's documented Telepathy stack includes Telepathy-glib, Telepathy-Qt, Mission Control, and telepathy-ring. Official source/package inventories also include telepathy-gabble, telepathy-haze, and `telepathy-accounts-signon`. This confirms the components exist in the Sailfish platform source/package ecosystem; it does **not** mean every package is installed on every device image. Check the actual target with `rpm -q`/`pkcon` before building or testing.
- telepathy-ring is the existing GSM/SMS manager and is not a Telegram backend. telepathy-gabble is the existing XMPP manager and is a useful example of the intended connection-manager pattern. Sailfish documents that IM events go through Telepathy and `libcommhistory`.
- `commhistoryd` and `libcommhistory` are part of the history pipeline. Sailfish's D-Bus API listing exposes `org.freedesktop.Telepathy.Client.CommHistory` and `org.freedesktop.Telepathy.Client.qmlmessages`, providing concrete evidence that the device has both a history client and a Messages-side Telepathy client. Inspect their live channel filters and the stock app behavior on the target OS release as part of the proof, because the Messages UI itself is not the open-source messaging API layer.
- Sailfish's old Telepathy-Morse Sailfish guide describes a direct Telegram connection manager, a Telegram account settings extension, and names Jolla Messages as its complementary Telepathy client. It recommends installing a custom `commhistory-daemon` change and records limitations to one-to-one chats, text/contact messages, and SOCKS5 proxy. Morse's repository requires an unreleased TelegramQt `master` branch, says the application does not work reliably, and its GitHub topic reports last update in 2020. Treat it as a useful historical compatibility reference, not the preferred maintained backend.

### Runtime verification on Sailfish OS 5.2.0.22

The registered Sailfish device was inspected over `sfdk device exec` on 2026-11-21. The stock image has `telepathy-mission-control`, `telepathy-glib`, `telepathy-qt5`, `telepathy-gabble`, `telepathy-ring`, `telepathy-accounts-signon`, `commhistory-daemon`, `libcommhistory-qt5`, `nemo-qml-plugin-messages-internal-qt5`, and `jolla-messages` installed. It does not have `telepathy-haze`, `libpurple`, or `tdlib` installed.

The session bus exposes Mission Control, AccountManager, ChannelDispatcher, CommHistory, and the ring/gabble connection managers. The D-Bus activation list includes `org.freedesktop.Telepathy.Client.org.sailfishos.Messages` and `org.nemomobile.qmlmessages`. The activation file maps the Messages Telepathy service to `jolla-messages.service`, while `/usr/share/telepathy/clients/qmlmessages.client` declares both `Client.Handler` and `Client.Interface.Requests`. Its handler filters accept `Channel.Type.Text` for target handle types 0, 1, and 2. `/usr/share/telepathy/clients/CommHistory.client` observes the same Text channel types. This verifies that the stock Messages handler and history observer are registered for generic Telepathy text channels, without a protocol-specific filter.

The same package-name search against SDK catalogs for Sailfish 5.2.0.20 aarch64 and 5.1.0.11 i486 found Telepathy core components but no Haze, libpurple, TDLib, or tdlib-purple package. The SDK's 5.1.0.11 emulator image also lacks the Telepathy and Messages components, so it is not an acceptance target. The Jolla 5.2.0.22 device is the current integration target; the SDK's available aarch64 build target is 5.2.0.20 and must be validated against that device before installing packages.

### Maemo Leste

Maemo Leste's 2024 Telepathy update documents Telegram via **telepathy-haze + tdlib-purple**, with a Telegram account UI extension. It reports that after setup, messages are fetched on connect and Telegram contacts appear in the address book. This is useful evidence that the Haze bridge can carry Telegram messages into a Telepathy-based messaging/contacts stack.

The detailed Maemo Leste issue is also a warning about setup maturity: its initial local recipe linked an account using Pidgin, copied TDLib session data into Haze's runtime directory, and then tested direct messages; group/channel behavior was not tested. The issue explicitly calls out packaging and surfacing Telegram's verification-code prompt as remaining work. The proof of concept must therefore verify that Haze can authenticate without a Pidgin-only setup and that the session data has safe ownership and storage.

### Telegram backends

- **tdlib-purple** is a libpurple plugin and therefore fits Haze's bridge model, but the source trees have materially different compatibility status. The original `ars3niy/tdlib-purple` CMake file requires exactly TDLib 1.7.9; its upstream repository has an open report of Telegram login failing with `UPDATE_APP_TO_LOGIN`, and a maintainer response points users to the fork. The Maemo issue used `BenWiederhake/tdlib-purple`; that fork raised the TDLib minimum to 1.8.0 and includes several previously unmerged fixes, but GitHub marked it archived on 2026-08-04. Mageia subsequently packaged its 2.0.2 version against TDLib 1.8.35, which is useful build evidence but not Sailfish compatibility evidence. The fork is the candidate for the first build spike; pin its exact source revision, build it against the TDLib revision selected for Sailfish, and test actual account login before treating it as usable. Both project READMEs warn that debug logs may contain phone numbers, contact/chat names, and message text. Avoid content-bearing debug logs in normal testing.
- **`maemo-leste-upstream-forks/tdlib-purple`** is the fork Maemo Leste actually packages (`maemo/excalibur` branch, last updated 2026-02-22). It vendors TDLib as a submodule pinned at 1.8.35 (`8d08b34`) and adds commit `b44b85b`, which stores the TDLib database in `$HOME/.local/share/tdlib/<account>` instead of libpurple's user directory. That change is required for Haze (below). It supersedes the archived `BenWiederhake` fork as the build candidate.
- **Telepathy-Morse** directly implements Telegram for Telepathy and has Sailfish-specific setup history, but its own README describes it as unreliable and dependent on an unreleased TelegramQt branch. The historical integration also carried an account extension and custom history-daemon recommendation. It is a fallback comparison, not the default PoC choice.
- Old `telegram-purple` based on libtgl is explicitly abandoned by its maintainer; use TDLib-based code if evaluating the Haze route.

### Authentication and session persistence

Checked against telepathy-haze 0.8.0 (the version in Sailfish's `sailfishos/telepathy-haze` spec), Maemo Leste's Haze fork (`maemo/excalibur`, 2025-11-27), and the tdlib-purple sources on 2026-11-21.

- **Haze drops the Telegram code prompt.** tdlib-purple asks for the login code, the 2FA password, and e-mail codes with `purple_request_input()` (`td-client.cpp`), and declares `OPT_PROTO_NO_PASSWORD`. Haze's `PurpleRequestUiOps` (`src/request.c`) implements only `request_fields`, and only maps it to Telepathy when the fields are the `password` + `remember` pair produced by `purple_account_request_password()`. That is exposed as a `ServerAuthentication`/SASL channel through `TpSimplePasswordManager`. `request_input` is unset unless built with `ENABLE_LEAKY_REQUEST_STUBS`, which only logs and drops it. Maemo Leste's fork is unchanged here. Result: a fresh account stays at TDLib `authorizationStateWaitCode` indefinitely.
- **Haze discards libpurple state on exit.** `src/main.c` sets the libpurple user directory to a fresh `mkdtemp($TMPDIR/haze-XXXXXX)` and deletes it on shutdown. With unmodified tdlib-purple the TDLib database lives there, so every Haze restart loses the Telegram session. The Maemo Leste fork's `$HOME/.local/share/tdlib` path avoids this; the directory must be created with user-only permissions because it holds the Telegram session key.
- **Sailfish has no interactive auth handler.** The device (5.2.0.22) registers only `SaslSignonAuth.client` (from `telepathy-accounts-signon` 0.1.30) for `ServerAuthentication` SASL channels. It answers from stored Accounts & SSO credentials and does not prompt the user. Even if Haze forwarded the code over SASL, nothing on the stock image would ask for it.
- **Maemo Leste's current workaround** is to log in with Pidgin and the same plugin, which writes `~/.local/share/tdlib`, then add the Haze account, which reuses that database. The code-prompt problem remains open in [bugtracker#716](https://github.com/maemo-leste/bugtracker/issues/716).
- **Privacy:** `requestCodeEntered` and `requestAuthEmailEntered` write the entered code or e-mail to `purple_debug_misc`. Never enable libpurple debug output during login.

**Decision:** do not patch Haze for login. Run the Telegram login before the Telepathy account is enabled, from the Sailfish account-creation flow, using a login helper that hosts the same `telegram-tdlib` plugin. Haze then connects with the stored session. This replaces Maemo's Pidgin step without Pidgin and without touching Haze or Messages. Patching Haze to route `request_input` to a `ServerAuthentication` channel would not help on its own, because no stock Sailfish handler prompts the user.

**Remaining gap:** if Telegram later revokes the session, Haze drops the new prompt and the account stays connecting. A small Haze patch that turns an unanswered `request_input` during connect into an authentication failure is needed so the user can be sent to sign in again (Milestone 2).

### Account setup

The user adds a vanilla **Telegram** account in Settings › Accounts; enabling it makes Telegram conversations appear in the stock Messages app through Telepathy.

```text
Settings › Accounts › Add › Telegram   (telegram.qml: phone → code → 2FA password)
        │  D-Bus
        ▼
telegram-tdlib-login  (libpurple + the same telegram-tdlib plugin;
        │              request_input → D-Bus signal, code/password → reply)
        ▼
~/.local/share/tdlib/<phone>   (TDLib session, directory mode 0700)
        ▲
Haze + telegram-tdlib  (reuses the session when the account is enabled)
```

- **Account plugin.** Sailfish account types are installable files: `/usr/share/accounts/providers/telegram.provider`, `/usr/share/accounts/services/telegram.service` (`telepathy/manager=haze`, `telepathy/protocol=telegram-tdlib`, `telepathy/param-account=<phone>`), and `/usr/share/accounts/ui/telegram.qml`, `telegram-settings.qml`, `telegram-update.qml`. The stock XMPP account (`jabber.service`, `manager=gabble`) uses the same layout, and CODeRUS/haze-accounts-extensions shipped a Haze ICQ account this way. `telepathy-accounts-signon` (`mcp-account-manager-uoa`) exports the account to Mission Control. On 5.2.0.22, `com.jolla.settings.accounts` provides `AccountCreationAgent`, `AccountBusyPage`, `AccountCredentialsAgent`, and `CredentialsUpdateDialog`, and `Sailfish.Accounts` provides `AccountFactory`. These QML APIs are closed and undocumented: they can be used without modification but may change between releases, and they exclude Harbour distribution (use Chum/OpenRepos).
- **Login helper.** A small D-Bus service that loads libpurple and the `telegram-tdlib` plugin, with libpurple debug output disabled. It implements `request_input` by emitting the prompt (login code with delivery method, 2FA password, e-mail address/code) and accepting the reply. It uses the same plugin binary, TDLib parameters, and database path as Haze, so Haze accepts the session. It keeps libpurple and TDLib out of the Settings process. The login steps are a pure state machine (waiting for phone, code, password, ready, error) with the D-Bus and libpurple code as a thin adapter.
- **Sign in again.** `telegram-update.qml` disables the account, runs the same flow, and re-enables it. TDLib locks its database, so Haze must not hold the session during login.
- **Privacy.** Codes and passwords pass only through the helper's D-Bus calls; they are never logged or stored. The session directory is user-only.

### Signal boundary

The Signal decision record is [signal-architecture.md](signal-architecture.md).

Whisperfish is an existing native Sailfish Signal client, and Presage is a Rust Signal client library used in that ecosystem. Presage documents incoming/outgoing messages, groups, attachments, device linking, and SQLite storage with optional SQLCipher encryption. Neither project is already a Telepathy connection manager. If Signal is pursued after the Telegram gate, the work is a new Telepathy-facing backend or service around Presage, not a switch that automatically makes Whisperfish appear in Messages. That design must explicitly preserve Signal E2EE, encrypted local state, disappearing-message expiry, and log privacy. Whisperfish's current status notes and version history also show that these protocol clients require active compatibility and security maintenance.

## Recommended architecture decision record

**Decision:** First test the existing Haze bridge with the Maemo Leste TDLib-based Telegram plugin fork, subject to a compatibility build and login gate. Because stock Haze cannot surface the login code, log in from a Sailfish Settings Telegram account plugin backed by a libpurple login helper. Expose Telegram conversations only as standard Telepathy one-to-one Text channels. Keep contacts polish, groups, and media out of the first experiment.

**Rationale:** This route reuses Sailfish's existing Mission Control, dispatcher, Messages/history clients, Haze package, and `libcommhistory`. It has a Maemo Leste integration precedent and requires less new Telepathy code than a new connection manager. The selected plugin fork has known maintenance risk, so the decision is provisional until its Sailfish-target build and authentication work. The Morse route has a direct Sailfish precedent, but the upstream status, unreleased dependency, reliability note, and history-daemon caveat are poorer starting conditions.

**Consequences and risks:** The TDLib/libpurple build and account-code flow may require Sailfish-specific packaging or patches; exact Haze/libpurple versions must match the selected OS release. Third-party Text channel handling must be proven on the stock image. Haze's generic compatibility layer may not expose all Telegram features or semantics. If Haze fails the channel or authentication gate, compare Morse in an isolated test before deciding whether to implement a dedicated TDLib/TelepathyQt manager. Do not patch proprietary Messages components.

## Dependencies

| Area | Required for the PoC | Later integration / notes |
| --- | --- | --- |
| Sailfish base | Sailfish OS 5.2 device with `telepathy-mission-control`, Telepathy-glib/Qt, `commhistory-daemon`, `libcommhistory-qt5`, and `jolla-messages` | These are installed on the inspected 5.2.0.22 device. `telepathy-haze`, libpurple, TDLib, and the Telegram plugin are absent and must be built or sourced for this target. The SDK emulator does not contain stock Messages. |
| Telegram bridge | Compatible Sailfish `libpurple` runtime and Haze protocol plugin loader; TDLib; a pinned TDLib-based `telegram-tdlib` libpurple plugin | Verify `libpurple` and TDLib API/ABI versions. Package the plugin and any TDLib libraries for each supported architecture. |
| Account creation | Telegram account plugin for Settings › Accounts and the `telegram-tdlib-login` helper; `mc-tool` only for diagnostics | Later: QR login, Haze re-authentication signalling, error polish. |
| Build | Sailfish SDK (`sfdk`) with a build target matching device OS release and architecture; CMake/C++ toolchain; RPM spec/build metadata | `sfdk build` produces RPMs; use device/emulator for D-Bus dispatch and UI checks. Host-native build alone does not validate target ABI or client integration. |
| Optional polish | Contact attribute/alias/avatar support and relevant Sailfish contacts middleware | Not required to prove a one-to-one text message and reply. |

Use the official SDK docs to select an installed target (`sfdk tools list`), build an RPM (`sfdk build`), and install it on a matching emulator or device. Do not assume the example SDK target version in documentation matches the target device. Record the device release, architecture, and package versions at the start of the experiment.

## Milestone-based implementation plan

### Milestone 0 — validate the target integration surface

1. Run `poc/telegram-haze-poc.sh inspect` (removed since; in git history at da4def6) on the Sailfish 5.2.0.22 device. Record OS release and architecture and query the Telepathy, Haze, libpurple, TDLib, history, and Messages packages.
2. Inspect the live Mission Control account manager and D-Bus clients. Confirm the presence and channel filters of the Messages and CommHistory clients; on the inspected device, both accept Text channels for target handle types 0, 1, and 2.
3. Select one-to-one plain text as the only required channel type. Decide whether to use an emulator or test device with a separate Telegram account.

**Exit condition:** target versions and the test installation path are known; no proprietary component changes are required.

### Milestone 1 — Telegram stock Messages proof of concept (hard gate)

1. Build or obtain `telepathy-haze`, libpurple, TDLib, and the `maemo-leste-upstream-forks/tdlib-purple` fork (`maemo/excalibur`, TDLib 1.8.35) for the selected Sailfish target; the installed device and SDK package catalogs lack these components. Pin the plugin and TDLib revisions. Do not use the original repository's 0.8.1 build unchanged because it requires TDLib 1.7.9. First confirm the plugin loads in libpurple/Haze and that Telegram login succeeds. Keep this test install isolated from the primary device while packaging is experimental.
2. Confirm that Haze discovers protocol `telegram-tdlib`; add the account through the Telegram account plugin in Settings › Accounts and confirm Mission Control sees it with `manager=haze`, `protocol=telegram-tdlib`. `mc-tool` remains a diagnostic fallback; Maemo's historic protocol/account example is `mc-tool add haze/telegram-tdlib my-telegram string:account=+<E164-number>`; check the actual protocol parameter names against the selected plugin build.
3. Complete the login code and, if set, the 2FA password in the account pages, then confirm Haze reuses the stored session after the account is enabled and after a Haze restart. Stock Haze cannot prompt for the code; see [Account setup](#account-setup).
4. Bring the account online and verify one incoming Telegram direct text message appears in the stock Messages app. Verify it is retained as a conversation/message through the normal `commhistoryd`/`libcommhistory` path.
5. Reply from stock Messages and verify the remote Telegram account receives the reply. Check message identity, timestamps, duplicate handling, and a basic send-failure case. Restart Messages and reconnect the account to ensure the same conversation remains usable.
6. Keep logs at normal levels and redact phone/account identifiers in notes. Do not enable full TDLib/libpurple debug logs or publish logs containing message text, identifiers, or session material.

The initial helper was documented in `poc/README.md`, removed once the Settings account and login helper replaced it (git history, da4def6). It supports read-only target inspection and creating/requesting a temporary Haze Telegram account; it does not build dependencies or claim that Messages integration has passed. The build/login compatibility gate comes before account creation because the original plugin source has a known Telegram login incompatibility and the fork is archived.

**Pass condition:** an inbound message is displayed by the stock Messages application and a reply from that application reaches Telegram, without modifying the Messages app or relying on a separate chat UI. If either half fails, record which layer failed (Haze/TDLib, Mission Control dispatch, `qmlmessages`, `CommHistory`, or UI) before adding UI work.

**Explicitly out of scope:** groups/channels, media, secret chats, read receipts, disappearing-message behavior, and QR login. Document what the selected Telegram plugin does for these before claiming broader support.

### Milestone 2 — make the Telegram path installable and supportable

After Milestone 1 passes, add reproducible RPM packaging, dependency/version constraints, and the Haze patch that reports an unanswered login prompt as an authentication failure so the account can be sent to sign in again. Implement safe session storage, contact name/avatar mapping, connection recovery, and user-visible send failures. Test account add/remove, device restart, offline/online transitions, history de-duplication, and upgrades on every supported OS target. Keep diagnostics free of message contents and credentials.

### Milestone 3 — broaden Telegram capability deliberately

Evaluate groups, attachments, delivery/read receipts, edits/deletes, and Telegram secret-chat behavior against Telepathy and `libcommhistory` semantics. Add only features that can be represented without misleading the user about encryption or message lifecycle. Add contactsd/address-book integration and notification behavior, then document unsupported cases and maintenance ownership.

### Deferred: group chat UI that needs Patchmanager

Superseded 2026-12-25: the Messages patch is now a required part of the set (see [messages-integration.md](messages-integration.md)), and it shows the group name and senders. The reasoning below is kept for the record.

Telegram groups work end to end through open-source components: receiving, one conversation per group, the group name in notifications and the conversation list, and replying. Two UI gaps remain. Both are in the proprietary Messages QML (`jolla-messages` 1.1.77, `/usr/share/jolla-messages`).

- **Conversation header shows the chat ID instead of the group name.** `common/CurrentConversation.qml` sets `conversation.title` from `_conversationTitle(people)` in `_updatePeople()`, which joins the display labels of the group's recipients. It never reads `chatName`, though `contactGroup.groups[].chatName` carries it (`GroupDelegate.qml` in the conversation list already uses `model.chatName`).
- **Group messages show no sender name.** Each inbound event already stores the sender in its `remoteUid`; the message delegate does not display it. Not yet inspected.

Both would need a Patchmanager diff. We do not use Patchmanager: patches have to be unapplied before every OS upgrade and reapplied afterwards. Our replacement RPMs (libcommhistory, commhistory-daemon, nemo-qml-plugin-messages, Haze) are built from open sources, and an OS upgrade simply replaces them with Jolla's newer builds. The fixes then need a rebuild, but nothing breaks.

An open-source route for the header exists, at a cost. `CurrentConversation` resolves each recipient with `resolveOnlineAccount(localUid, remoteUid)`. SeasideCache matches that only against *aggregate* contacts, which the People app lists (`nemo-qml-plugin-contacts` `seasidecache.cpp`). A contact named after the group with the online account (Telegram account path, `chat-<id>`) would make the header show the name. The least code would be for Haze to also expose tdlib-purple's buddy-list chat nodes in its roster, so that contactsd's Telepathy plugin creates those contacts. Every group would then appear in People, and messaging one from there would need redirecting to the room channel. Not pursued for now.

### Milestone 4 — Signal design and implementation (only after Telegram gate)

Prototype a separate native Rust Telepathy backend using Presage, reusing the same standard Text-channel contract where valid. Before coding, define encrypted local storage, primary-vs-linked-device registration, message expiry deletion from both service storage and history/UI, receipts, attachments, groups, and privacy-safe diagnostics. The Signal integration must not flatten E2EE or disappearing-message semantics into ordinary retained plaintext history. Do not modify closed Sailfish components.

## Sources checked

- [Sailfish OS Telepathy Framework](https://docs.sailfishos.org/Reference/Core_Areas_and_APIs/Networking/Telepathy_Framework/)
- [Sailfish OS Messaging](https://docs.sailfishos.org/Reference/Core_Areas_and_APIs/Apps_and_MW/Messaging/)
- [Sailfish OS D-Bus APIs](https://docs.sailfishos.org/Reference/Core_Areas_and_APIs/D-Bus_APIs/) — lists `Client.CommHistory` and `Client.qmlmessages`.
- [Sailfish OS Maintainers package inventory](https://github.com/sailfishos/Maintainers/blob/master/maintainers.yaml)
- [Telepathy Client.Handler specification](https://telepathy.freedesktop.org/spec/Client_Handler.html)
- [Telepathy Channel.Type.Text specification](https://telepathy.freedesktop.org/spec/Channel_Type_Text.html)
- [Maemo Leste 2024 Telepathy update](https://maemo-leste.github.io/maemo-leste-2024-telepathy-update.html)
- [Maemo Leste Telegram-in-Conversations issue](https://github.com/maemo-leste/bugtracker/issues/716)
- [Telepathy-Morse source and README](https://github.com/TelepathyIM/telepathy-morse) and [historic Sailfish setup notes](https://github-wiki-see.page/m/TelepathyIM/telepathy-morse/wiki/Sailfish-OS)
- [tdlib-purple original repository](https://github.com/ars3niy/tdlib-purple), [archived BenWiederhake fork](https://github.com/BenWiederhake/tdlib-purple), and [Maemo Leste packaging fork](https://github.com/maemo-leste-upstream-forks/tdlib-purple)
- [telepathy-haze upstream](https://github.com/TelepathyIM/telepathy-haze), [Sailfish packaging](https://github.com/sailfishos/telepathy-haze), and [Maemo Leste fork](https://github.com/maemo-leste-upstream-forks/telepathy-haze)
- [Sailfish SDK](https://docs.sailfishos.org/Tools/Sailfish_SDK/) and [building packages](https://docs.sailfishos.org/Tools/Sailfish_SDK/Building_packages/)
- [Whisperfish current project status](https://whisperfish.rubdos.be/) and [Presage README](https://github.com/whisperfish/presage/blob/main/README.md)
