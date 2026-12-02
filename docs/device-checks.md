# Device checks still to do

**Status:** 2026-12-01. These features are built and unit-tested, but not yet tried on the phone. Tick one off by moving it to the doc that describes the feature. Check the history by IDs and counts only, never by message text (see [messages-integration.md](messages-integration.md)).

Several need a friend to send something; marked *(friend)*.

## Signal

**Disappearing messages** (milestone 6, [signal-architecture.md](signal-architecture.md))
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

**Groups** (milestone 5)
- [x] Accepting an invitation sent to our phone number moves the group to the account's groups (checked 2026-12-01).
- [x] Tapping a group on the account page opens its conversation in Messages, and sending there works, also in a group joined moments ago (checked 2026-12-02).
- [ ] *(friend)* Accepting an invitation from the account page makes the group's messages arrive.
- [ ] *(friend)* Declining one removes it from the account page.

**Sharing**
- [ ] A share to a Signal group arrives, and shows once in the group's conversation.
- [ ] Delivery ticks appear on a shared message.
- [ ] Several files in one share arrive as one message.
- [ ] With the account offline, the page says it could not share.

## Telegram

**Receiving media**
- [ ] *(friend)* A PDF lands in Documents/Telegram, and the message says so.
- [ ] *(friend)* A video lands in Videos/Telegram.

**Sharing**
- [ ] A photo with a caption to a group arrives as a photo with the caption.
- [ ] Several photos in one share: the caption goes on the first only.
- [ ] A JPEG over 10 MB arrives as a document.
- [ ] Delivery ticks appear on a shared message (not expected yet: see [media.md](media.md)).
- [ ] A shared document's copy is gone from `~/.cache/telepathy-haze/share/` an hour after sending.
- [ ] With the account offline, the page says it could not share, and the entry in Messages shows as failed.
