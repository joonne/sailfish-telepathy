# Stock Messages integration: what a connection manager must do

**Status:** verified end to end with Telegram (Haze + tdlib-purple) on Sailfish OS 5.2.0.22 for one-to-one chats and groups, 2026-11-26.
**Scope:** protocol-independent. These are the requirements and platform fixes that any new Telepathy connection manager (for example a Signal one) relies on. Telegram-specific details are in [telepathy-architecture.md](telepathy-architecture.md).

## Pipeline

```text
connection manager (CM) ── Text channels over D-Bus ──▶ Mission Control / Channel Dispatcher
                                                          ├─▶ Messages handler (nemo-qml-plugin-messages, in jolla-messages)
                                                          └─▶ CommHistory observer (commhistoryd) ─▶ libcommhistory DB ─▶ Messages UI
```

- `/usr/share/telepathy/clients/qmlmessages.client` handles `Channel.Type.Text` for target handle types 0, 1 and 2. `CommHistory.client` observes the same channels.
- Messages creates the outgoing event itself (`createOutgoingMessageEvent`) and sends parts `[header{x-commhistory-event-id}, body{content-type: text/plain, content}]`. commhistoryd then updates that event's status from the channel's `MessageSent`.
- commhistoryd logs incoming messages. Conversations are libcommhistory *groups*, keyed by (account path, remote UID). The remote UID is the channel's `TargetID`.

## Connection manager contract

### One-to-one

- A contact Text channel with a stable `TargetID`. That string becomes the group's remote UID, so it must never change for the same peer.
- Must be requestable through `EnsureChannel` with the contact's `TargetID` (Messages calls `ensureTextChat`).
- **Own messages sent from another device:** deliver them as a *received* message whose sender is the **self handle**. commhistoryd stores those as outbound.
  - Do **not** mark them `scrollback`: commhistoryd keeps scrollback only in its model and never writes it to the database, and Messages renders it differently.
- **Local echo** of a message sent through Telepathy: emit nothing besides `MessageSent`. A delivery report carrying a `delivery-echo` gets stored as a second outbound event, which shows up as a duplicate.
- **Send failures:** report them truthfully with a delivery report (temporarily or permanently failed) that carries `delivery-token`. Haze currently reports every group send as sent, even when the prpl fails, so don't copy that.
- **De-duplication is the CM's job.** commhistoryd does not de-duplicate on `message-token` (the index is non-unique). Tokens are only used for `supersedes` and delivery reports. Never redeliver a message that was already delivered.

### Groups (rooms)

- A Text channel with `TargetHandleType = Room` (2) and a stable `TargetID` for the group.
- **Incoming and requested channels must agree.** `EnsureChannel` for a Room with a given `TargetID` must return the *same* channel that carries the group's incoming messages, or open one that can send immediately.
  - Messages requests rooms with `ensureTextChatroom(TargetID)`.
  - Haze broke this twice: it resolved the requested handle in the wrong handle repository, and it opened a send-less conversation instead of joining.
- **Group name:** list both `Channel.Interface.Room2` and `Channel.Interface.RoomConfig1`, and publish `RoomConfig1.Title`. Emit `PropertiesChanged` when the title changes.
  - commhistoryd copies the title into the group's `chatName`. Messages' conversation list reads it as the model's `chatName` role, which libcommhistory's `ContactGroupModel` only has from 1.22.2.4 (patch 0003); before that the list showed the room's remote ID. Notifications use it too.
  - Without both interfaces, commhistoryd ignores `Title`.
- **Senders:** an incoming room message's sender is the member's contact handle. commhistory stores that member's ID as the event's remote UID, while the group's remote UID stays the room ID.
- **Own room messages** follow the one-to-one rules above: self handle, no scrollback, no echo report.

### Accounts and contacts

- Accounts: a Settings account plugin (provider, service and QML pages; service keys `telepathy/manager`, `telepathy/protocol`, `telepathy/param-*`). `telepathy-accounts-signon` exports the account to Mission Control.
- Stock Sailfish has **no interactive Telepathy authentication handler**. Any login that needs user interaction (codes, QR or device linking) must happen in the account plugin through a helper process, before the CM connects. See the Telegram login helper in `login-helper/`.
- **Contact names:** contactsd's Telepathy plugin copies the CM's roster (ContactList) into a per-account `telepathy` contacts collection.
  - Messages resolves names by online account (account path, remote UID) and only searches aggregate contacts. Those are also the contacts the People app lists.
  - A group would get a name in the conversation header only if it were a roster contact, which would make it visible in People. That option is deferred.

## Platform fixes already in place

These are open-source rebuilds that replace Jolla's builds. Each fork's change is a `0001-*.patch` in `packaging/<package>/rpm/`, and the sources live in `~/code/projects/<name>` on branch `sailfish`. None of them depend on the protocol.

| Package | Version | Fix |
| --- | --- | --- |
| `commhistory-daemon` | 0.9.6-1.17.4.1 | Room messages stay in one conversation per room; before, each sender got their own conversation. |
| `libcommhistory-qt5` | 1.13.1-1.22.2.1 | A room's recipients stay the room itself, instead of growing with every sender. Without this, Messages offers no reply field. |
| `nemo-qml-plugin-messages-internal-qt5` | 0.1.32-1.8.1.1 | Requests a room channel when the remote UID is logged as a room, and the handler accepts room channels. |

An OS upgrade replaces these with Jolla's builds, so rebuild them against the new versions.

Since 2026-12-25 the Messages patch (`messages-patch/`, applied by Patchmanager) is a required part of the set: `sailfish-telepathy-messages` requires it. It draws what Messages has no view for, such as reactions, quotes and the edit and reply actions, from data the open-source components keep. Plain messaging (text, media, groups, receipts, the cover) never depends on it. With the patch missing, or broken after an OS update, those extras are not shown but nothing is lost. We ship only the diff, never Jolla's QML. Before an OS upgrade the patch is unapplied, and it is refreshed for the new Messages if needed.

## Known gaps (Messages UI, proprietary)

- The conversation header for a group shows its remote UID: `CurrentConversation.qml` joins the recipients' names and ignores `chatName`.
- Group messages show no sender name.
- Details and the roster-contact alternative: [telepathy-architecture.md › Deferred](telepathy-architecture.md#deferred-group-chat-ui-that-needs-patchmanager).

## Device workflow (Xperia 10 III, Sailfish OS 5.2.0.22)

- Build: `packaging/build.sh <package>` with SDK target `SailfishOS-5.2.0.22-aarch64`. Pin upstream tarballs in `packaging/sources.txt` and give replacement packages a release above Jolla's (for example `1.22.2` becomes `1.22.2.1`).
- Install: `devel-su pkcon -y -p install-local ~/<rpm>` (run by the user).
- Restart after installing:
  - CM: kill it and Mission Control respawns it. If the account stays offline, run `mc-tool request <account> available`, backgrounded with `nohup`, because it can hang ssh.
  - commhistoryd: `systemctl --user restart commhistoryd`.
  - Messages runs prestarted: `systemctl --user restart jolla-messages.service`. Closing the window is not enough.
- Debugging:
  - The user journal is empty for these services. Run a test build of the CM by hand with stderr going to a file, then filter it strictly.
  - Read the commhistory database read-only with `python3` and `sqlite3` (`~/.local/share/commhistory/commhistory.db`, `?mode=ro`):
    - `Groups.type` 2 means a room; `Events.direction` 1 means inbound and 2 outbound.
    - Print only IDs, counts and shapes.
  - The contacts database is privileged and not readable over ssh.
- Privacy: never print message text, login codes, phone numbers, contact names or chat names from the device. Debug output from protocol libraries contains them.
