# Signal on Sailfish: architecture decision record

**Status:** proposed, 2026-11-26. Nothing is built yet.
**Scope:** Signal text messaging in stock Messages. Sailfish is either the **primary** Signal device, registered with a phone number, or (since 2026-12-21) a **linked** device of Signal on another phone; see [Linked device](#linked-device).
**Read first:** [messages-integration.md](messages-integration.md), the protocol-independent contract a connection manager has to meet.
**Code:** the connection manager lives in its own repository, [joonne/telepathy-signal](https://github.com/joonne/telepathy-signal) (split from this one on 2026-12-01 with its history).

## Decision

Write a **native Signal connection manager** with two parts:

- A **TelepathyQt service front end in C++**, like telepathy-morse.
- A **Rust back end** that uses Presage, linked in as a static library through a small C interface.

Registration runs in a **Settings account plugin** with a registration helper, the same pattern as Telegram. The helper uses the same Rust back end.

Do **not** use telepathy-haze with purple-presage for Signal.

```text
Signal service
    ↕ libsignal-service-rs / libsignal
Presage + presage-store-sqlite (SQLCipher-encrypted store)
    ↕ C interface (staticlib)
telepathy-signal: TelepathyQt5Service BaseConnectionManager / BaseConnection / Text channels
    ↕ D-Bus, contract in messages-integration.md
Mission Control ─▶ Messages handler + CommHistory observer ─▶ libcommhistory
                                                      ▲
telepathy-signal deletes expired events ──────────────┘  (disappearing messages)

Settings › Accounts › Signal (QML: number, captcha WebView, code)
    ↕ D-Bus
signal-register helper (same Rust back end) ─▶ writes the registered store
```

## Linked device

Decided 2026-12-21: as well as registering, the Settings account can link Sailfish to Signal on another phone. It uses the same building blocks: the account in Settings, signal-register, the Presage store per number and the connection manager.

- **signal-register links.** `Link(phone)` calls Presage's `link_secondary_device` and shows its `sgnl://linkdevice` URL as a QR code (state `qr`), which the other phone scans in Settings > Linked devices.
- **Never in a number's store.** `link_secondary_device` starts by clearing the store's registration, which on a primary store would reset its identity. So linking runs in a fresh `.linking/` folder. That folder becomes the number's store only if the scanning phone uses the number entered and the number has no store here yet; otherwise it is deleted.
- **The connection manager is unchanged** in how it opens the store (`load_registered`). A linked device receives what the main phone sends and reads as sync messages, which it handles already for Signal Desktop.
- **Primary-only features** are hidden for a linked account: linking further devices and the PIN with registration lock.
- **Never re-register or re-link by itself.** If the main phone unlinks Sailfish, the account reports an authentication error and Settings offers to link again. Registering the number here instead would move Signal off the other phone.

## Why not Haze + purple-presage

purple-presage (GPL-3.0, active, commit `eb332c1`, 2026-11-18) would reuse the Telegram pipeline. It fails the primary-device requirement:

- **It only links as a secondary device.** It has no registration code. A helper could register the store first, since its login does call `Manager::load_registered` (`src/rust/src/core.rs`).
- **It can wipe a primary identity.** If `whoami` fails, or the server answers `Unauthorized`, it falls back to `link()`. Presage's `link_secondary_device` starts with `store.clear_registration()`, which deletes the identity keys, sessions and pre-keys.
  - For a linked device that is harmless. For a primary it resets the Signal identity: every contact sees a new safety number, and pending messages are lost.
- **Its store is plaintext.** It opens `<purple_user_dir>/presage/<username>.db3` with the passphrase hard-coded to `None`.
- **It has no disappearing-message handling,** and its README says the contact list is currently empty because of presage#303.
- **Haze reports every group send as sent,** even when it fails (see messages-integration.md).

Every one of these would need a fork patch. With both Haze and the plugin forked, the reuse argument is gone, and the result is still built around a linked device.

## Why this native design

- **Presage supports primary registration.** `Manager::register` takes SMS or voice and a captcha, then `confirm_verification_code` registers a new main device (`presage/src/manager/registration.rs`, `confirmation.rs`, at commit `c16d00b`).
- **Presage has an encrypted store.** `presage-store-sqlite` builds with SQLCipher by default, and `SqliteStore::open_with_passphrase` sets the key.
- **The TelepathyQt service library is already on the platform.** The 5.2.0.22 `telepathy-qt5` package contains `libtelepathy-qt5-service.so.1`, and `telepathy-qt5-devel` contains `TelepathyQt5Service.pc` and the `BaseConnectionManager` and `BaseConnection` headers. So the manager adds no new platform library.
- **We control the whole Messages contract:**
  - stable `TargetID`s
  - own messages from the self handle, with no echo report
  - truthful delivery reports
  - de-duplication
  - rooms that publish `RoomConfig1.Title`
- **Disappearing messages are possible.** `libcommhistory-qt5-devel` is in the SDK (LGPL), so the manager can delete expired events from history itself.
- **Captcha has a precedent.** Whisperfish gets the captcha on Sailfish with a `Sailfish.WebView` page that loads `https://signalcaptchas.org/registration/generate` and intercepts the `signalcaptcha://` redirect (`qml/pages/RegistrationCaptcha.qml`). The account plugin can do the same.

**Alternatives rejected:**

- **Telepathy interfaces written directly in Rust with zbus.** This needs about ten interfaces written by hand: Connection, Requests, Contacts, ContactList, Aliasing, SimplePresence, Text, Messages, Room2 and RoomConfig1.
- **Wrapping Whisperfish.** Whisperfish uses `libsignal-service-rs` directly, not Presage (its `Cargo.lock` has no `presage` crate). It is also an app, not a library.

## Constraints found (checked 2026-11-26)

| Topic | Finding | Consequence |
| --- | --- | --- |
| Rust toolchain | The SDK target `SailfishOS-5.2.0.22-aarch64` offers `rust` and `cargo` **1.75.0**. `presage-store-sqlite` uses edition 2024, which needs Rust 1.85 or newer. Whisperfish requires 1.89 and builds in `sailo-rs` images (`registry.gitlab.com/whisperfish/sailo-rs/rust-<arch>-<sfos>`). | First risk to clear: provide Rust 1.89 or newer for the target, plus vendored crates for an offline RPM build. |
| Registration lock / PIN | Presage registers with `registration_lock: None` and `recovery_password: None`. It creates no master key or SVR backup on primary registration; it only stores a master key when linking. | If the number has registration lock enabled on the current phone, turn it off there first. The Sailfish account starts **without a PIN**, so a SIM-swapped number could be re-registered. No Storage Service backup means profile and groups can't be recovered. Implementing a PIN is a later increment, possibly upstream work. |
| Moving the number | `skip_device_transfer = true`. | Registering moves the number away from the current Signal phone, and its history is not transferred. |
| Losing the store | The store holds the only copy of the identity keys. | Losing or wiping the store means a new identity. Back it up and protect it. Never let any code path call `clear_registration` automatically. |
| Contact discovery | Finding which phone numbers are on Signal needs Presage's `cdsi` feature, which depends on `libsignal-net` and BoringSSL. SQLCipher with OpenSSL conflicts with that, so `cdsi` uses `libsqlite3-sys` with `bundled-sqlcipher-custom-crypto` (Presage README). | Milestone 1 can reply to whoever writes first. Starting a chat with an address-book contact needs a `cdsi` build, which is a separate build risk. |
| Disappearing messages | Presage stores each thread's `expire_timer` and applies it to outgoing messages. It does not delete expired messages; that's the client's job (Whisperfish has `worker/message_expiry.rs`). | The manager schedules expiry. When a message expires, it deletes it from the Presage store and from commhistory, and removes its notification. Until then, Messages must not show disappearing chats, or must clearly mark them as unsupported. |
| Store key | `/home` is LUKS-encrypted on the device; `sailfishsecretsd` is available. | No passphrase for now (open question 1). |
| Licences | Presage and libsignal are AGPL-3.0. TelepathyQt and libcommhistory are LGPL-2.1. | The manager is AGPL-3.0 and its source must be published with it. |

## Privacy rules (apply to every increment)

- Never log message bodies, phone numbers, ACIs or PNIs, profile names, group titles, captcha tokens, codes or store keys. Log IDs only as short hashes.
- Presage and libsignal use `tracing`. Install a subscriber that drops the `presage` and `libsignal*` targets below `warn`, and never pass `RUST_LOG=trace` on the device.
- Only the expiry rule may remove message history. Nothing else writes plaintext outside the encrypted store and commhistory.

## Open questions

1. **Where the store key lives.** Decided 2026-11-26: no SQLCipher passphrase for now. The store relies on `/home` being LUKS-encrypted (verified on the Xperia 10 III, 5.2.0.22), in a 0700 directory. Any unsandboxed process running as `defaultuser` can read it while the phone is unlocked. Sailfish Secrets (`sailfishsecretsd` is running) remains the upgrade path; SQLCipher can rekey the existing store.
2. **Rust 1.89 for the target.** Decided 2026-11-26: build Jolla's own rust 1.95 packaging and install it into the SDK. See [sdk-rust-toolchain.md](sdk-rust-toolchain.md).
3. **PIN and registration lock.** Implement in Presage (SVR2 and the `registration_lock` attribute) or accept the risk. This is upstream work; decide after Milestone 1.

## Proof-of-concept plan

Work top-down: start with the user-visible layer, test-first where possible, and replace stubs with real layers below it.

1. **Account plugin** (Settings › Accounts › Signal): phone number, captcha WebView, code. It talks to the registration helper's D-Bus interface, which is stubbed at first.
2. **Registration helper,** following `login-helper/`. Store layout: `~/.local/share/telepathy-signal/<account>/store.db3`, directory mode 0700. Includes the Rust toolchain for the target (open question 2): build Presage for aarch64 against the 5.2.0.22 sysroot and register a real number. The user enters the number, captcha and code by hand, and none of them appear in output.
3. **telepathy-signal:** receive a 1:1 message and show it in Messages, then send a reply. Contract checks as in messages-integration.md; verify in commhistory by IDs and counts only.
4. **Contacts** — done: profile names, a contact list contactsd imports and merges by name. **`cdsi`** is parked: Presage's `cdsi` feature cross-builds BoringSSL for aarch64, but bindgen needs a host libclang, and the SDK tooling's clang 15 conflicts with the llvm 20 that Rust 1.95 needs. Pregenerated bindings are the likely way forward.
5. **Groups (rooms)** — done: receiving, sending, receipts, titles, and invitations on the account page. Accepting an invitation is untested on the device (see [device-checks.md](device-checks.md)).
6. **Disappearing messages:**
   - Done in code, not yet tested on the device (see [device-checks.md](device-checks.md)):
     - 6a: deleting a commhistory event by token (`HistoryEraser`).
     - 6b: a persistent expiry schedule, which also deletes Presage's copy.
     - 6c: receiving. The timer starts when the message is read; commhistoryd removes notifications only on read.
     - 6d: sending in chats with a timer. Our own message expires counting from the send.
     - 6e: timer changes, shown as a silent line in the conversation.
   - Known gap: a message the user deletes before reading leaves Presage's copy.
7. **PIN and registration lock — deferred (2026-11-30).** The hijack risk it guards against is small for a personal account. The cost is high: SVR2 needs `libsignal-net`, which has the same BoringSSL/libclang build blocker as `cdsi`, and Presage would need the work upstream. Revisit if that build is solved or Signal starts requiring a PIN. Small follow-ups instead:
   - Document backing up and restoring `~/.local/share/telepathy-signal/<number>/`. Losing it means a new identity, and without SVR nothing can be restored.
   - Make the account plugin say plainly when a number still has registration lock from another Signal app.
8. **Media:** done; see [media.md](media.md). Messages shows IM messages as text only, so received media is saved where Gallery and Documents look, and sending goes through the Share menu.
9. **Richer incoming messages:** planned; see [rich-messages.md](rich-messages.md). Quotes, edits, deletes and reactions from others, shown in Messages (which can't send them). Signal first, then Telegram.

## Sources checked (2026-11-26)

- [Presage](https://github.com/whisperfish/presage) at `c16d00b`: README, `presage/src/manager/{registration,confirmation,linking,registered}.rs`, `presage/src/store.rs`, `presage-store-sqlite/{Cargo.toml,src/lib.rs}`, `CHANGELOG.md`, `LICENSE.md`
- [purple-presage](https://github.com/hoehermann/purple-presage) at `eb332c1`: README, `src/rust/{Cargo.toml,src/core.rs}`, `src/c/connection.c`
- [Whisperfish](https://gitlab.com/whisperfish/whisperfish) at `0c5a44e`: `Cargo.toml`, `whisperfish/Cargo.toml`, `rpm/harbour-whisperfish.spec`, `.gitlab-ci.yml`, `qml/pages/RegistrationCaptcha.qml`, `whisperfish/src/worker/message_expiry.rs`
- Sailfish SDK target `SailfishOS-5.2.0.22-aarch64` repositories: `rust`/`cargo` 1.75.0, `telepathy-qt5` 0.9.8 file lists, `libcommhistory-qt5-devel`, `telepathy-glib-devel`, `protobuf-compiler` 25.1
