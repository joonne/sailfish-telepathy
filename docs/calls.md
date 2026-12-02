# Calls in the Phone app: investigation and plan

**Status:** investigated, nothing built, 2026-12-02. **[V]** means verified in source or on the phone, **[A]** means an assumption to check.

## Goal

Telegram and Signal voice calls ring, answer and hang up in the stock Phone app, and land in its call history, like calls over the phone network.

## How the Phone app gets calls

- The Phone app (`voicecall-ui-jolla`, proprietary) talks to `voicecall-manager`. Its Telepathy plugin, `voicecall-qt5-plugin-telepathy`, is installed on the phone, along with `telepathy-farstream` and `telepathy-qt5-farstream` **[V]** (`rpm -qa`, 2026-12-02).
- The plugin (open source, [sailfishos/voicecall](https://github.com/sailfishos/voicecall), `plugins/providers/telepathy`) watches every Telepathy account and handles both Call and StreamedMedia channels **[V]**.
- **It accepts only accounts with protocol `tel` or `sip`** (`telepathyproviderplugin.cpp`, `onNewAccount`); others are logged as "unrecognised protocol" and ignored **[V]**. Ours are `signal` and `telegram_tdlib`.
- Media: when the call channel asks the handler to stream, the plugin sets up Farstream (`callchannelhandler.cpp`, "Handler streaming is required"); otherwise the connection manager does the audio itself, as the modem does for phone-network calls (`HardwareStreaming`) **[V]**. Signal's and Telegram's call protocols are not plain RTP, so we would use hardware streaming: the connection manager plays and records the audio.
- The voicecall commhistory plugin logs calls, so they would appear in the call history **[A]** (installed, behaviour for non-`tel` accounts untried).

## What it takes

| Part | Telegram | Signal |
|---|---|---|
| Phone app sees the account | voicecall patch: accept the protocol | the same |
| Call signalling | tdlib: `createCall`, `acceptCall`, `discardCall`, `updateCall`, `sendCallSignalingData` **[V]** `td_api.tl` | Presage: `send_call_event` **[V]**; incoming call messages through the receive stream |
| Telepathy call channel | Haze patch: a Call channel with hardware streaming, fed by a new tdlib-purple signal (as the message-token signal) | telepathy-signal: a Call channel with hardware streaming |
| Audio engine | tdlib-purple already has calls on **libtgvoip**, built with `NoVoip` (off) **[V]** `call.cpp`, spec. Risk: whether current Telegram apps still talk to libtgvoip, Telegram's old call library **[A]** | **RingRTC**, Signal's WebRTC-based library: building WebRTC for aarch64 in the SDK is a project of its own; Whisperfish has never shipped calls |
| Audio routing | earpiece, speaker, headset and Bluetooth; PulseAudio's call role and Sailfish's audio policy **[A]** | the same |

**Main unknown:** the proprietary Phone UI. Does it show and answer a call that is not a phone number, and can a call be started from People for a Telegram or Signal contact?

## Plan

1. **C0, spike: does the Phone app take our calls?** No audio.
   - Rebuild voicecall (as libcommhistory: pinned tarball plus a patch in `packaging/`) accepting the `signal` protocol, later `telegram_tdlib`.
   - telepathy-signal offers a test incoming Call channel with hardware streaming and no audio.
   - Check on the phone: it rings; answering and hanging up work; the call is in the call history; a call can be started from People.
   - If the Phone UI refuses, stop here and record why; calls would then need the proprietary UI.
2. **C1, Telegram calls**, if C0 passes:
   - First check that libtgvoip still connects to current Telegram apps (tdlib-purple with VoIP on, on the PC).
   - Build libtgvoip for the SDK, turn VoIP on in tdlib-purple, and patch Haze to offer its calls as Telepathy Call channels.
   - Audio routing on the phone.
3. **C2, Signal calls**, a milestone of its own: a RingRTC build for aarch64, call signalling through Presage, and a Call channel in telepathy-signal.

## Order

After Telegram read state and delivery ticks, and Signal contact discovery. C0 is cheap and could go in between, since it decides whether C1 and C2 are worth doing.
