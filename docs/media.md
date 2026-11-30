# Media (images, videos, documents) for Telegram and Signal

**Status:** research, 2026-11-30. Nothing is implemented yet. **[V]** means verified in local source, **[A]** means an assumption to check on the device.

## The gate

Stock Messages is proprietary QML, and the SDK sysroot doesn't include it. It is unknown whether it shows attachment parts on an IM event (`IMEvent`), and it gives IM chats no attach button **[A]**. Everything below depends on step P0.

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

- **P0, the rendering gate.** Read the installed Messages QML for `messageParts`, `MMSEvent` and the conditions for the attach button. Then add one `IMEvent` with an image part to a test account through libcommhistory, and check that Messages shows and opens it.
- **P1, the commhistoryd fork.** Keep the attachment parts of IM messages, both received and our own sent ones, in `data/<id>/`, from inline bytes or a staged file path. Set a text fallback. A pure mapper turns Telepathy parts into text plus attachments, written test-first.
- **S1, Signal metadata.** Keep messages that carry only an attachment, with their content type, size and flags. View-once messages and stickers get a placeholder.
- **S2, Signal download.** A size limit, a 0600 staging file, then Telepathy parts. Media in disappearing chats expires with its event (milestone 6).
- **S3, Signal sending.** `SendMessage` accepts attachment parts, uploads them, and reports failures truthfully.
- **T1–T3, Haze.** Images become parts. Then documents and videos, from tdlib-purple's file links. Then sending: images as Telegram photos, other files as documents. See `telepathy-haze/PLAN.md` steps 9–10.
- **X1, the share plugin for both accounts.** Pick a conversation, then call `SendMessage` with the attachment on that account's Text channel.

## Risks and open questions

- **P0 may show that Messages ignores IM parts.** Then we need a fallback: text placeholders plus a separate viewer.
- **Large files:** D-Bus message size limits. `get_attachment` holds the whole file in memory.
- **Untested channel use:** whether a share plugin can send on a Text channel that Messages is handling.
- **Exported copies:** media the user saves elsewhere escapes disappearing-message expiry. Never save media to `~/Pictures` automatically, because the tracker indexes it.
- **View-once media:** the phone is the only Signal device, so there's nowhere else to view it.
- **Maintenance:** the commhistoryd fork must be rebuilt for each OS upgrade.
