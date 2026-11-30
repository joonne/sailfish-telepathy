# Media (images, videos, documents) for Telegram and Signal

**Status:** research, 2026-11-30. Nothing is implemented yet. **[V]** means verified in local source, **[A]** means an assumption to check on the device.

## The gate (P0), checked on the device 2026-11-30

Stock Messages can't show attachments for Telepathy IM accounts **[V on the device]**:
- `pages/conversation/MessagesView.qml` picks the delegate by **account**: `sourceComponent: isSMS ? smsDelegate : imDelegate`, where `isSMS` is `MessageUtils.isSMS(localUid)`. That checks for `/ring/tel` (`Sailfish/Messages/MessageUtils.qml:133`), so it's true only for the modem's account.
- Only `SMSMessageDelegate.qml` handles `messageParts`, attachments and MMS progress. `IMMessageDelegate.qml` shows `freeText` in a `LinkedText` and nothing else.
- Links in `LinkedText` open through `Sailfish/TextLinking/LinkHandler.qml`. Any scheme other than `tel:`, `sms:` and `mailto:` goes to `Qt.openUrlExternally()`, which opens the phone's own app for the file type.
- `LinkedLabel`'s parser (compiled into `libsailfishsilica`) links `https://` but **not** `file://`. A test message with both, written through libcommhistory into a test conversation and removed afterwards, showed only the web link as a link.

Attachment parts on IM events, which steps P1–S3 below assumed, therefore never appear in Messages. Patching the QML is ruled out.

## What exists

**commhistory stores attachments for any event type [V]**
- `CommHistory::MessagePart` has a content ID, content type, path and size (`libcommhistory/src/messagepart.h:58-91`). Parts are saved for every event type (`databaseio.cpp:407`, `434-466`).
- The QML model exposes them through the `messageParts` role (`eventmodel.cpp:65`, `255-268`, `290`).
- Files go in `~/.local/share/commhistory/data/<eventId>/` (`commhistorydatabase.cpp:367-375`). MMS hard-links each part there and falls back to copying (`commhistory-daemon/src/mmshandler.cpp:432-471`).
- When an event is deleted, commhistoryd's `FsCleanup` removes `data/<eventId>/`, and it also sweeps at start-up (`fscleanup.cpp:36-85`). Expiring an event therefore removes its media too.

**What reaches Messages today**
- **Telepathy IM channels:** commhistoryd keeps only the text (`textchannellistener.cpp:1205-1225`). Attachment parts are dropped **[V]**.
- **Sending from Messages:** text only (`nemo-qml-plugin-messages/src/conversationchannel.cpp:287-305`) **[V]**.
- **MMS:** it always sends through the modem's account (`mmshandler.cpp:667-671`), so it can't serve IM **[V]**.
- **Telegram:**
  - tdlib-purple downloads photos inline. It shows them as `<img id>` or `<img src="file://">`, and other files as `<a href="file://">` links (`tdlib-purple/receiving.cpp:313-340`, `392-430`).
  - Haze replaces every image with `[image]` and offers only `text/plain` (`telepathy-haze/src/message-body.c:14-58`, `im-channel.c:570-573`) **[V]**.
- **Signal:**
  - Presage downloads and decrypts attachments with `get_attachment` (`third_party/presage/presage/src/manager/registered.rs:1566-1600`) and uploads them with `upload_attachments` (`:1403-1429`) **[V]**.
  - telepathy-signal drops messages without text, including messages that carry only an attachment (`backend/src/incoming.rs`).

**Native features to reuse**
- **Share plugins** (Transfer Engine `SharingPluginInterfaceV2`, `Sailfish.Share`): "Share → Signal / Telegram" from Gallery, Camera and Files. This is the only fully open way to *send* media.
- **Sailfish.Pickers,** for our own pages.
- **commhistoryd notifications,** using a text fallback such as "[image]", so notifications never show file names.

**Needs proprietary QML, which we won't patch**
- Showing IM parts inline, if Messages limits that to MMS **[A]**.
- An attach button in IM chats.
- Download progress, and save or open actions.

## Plan (each step tested on the device)

The open-components route is to keep media where the phone's own apps look, and to tell about it in the message text.

- **M1, receive into the phone's folders.** Received images go to `~/Pictures/Signal` (or `Telegram`), videos to `~/Videos/…`, other files to `~/Documents/…`. Gallery, the video player and Documents show them. The message text says what arrived and where, such as "[image] saved to Gallery: Signal". There is no tappable link, because `file://` isn't linked. Signal: download through Presage. Telegram: from tdlib-purple's `<img>` and `<a href="file://">` (Haze maps them to the text).
- **M2, expiry.** Media from disappearing chats is deleted with its message (milestone 6 schedule), including from the tracker index. Until then such media is not saved, only noted in the text.
- **M3, sending through a share plugin.** "Share → Signal / Telegram" from Gallery, Camera and Files: pick a conversation, then hand the file to that account's Text channel. Messages' composer stays text-only.
- The earlier steps P1 (keep parts in the commhistoryd fork) and S2/S3 parts delivery are dropped: Messages would never show the parts.

## Risks and open questions

- **P0 may show that Messages ignores IM parts.** Then we need a fallback: text placeholders plus a separate viewer.
- **Large files:** D-Bus message size limits. `get_attachment` holds the whole file in memory.
- **Untested channel use:** whether a share plugin can send on a Text channel that Messages is handling.
- **Exported copies:** media the user saves elsewhere escapes disappearing-message expiry. Never save media to `~/Pictures` automatically, because the tracker indexes it.
- **View-once media:** the phone is the only Signal device, so there's nowhere else to view it.
- **Maintenance:** the commhistoryd fork must be rebuilt for each OS upgrade.
