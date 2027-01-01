# Device checks still to do

**Status:** 2026-12-01, updated 2026-12-12. These features are built and unit-tested, but not yet tried on the phone. Tick one off by moving it to the doc that describes the feature. Check the history by IDs and counts only, never by message text (see [messages-integration.md](messages-integration.md)).

Several need a friend to send something; marked *(friend)*.

## Signal

**Disappearing messages** (milestone 6, [signal-architecture.md](signal-architecture.md)). All need a friend: only a contact can set a chat's timer, and on 2026-12-12 no chat had one.
- [ ] *(friend)* Received with a timer: stays until read in Messages, then disappears from Messages when the timer runs out.
- [ ] A message sent in a chat with a timer disappears that long after the send.
- [ ] A timer change from the friend shows as a silent "Disappearing messages set to …" line, without a notification.
- [ ] Expiry survives a restart: a message due while telepathy-signal is stopped goes once it is back.
- [ ] An expired message is gone from Presage's store too (count the store's messages, not their text).
- [ ] Shared files in a chat with a timer expire like messages.

**Receiving media** ([media.md](media.md))
- [ ] *(friend)* A photo lands in Gallery, under Pictures/Signal, and the message says "[image] saved in Pictures/Signal".
- [ ] *(friend)* A video, an audio clip and a PDF land in Videos, Music and Documents under Signal.
- [ ] *(friend)* Media in a disappearing chat is not saved, and the message says so.
- [ ] *(friend)* A file over 100 MB is noted as too large to download.

**Linking a number to its account** (P8c, [status.md](status.md))
- [ ] *(someone new)* A reply that carries a PNI signature links their chat begun at the PNI to their account, and the next message lands there (P8c-2c; no reply seen so far carried one).
- [ ] *(someone in the address book)* Their first message, bringing a profile key, links them at once, and a reply lands in the same chat (P8c-2f).

**Groups** (milestone 5)
- [x] Accepting an invitation sent to our phone number moves the group to the account's groups (checked 2026-12-01).
- [x] Tapping a group on the account page opens its conversation in Messages, and sending there works, also in a group joined moments ago (checked 2026-12-02).
- [ ] *(friend)* Accepting an invitation from the account page makes the group's messages arrive.
- [ ] *(friend)* Declining one removes it from the account page.


## Telegram

**Account** (P10d moved the sign-in steps into `TelegramSignIn.qml`)
- [ ] Adding a Telegram account from scratch in Settings works: phone number, code, and the 2FA password if set.

**Reading elsewhere** (P3)
- [ ] *(friend)* Reading a chat in Telegram Desktop marks its messages read in Messages and removes their notifications.

**Auto-delete** (P5; Telegram's shortest timer is a day)
- [ ] *(friend)* A message in a chat with auto-delete disappears from Messages when its time runs out.
- [ ] One that runs out while Haze is not running is gone after the next connect.

**Receiving media**
- [ ] *(friend)* A PDF lands in Documents/Telegram, and the message says so.
- [ ] *(friend)* A video lands in Videos/Telegram.

## Both

**Reactions**
- [ ] *(friend)* A reaction shows in the conversation as a silent line naming who reacted, the emoji and the start of the message, without a notification (Signal 9c, Telegram 9d-3, [rich-messages.md](rich-messages.md)).

## The Messages patch, after every patch or Sailfish OS change

Not ticked off: repeat these whenever the patch or Messages changes (a new patch release, a Sailfish OS upgrade). Its pages import Messages' own Sailfish.Messages module, which the SDK lacks, so only their logic is unit-tested (`poc-tools/qmltest.sh` in the POC); this list covers the rest. Check on Telegram and Signal.

- [ ] Patchmanager applies "Messages: Telegram and Signal" without errors, and Messages starts after the restart.
- [ ] Without the patch applied, plain messaging still works: received messages show, a reply goes out.
- [ ] A group's header names the group, and messages in it name their senders.
- [ ] Sent messages show sent, delivered and read marks.
- [ ] A reaction shows under its message; React, Reply, Edit and Delete are in a message's menu and work.
- [ ] A reply shows its quote; tapping the quote scrolls to the message.
- [ ] An edited message says "edited" on a line under its time, and its text keeps its full width.
- [ ] A group event (someone joined or left, a new title or picture) shows as a centred line, without a notification.
- [ ] Received photos and files show under their message.
- [ ] Typing shows who is typing.
- [ ] The group page (swipe left in a group): picture, description, members with their count, owner and admins first with their titles or roles.
- [ ] Tapping a member on the group page opens their card; one not in People has Save and Link, and the card names the network.
- [ ] Group chats in the conversation list are named by their network ("Telegram", "Signal").
