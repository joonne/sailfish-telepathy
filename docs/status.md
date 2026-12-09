# Status and parity plan

**Status:** 2026-12-04. Update this page when a feature lands or a device check passes.

## Signal and Telegram side by side

✔ works, checked on the phone · ◐ built, not checked on the phone · ✗ missing · — does not apply

| Feature | Signal | Telegram |
|---|---|---|
| Account in Settings | ✔ registers as the main device | ✔ phone, code, 2FA |
| 1:1 and group text | ✔ | ✔ |
| Contacts in People | ✔ profile names | ✔ |
| Contact avatars | ◐ in notifications (P7); not shown in People or Messages | ◐ in notifications; not shown in People or Messages |
| Start a chat with someone who has not written | ◐ found, offered in New Message and sent to; a number linked to its account by discovery is one contact and one chat, kept where it began; someone who writes first is linked at once, and a first reply lands there too (P8c-2a–2g) | ✔ |
| Group invitations | ✔ accept and decline, also to our number | — added directly |
| Groups list on the account page, opening in Messages | ✔ | ✔ (P6) |
| New group shows in Messages before its first message | ✔ | ✔ when opened from the account page (P6) |
| Delivery and read ticks on sent messages | ✔ | ✔ read state in private chats (P2); Messages shows no ticks for chat messages |
| Read receipts we send | ✔ when read in Messages (P1) | ✔ when read in Messages (P1), not on arrival |
| Reading elsewhere clears the phone | — no other devices | ◐ (P3) |
| Received media saved to Gallery, Videos, Music, Documents | ◐ | ✔ |
| Sending files from the Share menu | ✔ | ✔ videos and audio go as documents |
| Replies shown with the quote | ✔ | ✔ |
| Edits | ✔ in place | ✔ in place (P4) |
| Delete for everyone | ✔ removed | ✔ removed (P4) |
| Reactions | ◐ | ◐ |
| Disappearing messages | ◐ | ◐ auto-delete follows from P4 deletes (P5) |
| Other devices (Desktop) | ✗ the phone is the only device | ✔ |
| Older history | — impossible as the only device | ✗ only gaps are fetched |
| Recovery | ✗ no PIN or registration lock; store backup undocumented | ✗ a revoked session stays connecting |
| Calls | ✗ | ✗ see [calls.md](calls.md) |

Signal is ahead on ticks, in-place edits and deletes, groups and disappearing messages. Telegram is ahead on starting chats, other devices and (probably) avatars.

**Stock Messages behaviour, not a gap:** New Message finds Telegram and Signal contacts by name (contactsd's chat accounts on the contact card), but, as for SMS, it shows no earlier messages until the first one is sent: it is a composer (checked 2026-12-03).

## Parity increments

Each one is tested first (unit tests, then the phone) and presented before the next. The first check of each settles an assumption before any code.

### Telegram catching up

1. **P1, read receipts when read in Messages** — done, checked on the device 2026-12-05 for Signal and Telegram: reading in Messages shows the message read to the sender. Signal never sent read receipts (only delivery); telepathy-signal now sends them once commhistory has the message read. Telegram: commhistoryd announces `ConversationRead` (patch 0002), Haze passes it to tdlib-purple's new `mark-read` signal (patches 0016 and 0006), and focus-based receipts are off under Haze.
   - Check: when does tdlib-purple send `viewMessages` under Haze? It waits for libpurple's conversation focus (`sendConversationReadReceipts`), which Haze never gives, so receipts may go on arrival or never.
   - Fix: send them when Messages acknowledges the messages (Telepathy `AcknowledgePendingMessages`), as telepathy-signal does: a Haze patch calling into tdlib-purple, through a plugin action or signal like the message-token one.
2. **P2, read ticks on sent messages** — done, checked on the device 2026-12-05: a message sent from Messages and read on the peer's phone is stored read and delivered in the history (`readStatus` 1, `status` 3). Messages shows no ticks for chat messages, so the check reads the history database. Messages sent from another Telegram app arrive with Telegram's token and are not followed. Haze gives each sent message its own token and tells tdlib-purple right before sending (`outgoing-token`); tdlib-purple follows it to the final message ID and, on `updateChatReadOutbox`, reports `message-read`; Haze sends a Read delivery report and commhistoryd marks the message read (patches 0017 and 0007). Private chats only; tokens are kept in memory, so messages sent before a Haze restart get no tick; Telegram reports no delivery to the phone, so there is no delivered tick.
3. **P3, reading elsewhere clears the phone** — built 2026-12-03, device check pending. tdlib-purple reports `updateChatReadInbox` as `chat-read` (patch 0008), Haze announces `ReadElsewhere(token)` on the bus (patch 0018), and commhistoryd marks the received messages up to it read and removes the conversation's notifications (patch 0003). (A slow Haze restart seen then came from how it was restarted: a blocking `mc-tool reconnect`.)
4. **P4, edits and deletes in place** — done, edits and deletes checked on the device 2026-12-03. Group messages now carry tdlib-purple's message token too (which P1 and P3 also need in groups). An edit becomes a silent message superseding the original, which commhistoryd edits in place keeping its time and read state; a delete for everyone becomes `MessageDeleted(token)`, which commhistoryd removes. Our own messages sent from the phone are named by Haze's token, kept for the session: after a Haze restart, edits of earlier ones arrive as a new message (shown as ours). Patches: tdlib-purple 0009–0011, Haze 0019–0020, commhistoryd 0004–0005.
5. **P5, Telegram's auto-delete timer** — covered by P4, device check pending (Telegram's shortest auto-delete is a day). When a message's auto-delete period ends, tdlib deletes it with `updateDeleteMessages(is_permanent=true, from_cache=false)` (`MessagesManager::ttl_loop` → `delete_dialog_messages` → `send_update_delete_messages`) **[V]** tdlib 1.8.35 source, the same update as a delete for everyone, which P4 removes from the history. Open: whether messages that expire while Haze is not running are reported at the next start **[A]**.
6. **P6, Telegram groups on the account page** — done, checked on the device 2026-12-03. Haze lists the account's group chats (`ListGroups`, patch 0021); tapping one asks commhistoryd for its room conversation (`EnsureRoom`, patch 0006), made as a room channel would make it, then Messages opens it as a group. Conversations are made only on tap, not for every group and channel at connect. Account plugin release 4.

### Signal catching up

7. **P7, avatars** — done 2026-12-03, telepathy-signal release 36. Profile pictures are fetched when a peer is named and offered through Telepathy's Avatars interface (token = SHA-256); contactsd fetched all of them (15 of 21 contacts had one), as it does Telegram's. Group pictures are left out (rooms are not in People). Peers without a stored profile key get none.
   - **People and Messages show no chat-account pictures**, for Telegram as for Signal; only notifications do. qtcontacts-sqlite promotes avatars to the merged contact (`QContactAvatar` is not in `getUnpromotedDetailTypes`), so the choice is in how the contacts QML plugin (nemo-qml-plugin-contacts, open source) or the proprietary UI picks a picture. Next step: read nemo-qml-plugin-contacts' avatar choice.
8. **P8, starting chats: contact discovery.**
   - **P8b, building with `cdsi`** — done 2026-12-03, telepathy-signal release 37; sending and receiving checked on the device. BoringSSL's bindings are generated on a PC (the SDK has no libclang) and taken by boring-sys from the joonne/boring fork. SQLCipher uses its Rust crypto provider so as not to clash with BoringSSL; that code needed an aarch64 fix (`c_char`), in the joonne/rusqlite fork.
   - **P8c, discovery:** a chat started from New Message or People with a phone number finds the Signal account, and Signal contacts are searchable by name there.
     - **P8c-2a, finding people** — done 2026-12-04, telepathy-signal release 39; checked on the device: 56 address-book numbers found, shown on their People cards and offered by name in New Message. At connect, at most once a day, telepathy-signal reads the address book (the privileged contacts database: D-Bus starts it through `invoker` with a mapplauncherd privileges entry), looks the numbers up on Signal and lists the people found with their address-book name and number. A number alone gives only the phone number identity (`PNI:<uuid>`); the lookup names the accounts we hold profile keys for, which come back as their ACI and keep their chats (Presage fork: `discover_contacts`).
     - **P8c-2b, first message to a PNI** — done 2026-12-04, telepathy-signal release 40; checked on the device: sent from New Message, delivered as a message request, and the reply arrived (in a new conversation under the ACI). Sent without sealed sender, with our profile key. No delivery or read ticks: receipts come from the ACI.
     - **P8c-2c, the reply** — built 2026-12-04, telepathy-signal release 41; device check pending with someone new. A message from an account with a verified PNI signature links the two (kept in `links` in the account folder); the account is then reported by the chat's PNI and written to as itself. Signal's apps sign only until we acknowledge a signed message, so a signature missed (as by release 40) leaves the chats split.
     - **P8c-2d, linking through discovery** — done 2026-12-04, telepathy-signal release 43; checked on the device with two people: once their reply gave us their current profile key, the next discovery found the number as their account and linked it to the chat begun at the PNI; the next message landed there. Neither reply carried a PNI signature, so P8c-2c's path is still unseen. A long-standing friend's new messages go to the new chat, not the one with history.
    - **P8c-2e, the chat is kept where it began** — done 2026-12-04, telepathy-signal release 44; checked on the device: the long-standing friend's contact went back to the conversation with the history, and the person first written to at the PNI stayed there. The two contacts were not a name problem: the account's old entry stayed in the contact list until the connection was made again. A link is decided by which ID's chat in Presage's store began first, and decided again whenever it is made, so links release 43 wrote turned at the next lookup.
    - **P8c-2f, linking at once** — built 2026-12-05, telepathy-signal release 46; device check pending until someone in the address book writes first. A message bringing a profile key from someone not yet linked, while some numbers gave only their PNI, repeats the last lookup with that key (Presage saves the key only after fetching the profile, so it is passed along); once per sender per connection. The day's lookup result is handed to the back end before connecting, so a reconnection, or a message waiting there, can repeat it.
    - **P8c-2g, a reply waits for its link** — done 2026-12-08, telepathy-signal release 50; checked on the device: with the links deleted, two messages sent while the account was off landed in the chat begun at the PNI. After a re-registration the links are gone and people's first replies came in under their account, in a chat of their own: the repeated lookup ran beside the message, which was delivered first, and a message waiting at connect came before any lookup, so none was repeated. Such a message now waits for the first lookup of the connection and then for its repeated lookup, at most 15 s each.
    - **Not pursued: why replies carry no PNI signature.** Neither reply checked on the device carried one, so P8c-2c's path is unseen. Signal's Android app signs replies and delivery receipts once our message reached its PNI, but our back end keeps no log of why libsignal-service would skip one. P8c-2f links such a reply by looking the numbers up again, so the signature is not needed.
9. **P9, recovery basics.**
   - **P9a, when the registration lock runs out** — done 2026-12-05 (signal-register, in its next build). Registration already said when a number has registration lock from another Signal app; it now adds how long the lock has left, as Signal gives it: "…or wait about 6 days for the lock to run out." No phone check without a locked number.
   - **P9c, removing a Signal account leaves nothing behind** — done 2026-12-07, signal-register release 5 and sailfish-account-signal release 14; checked on the device: a cancelled delete kept the data, a delete from the account page removed it, and after a delete from the Accounts list the next registration went through. Settings gives no word of a finished removal, so the account page's Delete calls signal-register's `Forget`, which deletes the number's store once Mission Control no longer lists the account (checking every 2 s for 30 s; nothing if the delete was cancelled). A delete from the Accounts list never reaches our code: each registration first deletes stores whose number has no account in Mission Control. A number whose account is still there now says so instead of "Registration failed". The captcha page waits for a page animation before closing: twice it stayed on the browser's error page after passing (not seen since; the fix is untested on the device).
   - **P9b, backup and restore** (next): `docs/recovery.md` on backing up `~/.local/share/telepathy-signal/<number>/`.

### Signal PIN (P11)

The proper way to change Signal's main device: a PIN backs the account key up to Signal's SVR2, so a re-registration anywhere (Sailfish or the official app) keeps the account, and with the Storage Service its profile, contacts and groups; registration lock stops a SIM swap taking the number. Message history still does not move (that is Signal's device transfer, which Presage lacks). libsignal has the parts (`AccountEntropyPool` and the keys derived from it, `PinHash`, an SVR2 client); libsignal-service-rs lacks SVR2 auth for a registered account and Storage Service writes; Presage keeps an account key (`account_entropy_pool`) for a primary device too.

1. **P11-0, spike** (no product code): SVR2 backup and restore of a key from a host program on a test account; what the official app left in the account's Storage Service; what Signal does with an old PIN backup when the number re-registers without the PIN. Done 2026-12-06: SVR2 auth (`GET /v2/backup/auth`), attestation, backup, restore and delete all work from our code with the pinned libsignal; the Storage Service had no manifest (404), so the official app left nothing to restore; re-registering the number without the PIN kept the same ACI and PNI, and the old SVR2 backup survived it and still decoded with the PIN (to the old key: Presage made a new one), so a PIN set elsewhere outlives a plain re-registration.
2. **P11-1, account key** — done 2026-12-07, telepathy-signal release 48; the account key stayed the same through the upgrade. That check may have run release 47 (an upgrade does not restart a running connection manager); release 50, which includes it, runs on the device and messages flow. Presage already kept a primary device's account key but gave Signal no recovery password with the account attributes it sends on each connection (nor does upstream); our fork (785e1a9) sends the one derived from the key. Signal's acceptance shows only in P11-4. Those attributes also always carry no registration lock, which the server takes as turning it off: P11-2 has to send it there.
3. **P11-2, set a PIN** on the account page: backs the key up to SVR2 and turns registration lock on. Phone check: registering the number elsewhere is refused as locked.
   - **P11-2a, the lock survives reconnects** — done 2026-12-09, telepathy-signal release 52 (Presage d879f32); installed on the device, the account reconnected. The store keeps whether registration lock is on under a key of its own (Presage's settings are saved over from memory by the running app), and the account attributes sent on each connection carry the lock derived from the account key while it is. Nothing sets it yet.
   - **P11-2b, back the key up under a PIN** — done 2026-12-09 in Presage (58f3409), not yet used. A PIN of at least four digits is hashed as Signal's apps do (Argon2, salted by the SVR2 username and enclave group) and the account key's SVR key is stored in the attested SVR2 enclave with ten tries. Unit tests cover the PIN and that the backup opens only with its PIN; the enclave itself is first reached in the P11-2d phone check.
   - **P11-2c, signal-register sets the PIN** — done 2026-12-09, signal-register release 6 (Presage 318d212), not yet called. `SetPin(phone, pin)` backs the account key up under the PIN, then turns registration lock on, sending the account attributes over HTTPS so the connection manager's websocket is not pushed off; Signal refusing them turns the stored lock back off. The PIN is never stored, and Presage's `Pin` no longer shows it in debug output.
   - **P11-2d, Set PIN on the account page** — done 2026-12-09, sailfish-account-signal release 16 with signal-register release 6. On the device the PIN was set (the backup login, the SVR2 backup and the lock all accepted by Signal), the store keeps the lock, the connection manager stayed connected meanwhile, and a restarted one reconnected sending the lock. That registering elsewhere is refused without the PIN is left to P11-4, so as not to move the account. Reopened, the page shows the lock is on and offers Change PIN (signal-register release 7 `HasPin`, sailfish-account-signal release 17), checked on the device.
4. **P11-3, keep the Storage Service current:** profile, contacts and groups, for a re-registration with the PIN to bring back.
5. **P11-4, re-register with the PIN on Sailfish:** a locked refusal asks for the PIN, restores the key from SVR2, registers with it, and restores from the Storage Service.
   - **P11-4a, restore the key with the PIN** — done 2026-12-09 in Presage (e417e0b), not yet used. With the SVR2 login a locked refusal gives, the backup is fetched from the attested enclave and opened with the PIN to the account's SVR key, whose registration lock token lets the registration through. A wrong PIN reports the tries left (SVR2 deletes the backup at none); a missing backup says so. The enclave itself is first reached in the P11-4e phone check.
   - **P11-4b, finish a locked registration** — done 2026-12-09 in Presage (ed21737), not yet used. Confirming is split into submitting the code and registering; a registration refused as locked can be sent again from the same verified session with the restored key, and then carries the lock the PIN set. The registration is saved only once Signal accepts it.
   - **P11-4c, a PIN step in registration** — done 2026-12-09, signal-register release 8 (Presage ed21737), not installed: the account page does not know the step yet. A registration refused as locked with the PIN backup's login asks for the PIN; it restores the key, registers with its lock, then backs a new account key up under the same PIN with the lock on again. A wrong PIN asks again with the tries left; no backup or no tries left fails with how long the lock lasts; an unreachable Signal asks again.
   - **P11-4d, PIN page in registration** — done 2026-12-09, sailfish-account-signal release 18. The "pin" state opens a page asking for the number's Signal PIN, showing why it is asked again (wrong PIN with the tries left, Signal unreachable).
   - **P11-4e, phone check** — done 2026-12-09, signal-register release 10 with sailfish-account-signal release 18. With the store backed up, the account removed and the number added again, Signal refused the plain registration as locked, the PIN page opened, and the PIN restored the key and let the registration through; the new account key was backed up under the same PIN, the lock is on again (the account page shows it), and the account connects. The first two attempts failed generically: registering wraps Signal's answer in a provisioning error, which signal-register did not look into (release 9 named the cause, release 10 fixed it). Re-registering gives new identity keys (contacts see a new safety number). Removing the account deleted its Messages history (6 conversations, 164 messages). Groups, contacts and the profile name did not come back: the group keys were only in the old store, as nothing writes them to the Storage Service yet (P11-3); a group reappears when a member posts in it. The backup could not have restored the old registration on its own: the registration flow does not adopt an already registered store, so the Settings account would have had to be created by hand. A message from a friend arriving after the re-registration is not yet checked.
   - **P11-4f, restore from the Storage Service** (after P11-3): right after a PIN re-registration, read the Storage Service with the restored key, so groups and contacts appear at once, then write it again under the new account key.
6. **P11-5, change or remove the PIN.**

Library parts go to the libsignal-service-rs and Presage forks, candidates for upstream. Phone checks re-register a number back and forth, so they want a second Signal number.

### Telegram recovery

10. **P10, re-login after a revoked session.** A Haze patch turns an unanswered login prompt during connect into an authentication failure, so Settings asks to sign in again ([telepathy-architecture.md](telepathy-architecture.md)).

### Larger, after parity

- Signal Desktop linking (Presage `link_secondary`); then sync messages for what is sent or read on Desktop.
- 9d-4: deleting our own message in Messages deletes it for everyone ([rich-messages.md](rich-messages.md)).
- Telegram history import (9e).
- Calls: spike C0, then Telegram (C1) and Signal (C2) ([calls.md](calls.md)).
- Upstream pull requests from the forks.
- Releases: sharing the work as a versioned RPM set ([release.md](release.md), increments R1–R11).

### Milestone A, acceptance check before the first release

An audit on 2026-12-05 found the features test-driven, with three gaps: some suites never run in a build, nothing tests telepathy-signal's C++ and Rust halves together (where release 42's dropped message came from), and some Telegram patches were checked on the phone only (P3, P4, Haze 0008, 0010, 0015, 0016; they get tests when next changed).

1. **A2, every suite runs** — done 2026-12-05. tdlib-purple's build runs our unit tests (20) and both account plugins' builds the QML tests (29); `run-host-tests.sh` runs the suites that stay on the PC (signal-register's, which need a dbus-daemon, and telepathy-signal's Rust back end). tdlib-purple's own whole-plugin suite is written for TDLib 1.7 and no longer compiles, so it is left out; porting it would be a project of its own.
2. **A6, Signal across the FFI** — done 2026-12-05, telepathy-signal release 47 (no change on the phone). The RPM build also builds the back end with its `scripted` feature, which reads what Signal would deliver from a script beside the account's store; `tst_endtoend` runs `PresageBackend` on it through the C interface. Its first two tests: a message arrives from its sender, and a linked person's message arrives under the PNI its chat began at, which fails with release 42's bug put back.
3. **Upgrades take effect** — done 2026-12-08, telepathy-signal release 51; checked on the device: installed with the account online, the old connection manager stopped, and the account was online again on the new one 23 s later. Switching the account off and on reuses a running manager, so the releases 48 and 49 checks may have run the code before them. An upgrade now stops it; Mission Control starts the new one and reconnects.

The phone checklist over every feature on a fresh install is part of R8.

## Order

P1–P3 first: small and seen daily. Then P4 and P5 together, P6, P7, P8, P9 and P10. A device check round for the ◐ rows can go alongside. Milestone A comes before R1.
