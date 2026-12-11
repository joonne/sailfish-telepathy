# Releases: sharing the work as an RPM set

**Status:** plan, 2026-12-03, updated 2026-12-10. Nothing is published. **[A]** marks an assumption not yet checked against a source or the phone. Not legal advice.

## What a release is

- **One version for the whole set,** `sailfish-telepathy X.Y.Z`, built for **one OS release and architecture**, e.g. 5.2.0.22 aarch64. Git tags `vX.Y.Z` in sailfish-telepathy and telepathy-signal; `sailfish-telepathy-vX.Y.Z` on each fork branch whose patches went in.
- **Assets:** the runtime RPMs, a manifest (set version, OS release, architecture, the source commit of every repo and fork, and per RPM its name, version-release, sha256, licence and the Jolla version it replaces, if any), `SHA256SUMS`, and the sources (below).
- **Built clean from tagged commits,** never from whatever lies in `RPMS/`.

| Group | Packages |
|---|---|
| Replace Jolla's (open source, tied to one OS release) | Messages: `libcommhistory-qt5`, `libcommhistory-qt5-declarative`, `commhistory-daemon`, `nemo-qml-plugin-messages-internal-qt5`. Sign-in recovery (P10): `telepathy-accounts-signon`, `sailfish-components-accounts-qt5` and `sailfish-components-accounts-qt5-tools` |
| Telegram | `libpurple`, `tdlib-purple` (tdlib linked in), `telepathy-haze`, `telegram-tdlib-login`, `sailfish-account-telegram` |
| Signal | `signal-register`, `telepathy-signal`, `sailfish-account-signal`, `sailfish-share-signal` |

Not shipped: `-devel`, `-tests`, `-tools` (except `sailfish-components-accounts-qt5-tools`: Jolla's is installed and pins the library to its own version), debuginfo, and the SDK toolchain (llvm, rust, rust-cross, cross-aarch64-glibc).

**Meta-packages:** `sailfish-telepathy-messages` (the replaced packages), `-telegram` and `-signal`, so that users can take one network.
- They pin our packages exactly (`Requires: pkg = version-release`).
- Our rebuilt Jolla packages also `Provide: sailfish-telepathy-rebuilt`, which the meta-packages require. After an OS upgrade puts Jolla's versions back, the package manager then reports a conflict instead of things running unpatched without a word. How the Sailfish updater reacts to that **[A]** needs checking on the phone.

## Where to publish

| Channel | Replacing Jolla's packages | Users install | Updates | Fit |
|---|---|---|---|---|
| **GitHub Releases** on joonne/sailfish-telepathy | allowed | download, `pkcon install-local` | by hand | **now** |
| **Own zypper repository** (static, createrepo, e.g. GitHub Pages; one path per OS release and architecture) | allowed | `ssu ar` once, then `pkcon install` | `pkcon update` | **later**, from the same release script |
| SailfishOS:Chum | **not allowed:** its README asks that packages "not interfere with any software distributed by Jolla" | Chum app | automatic | only the non-replacing packages, once the patches to Jolla's packages are upstream |
| OpenRepos | tolerated historically **[A]** | Storeman | per package | poor fit for a pinned set |
| Jolla Harbour | not allowed for system integration **[A]** | — | — | excluded |

## Blockers before any release

### Telegram API key

- tdlib-purple compiles in the API ID and hash from the git-ignored `packaging/tdlib-purple/defines.local`: the key of the user's app on my.telegram.org, renamed for the release to **Sailfish Telepathy** (short name `sailfishtelepathy`; no "Telegram" in the title, so §2.3's "Unofficial" rule does not apply).
- Telegram requires each published app to have its own key ("You must obtain your own api_id for your application", terms §2.1), not the sample one from Telegram's code, which gives users `API_ID_PUBLISHED_FLOOD`. Each phone number can hold only one api_id; nothing requires a separate account for it. Maemo Leste appears to ship tdlib-purple's sample ID **[A]**.
- **The key is no secret and gives no access to any account:** it names the app, and anyone can read it from the RPM. Signing in still takes the account's number, code and 2FA password.
- **What publishing it ties to the user's account:** Telegram sends notices about the app's breaches of the terms to the account that registered it, and cuts the app's API access if they are not fixed within 10 days (§4.1–4.2); that would also stop the user's own phone until a new key ships.
- **How others do it** (checked 2026-12-10): the Sailfish Telegram clients compile their project key in. Fernschreiber reads it from a git-ignored `src/tdlibsecrets.h`, and its GitHub release builds from Actions secrets; Yottagram from qmake `DEFINES`. Whisperfish has no app key (Signal has none).
- **A key at run time already exists:** tdlib-purple's account options `api-id` and `api-hash` override the compiled key, and Haze offers them as the Telegram account's Telepathy parameters `api-id` and `api-hash` (checked on the phone). A user can switch keys without a rebuild by setting those; no patch is needed.
- **Decided 2026-12-11:** ship the user's existing key, the app renamed as above; no separate account.
- **Other terms** for a public build:
  - The name must start with "Unofficial" if it contains "Telegram" (§2.3).
  - Users must be told the app uses the Telegram API (§2.2).
  - The official logo may not be used (§2.4).
  - Basic features must work (§1.3–1.4), and Telegram's ignored auto-delete timer ([status.md](status.md), P5) is a risk.

### Licences and sources

- **Licence files** — done in R1 (2026-12-10): each component has its `LICENSE` (GPL-2.0-or-later for the account plugins and login helper, LGPL-2.1-or-later for the share plugin, AGPL-3.0-or-later for signal-register and telepathy-signal), installed by its RPM.
- The shipped set also contains GPLv2+ (libpurple, tdlib-purple, telepathy-haze), LGPLv2 (libcommhistory, commhistory-daemon), GPLv2+ and LGPLv2+ (telepathy-accounts-signon), BSD (nemo-qml-plugin-messages, sailfish-components-accounts), BSL-1.0 (tdlib) and AGPL-3.0 (Presage, libsignal).
- **Rust crates are build-time inputs, but not only that.** The RPMs contain no crate sources, yet Rust links statically: Presage, libsignal and every crate in `vendor/` are compiled into `telepathy-signal` and `signal-register`. Shipping those binaries therefore means:
  - **copyleft crates** (AGPL Presage and libsignal): offer their corresponding source, the exact vendored crates (`Cargo.lock` pins them);
  - **permissive crates** (MIT, Apache-2.0, BSD): no source obligation, but their copyright and licence notices must come with the binary. Done in R1: `vendor.sh` writes `THIRD-PARTY-LICENSES` with cargo-about from the vendored crates (only those linked for aarch64; licences outside an AGPL-compatible list fail it), and the RPMs install it; the specs refuse to build without it. 16 crates ship no licence file and get the standard text; for the two MIT ones (`mac`, `oncemutex`) no copyright line exists to copy.
- **Offer the source next to the binaries.** GPLv2 §3 counts source offered "from the same place" as distributed; links to third-party tarballs are weaker. So each release attaches, for every shipped package, its SRPM or upstream tarball + patches + spec, and for the Rust components a `git archive` plus the vendored crates. The tdlib-purple source documents how to supply a key and contains none.

### Privacy

Release files, manifests and notes contain no phone numbers, account IDs or device data. Release builds keep logging free of message content.

## Install, upgrade and revert

- **Install:** check `SHA256SUMS`, then `devel-su pkcon -y -p install-local *.rpm`. Later, from the repository: `ssu ar`, then `pkcon install sailfish-telepathy-telegram` (or `-signal`).
- **Restarts:**
  - Haze and telepathy-signal are started on demand over D-Bus, so the install scripts can stop the old processes.
  - commhistoryd and Messages are *user* services, and install scripts run as root. Restarting them from a script **[A]** needs checking; otherwise the release notes give `systemctl --user restart commhistoryd jolla-messages.service`, and a reboot always works.
- **Revert:** an `uninstall.sh` that removes our packages and reinstalls Jolla's exact versions of the replaced ones (`zypper in --oldpackage …`, or `version --dup` **[A]**), tested on the phone. Accounts are removed in Settings first.
- **OS upgrade:** it replaces our rebuilt Jolla packages, so their patches are lost (Messages integration; Settings asking to sign in again after a failed sign-in), and our other packages may break against the new libraries. The release notes say to install the matching set for the new OS release.
- **Other versions:** only 5.2.0.22 aarch64 is built. The account plugins are architecture-independent; nothing else is. armv7hl would need its own SDK target and Rust standard library.

## Release build

`packaging/release.sh <version>` on a clean checkout:

1. Refuse if any repo has uncommitted changes, or if `packaging/tdlib-purple/defines.local` is missing or holds tdlib-purple's sample key.
2. Check that the `SailfishOS-5.2.0.22-aarch64-rust` target exists. The toolchain is a prerequisite, not rebuilt.
3. Build in order:
   1. `build.sh` for libpurple, tdlib, tdlib-purple, telepathy-haze, libcommhistory-qt5, commhistory-daemon, nemo-qml-plugin-messages-internal-qt5, telepathy-accounts-signon, sailfish-components-accounts-qt5;
   2. login-helper;
   3. signal-register;
   4. the account plugins;
   5. the share plugin;
   6. telepathy-signal;
   7. then the meta-packages.
4. Write the manifest, `SHA256SUMS` and the sources. The manifest generator is a pure function with unit tests.
5. Print the tag commands; the user tags, pushes and publishes.

## Increments

Each one is tested, on the phone where it says so, and approved before the next.

Milestone A ([status.md](status.md)), the acceptance check, comes first.

1. **R1, licence files** — done 2026-12-10. A `LICENSE` per component, matching the spec tags (now SPDX); `THIRD-PARTY-LICENSES` for the Rust crates in the telepathy-signal and signal-register RPMs, checked against `cargo tree` (382 and 362 crates, none missing). The one crate without a declared licence, `sqlcipher-crypto-provider`, got it in our rusqlite fork (323b1bd).
2. **R2, the Telegram key** — decided 2026-12-11, nothing to build: the release ships the user's existing key, the app renamed "Sailfish Telepathy" on my.telegram.org (the user); a key at run time already exists through the account's `api-id` and `api-hash` parameters.
3. **R3, Telegram terms:** the account type in Settings stays "Telegram" (§2.3 restricts only the app's title; decided 2026-12-11), the API disclosure, and P5's auto-delete device check run alongside, not blocking. Also how the app presents itself to Telegram — **R3a done 2026-12-11**, tdlib-purple release 19 (patch 0014): sessions report the device (hw-release `NAME`, else DMI product name, else device-tree model), the system (os-release `NAME` and `VERSION_ID`) and the plugin version, keeping the old values when nothing can be read; checked on the device, Telegram's active-sessions list shows "Sailfish Telepathy 0.8.1", the phone's model and Sailfish OS 5.2.0.22, updated on the next connection without signing in again. **R3b done 2026-12-11**, sailfish-account-telegram release 7: the sign-in page says the app brings Telegram chats to Messages through the Telegram API and is not an official Telegram app (§2.2's in-app intro; checked on the device), and so do the provider description and the README.
4. **R4, meta-packages** with exact pins and the `sailfish-telepathy-rebuilt` capability. Phone check: install, then simulate a revert and see the conflict.
5. **R5, install scripts** that restart Haze and telepathy-signal safely, and commhistoryd and Messages if possible (else a notice). Phone check on a fresh install.
6. **R6, revert script** `uninstall.sh`. Phone check: back to stock, Messages works.
7. **R7, release script** `packaging/release.sh`: clean build, manifest, checksums, sources; dry run only.
8. **R8, install test from the release files alone:** remove our packages from the phone, install from the release, run [device-checks.md](device-checks.md).
9. **R9, first GitHub Release,** 0.1.0 for 5.2.0.22 aarch64: release notes covering scope, install, restarts, revert, the OS-upgrade warning, that removing a Signal account deletes its Messages history (set a PIN to get groups and contacts back after registering again), "Unofficial", licences and sources. The user publishes it.
10. **Later, R10:** the static zypper repository on GitHub Pages, generated by `release.sh`.
11. **Later, R11:** Chum, for the packages that replace nothing, once the patches to Jolla's packages are upstream.

## Open questions

1. ~~A dedicated Telegram account and project key~~ — decided 2026-12-11: the user's existing key, the app renamed "Sailfish Telepathy".
2. P5 and the "Unofficial" naming before the first public release?
3. Telegram and Signal together, or one first?
4. A GPG key to sign `SHA256SUMS` and, later, the repository: who holds it, and where?
5. Support only the latest OS release, or keep sets for older ones?

## Sources checked

core.telegram.org/api/obtaining_api_id and /api/terms; maemo-leste-upstream-forks/tdlib-purple (`debian/rules`, `build_debian.sh` on maemo/excalibur); sailfishos-chum/main (README, GettingStarted.md); gnu.org/licenses/gpl-faq (SourceAndBinaryOnDifferentSites).
