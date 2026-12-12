# Media (images, videos, documents) for Telegram and Signal

**Status:** receiving and sending work for both services, 2026-12-01 (see [What we built](#what-we-built)). The research below was written before any of it. **[V]** means verified in local source, **[A]** means an assumption to check on the device.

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

## What we built

Media lives where the phone's own apps look, and the message text tells about it, because Messages shows IM messages as text only (P0).

**Receiving (M1, M2)**
- Received images go to `~/Pictures/Signal` or `~/Pictures/Telegram`, videos to `~/Videos/…`, audio to `~/Music/…`, and other files to `~/Documents/…`. Gallery, the video player and Documents show them. The message text says what arrived and where, such as "[image] saved in Pictures/Signal".
- **Signal:** telepathy-signal downloads attachments through Presage, up to 100 MB each. A larger one is noted as "too large to download".
- **Signal, disappearing chats:** media is never saved, since a saved copy would outlive the message. The note says "… not saved: disappearing message".
- **Telegram:** Haze saves what tdlib-purple downloads: inline images from purple_imgstore, and files from its `file://` links (Haze patch 0013).
- **Checked on the device:** Telegram photos land in Gallery. The rest is listed in [device-checks.md](device-checks.md).

**Sending (M3), checked on the device for both services**
- The package `sailfish-share-signal` adds a "Signal" and a "Telegram" entry to the Share menu (Gallery, Camera, Files) for each enabled account. The page `ChatShare.qml` lists the account's conversations from commhistory and takes an optional caption.
- **Files arrive as descriptors.** `sailfish-share` runs unsandboxed. The page calls `replaceFileResourcesWithFileDescriptors()`, which makes each resource a map of `fileDescriptor`, `name`, `size` and `type`, then passes `toConfiguration()` over D-Bus, as the MMS share does.
- **Signal:** `io.github.sailfish_telepathy.Signal.Share.ShareFiles(chat, configuration, caption)` on telepathy-signal's bus name, at `/io/github/sailfish_telepathy/Signal/<number digits>`. It sends all files, with the caption, in one Signal message.
- **Telegram:** `io.github.sailfish_telepathy.Haze.Share.ShareFiles(account, chat, configuration, caption, eventId)`, under its own bus name `io.github.sailfish_telepathy.Haze` (Haze patches 0014 and 0015). Haze copies each file into `~/.cache/telepathy-haze/share/`, because tdlib uploads from a path.
  - JPEG and PNG images up to 10 MB, Telegram's photo limit, go out as photos through `<img id>` markup. tdlib-purple puts the text after an image on it as its caption.
  - Other files go out as documents through libpurple's file sending, with no caption. A caption without photos goes first, as its own text message.
  - Groups are told apart by libpurple's buddy-list chat entries.
- **Checked on the device 2026-12-12 (release 0.1.0):** a photo with a caption to a Telegram group arrives as a photo with the caption. A 17 MB JPEG goes to Telegram as a document with its caption, and to a Signal group as an image, shown once. The Signal share is stored delivered (`status` 3; Messages draws no ticks for chat messages). In flight mode the page shows the error under the caption, and the Telegram entry is stored as failed. A disabled account is not offered in the Share menu. The copy Haze kept of the shared document was gone an hour later.
- **Several files in one share** can't be tried from the stock apps: Gallery and Files share one item at a time. The plugin declares multiple files.

**The Messages entry**
- **commhistoryd misses a send on a channel it doesn't watch yet,** and a share often opens a new channel. The fix is the `x-commhistory-event-id` header, which is what Messages itself uses: the entry exists before the send, and MessageSent names it, so it is stored exactly once.
- **Telegram:** the page creates the entry with `CommGroupManager.createOutgoingMessageEvent` and marks it sent or failed after the call. Haze can't write commhistory itself.
- **Signal:** telepathy-signal writes the entry itself through libcommhistory, in the chat's existing conversation, then announces it. The share page lists only existing conversations.
- The text is the caption, then a line per file, such as "[image] view.jpg". commhistoryd keeps the entry's text, not the announced one.

**Lessons from the device**
- **The resource shape:** a map holding the descriptor, not a bare descriptor.
- **tdlib needs the document after the upload.** tdlib-purple ends the transfer once the file is uploaded, and only then sends the message. Haze therefore keeps an uploaded copy for an hour, deletes a cancelled one at once, and clears any leftovers at start-up.
- **Double taps sent twice:** the page now ignores taps while a share is sending.

**Not done**
- Telegram videos and audio go as documents. Sending them as playable videos or audio needs a small tdlib-purple patch.
- No delivery or read state on Telegram shares yet.
- Showing media inline in Messages, or an attach button there, would need the proprietary QML (see P0).

## Risks and open questions

- **Messages ignores IM parts** (settled by P0): the text notes and the phone's own apps are the fallback.
- **Large files:** `get_attachment` holds the whole file in memory, hence telepathy-signal's 100 MB limit for both directions. Files cross D-Bus as descriptors, so D-Bus message size is no limit.
- **Exported copies:** media the user saves elsewhere escapes disappearing-message expiry. That is why Signal never saves media from disappearing chats: `~/Pictures` is indexed by the tracker.
- **View-once media:** the phone is the only Signal device, so there's nowhere else to view it.
- **Maintenance:** the Haze patches and the share page's use of `Sailfish.Share` and commhistory QML must be rechecked on each OS upgrade.
