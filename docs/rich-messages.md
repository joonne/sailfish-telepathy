# Richer incoming messages: replies, reactions, edits, deletes, history

**Status:** 9a and 9b done, 9c built (device check pending), the rest planned, 2026-12-01. **[V]** means verified in local source, **[A]** means an assumption to check.

## The limit: Messages sends plain text only

The Messages composer has no reply, reaction or edit actions, and its QML is proprietary (see [no Patchmanager](messages-integration.md)). This milestone is therefore about **showing** what others do, never doing it from the phone.

## Today

| | Signal (telepathy-signal) | Telegram (Haze + tdlib-purple) |
|---|---|---|
| Replies | Quote dropped: only the reply text shows **[V]** (`backend/src/incoming.rs` reads the body and attachments only) | Shown: a quote header ("> Ada wrote: …") above the reply **[V]** (`receiving.cpp` `quoteMessage`) |
| Reactions | Dropped: a reaction is a DataMessage without body or attachments **[V]** | Ignored by tdlib-purple **[A]** (no reaction updates handled) |
| Edits | Dropped: `EditMessage` is not a DataMessage **[V]** | Ignored: no `updateMessageContent` handling **[V]** |
| Delete for everyone | Dropped **[A]** | Ignored: no `updateDeleteMessages` handling **[V]** |
| History | Not possible: registered as primary device, Signal moves no history to it | Gaps after being offline are fetched (`fetchHistory`) **[V]**; older history is not imported |

## Approach

- **Signal edits and deletes the history in place.** telepathy-signal already writes (`HistoryWriter`) and erases (`HistoryEraser`) commhistory events by message token.
- **Reactions are silent lines** in the conversation, such as "Ada reacted 👍 to 'see you at…'". They are stored without a notification, like the disappearing-timer lines (`noticeParts`). A removed reaction leaves the earlier line.
- **Telegram goes through tdlib-purple and Haze.** Haze cannot write commhistory, so an edit is at best a silent "edited: …" line unless Haze learns to address events by token.
- **Privacy:** quoted and edited text is message content. It never goes to logs.

## Increments (each tested on the device)

1. **9a, Signal quotes** — done, checked on the device 2026-12-01. A reply shows "> Ada wrote:" and the quoted text on one line, then the reply; our own quoted messages say "You". Quoted media without text shows as "[image]" and the like (`backend/src/quote.rs`).
2. **9b, Signal edits and deletes** — done, checked on the device 2026-12-01. An edit replaces the text of the event with the original message's token (`HistoryWriter::replaceText`); a delete for everyone erases it (`HistoryEraser`). Presage blanks its own copy of a deleted message and stores edits itself. Known glitch: after a delete, the Messages conversation list kept showing the deleted text until the conversation was opened. libcommhistory announces the group update and recomputes the last message, so the cause is unconfirmed; next step is a D-Bus monitor during a delete, and comparing with a delete made in Messages itself.
3. **9c, Signal reactions.** A silent line naming the reactor, the emoji and the start of the message reacted to. Built in release 28; device check pending. A removed reaction leaves the line; a disappearing message is not quoted.
4. **9d, Telegram reactions, edits and deletes.** A tdlib-purple patch for the updates, shown through Haze as silent lines. Check first which tdlib updates tdlib-purple 1.8.35 delivers.
5. **9e, Telegram history import (optional).** Recent history for each chat on first login, stored without notifications and without duplicating what commhistory has. Decide after 9d.
