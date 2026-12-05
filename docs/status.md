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
| Start a chat with someone who has not written | ◐ found, offered in New Message and sent to; a number linked to its account by discovery is one contact and one chat, kept where it began; someone who writes first is linked at once (P8c-2a–2f) | ✔ |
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
    - **Not pursued: why replies carry no PNI signature.** Neither reply checked on the device carried one, so P8c-2c's path is unseen. Signal's Android app signs replies and delivery receipts once our message reached its PNI, but our back end keeps no log of why libsignal-service would skip one. P8c-2f links such a reply by looking the numbers up again, so the signature is not needed.
9. **P9, recovery basics.** Document backing up `~/.local/share/telepathy-signal/<number>/`; the account page says plainly when a number still has registration lock from another Signal app.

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

An audit on 2026-12-05 found Signal's features tested whole: `session.rs` runs the back end against a fake Signal, and `tst_connection` the connection over D-Bus against a fake back end. Telegram's are split across Haze, tdlib-purple and commhistory patches, several untested; some suites never run in a build; and nothing automated runs the whole chain from Messages to commhistoryd.

1. **A1, acceptance matrix:** `docs/acceptance.md` maps each feature row, per network, to its automated tests and its phone check.
2. **A2, every suite runs:** `%check` for tdlib-purple and the account plugin's QML tests; one script for the host-only Rust suites (telepathy-signal's back end, signal-register).
3. **A3, P3 tests:** reading on another device clears the phone (tdlib-purple 0008, Haze 0018).
4. **A4, P4 tests:** edits and deletes in place (tdlib-purple 0009 and 0010, Haze 0019 and 0020).
5. **A5, the other Haze gaps:** 0016 (read in Messages tells tdlib-purple), 0015 (shared documents kept until sent), 0010 (rooms resolved when requested), 0008 (message text kept out of logs).
6. **A6, Signal across the FFI:** the connection against the real Rust back end with a fake Signal; the FFI tests now only call each function once.
7. **A7, release check run:** a phone checklist covering every feature row on a fresh install, which R8 then follows.

## Order

P1–P3 first: small and seen daily. Then P4 and P5 together, P6, P7, P8, P9 and P10. A device check round for the ◐ rows can go alongside. Milestone A comes before R1.
