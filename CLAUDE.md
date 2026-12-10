# Sailfish OS unified messaging via Telepathy

## Goal
Bring the Nokia N900 / Maemo unified messaging experience to Sailfish OS. Telegram and Signal should appear as first-class accounts in the native Sailfish messaging and contacts experience, alongside SMS. Prefer reuse of the existing Sailfish Telepathy infrastructure rather than creating a separate messaging UI.

## Architecture hypothesis (verify before coding)
- Sailfish OS: Telepathy Mission Control, protocol connection managers, stock Messages app, libcommhistory, contactsd.
- Telegram: TDLib, potentially via an existing Telepathy manager or tdlib-purple + telepathy-haze.
- Signal: Rust Presage (used by Whisperfish), bridged through a new Telepathy connection manager.
- Keep runtime native; avoid JVM/Electron.

## Research tasks
1. Verify current Sailfish OS package availability, Telepathy interfaces, and whether stock Messages can start and receive third-party IM conversations.
2. Inspect telepathy-ring, telepathy-gabble, telepathy-haze, Maemo Leste Telegram integration, telepathy-morse, tdlib-purple, Whisperfish and Presage.
3. Identify supported build/test workflow using Sailfish SDK or a cross-build environment.
4. Write a concise architecture decision record and an executable minimum proof-of-concept plan.

## Milestone 1
Get a Telegram message displayed in the stock Sailfish Messages app through Telepathy and send a reply. Only after proving stock UI integration, proceed to Signal.

## Constraints
- No assumption that an installed Telepathy manager automatically provides stock UI integration.
- Don't assume every Telepathy package is installed by default.
- Preserve Signal end-to-end encryption and disappearing-message semantics; avoid unintentional plaintext logging.
- Do not modify proprietary Sailfish components unless licensing and availability permit.
- Prefer upstream-maintained components; document maintenance risks.
- Make claims about current upstream support only after checking sources.

## Fix things where they belong
- Fix a defect or add a feature in the component that owns that responsibility, even when that means a fork (ours or a new one of an open-source Sailfish or upstream package). Shipping our builds of such packages is fine.
- No workarounds: don't make another layer hide a bug, or take over a job that belongs elsewhere (e.g. granting a helper privileges to do another component's work).
- Make each change correct for that component's interface in general, not just for our stack, so upstream could accept it.
- When existing code sits in the wrong place, moving it is part of the work.
- When proposing an increment, name the component that owns the change and why; call out anything that would be a workaround and ask first.
- Proprietary components remain off-limits: there, document the gap instead.
