# Releases: sharing the work as an RPM set

**Status:** plan, 2026-12-03, updated 2026-12-10. Nothing is published. **[A]** marks an assumption not yet checked against a source or the phone. Not legal advice.

## What a release is

- **One version for the whole set,** `sailfish-telepathy X.Y.Z`, built for **one OS release and architecture**, e.g. 5.2.0.23 aarch64. Git tags `vX.Y.Z` in sailfish-telepathy and telepathy-signal; `sailfish-telepathy-vX.Y.Z` on each fork branch whose patches went in.
- **Assets:** the runtime RPMs, a manifest, `manifest.json` (set version, OS release, architecture, the source commit of every repo and fork, and per RPM its name, version-release, file, sha256, licence and whether it replaces a Jolla package; Jolla's exact versions are left out: they live only in Jolla's repository metadata, and the uninstaller takes whatever the OS release has), `SHA256SUMS`, and the sources (below).
- **Built clean from tagged commits,** never from whatever lies in `RPMS/`.

| Group | Packages |
|---|---|
| Replace Jolla's (open source, tied to one OS release) | Messages: `libcommhistory-qt5`, `libcommhistory-qt5-declarative`, `libcommhistory-qt5-tools`, `commhistory-daemon`, `nemo-qml-plugin-messages-internal-qt5`. Sign-in recovery (P10): `telepathy-accounts-signon`, `sailfish-components-accounts-qt5` and `sailfish-components-accounts-qt5-tools`. Names in People (N3): `contactsd` |
| Telegram | `libpurple`, `tdlib-purple` (tdlib linked in), `telepathy-haze`, `telegram-tdlib-login`, `sailfish-account-telegram` |
| Signal | `signal-register`, `telepathy-signal`, `sailfish-account-signal`, `sailfish-share-signal` |

Not shipped: `-devel`, `-tests`, `-tools` (except `libcommhistory-qt5-tools` and `sailfish-components-accounts-qt5-tools`: Jolla's are installed, required by jolla-messages and voicecall-ui-jolla in the first case, and pin the library to their own version), debuginfo, and the SDK toolchain (llvm, rust, rust-cross, cross-aarch64-glibc).

**Meta-packages:** `sailfish-telepathy-messages` (the replaced packages), `-telegram` and `-signal`, so that users can take one network.
- They pin our packages exactly (`Requires: pkg = version-release`), written into `meta/rpm/sailfish-telepathy.spec` by `meta/pins.sh` from the component specs listed in `meta/pins.txt`; `pins.sh --check` fails on stale pins.
- They make an install a consistent set: pkcon refuses a mismatched mix.
- **An OS upgrade** (`zypper dup`) puts Jolla's versions of the rebuilt packages back and removes the meta-packages, without asking; our add-ons, accounts, the Signal store and the history stay **[V]** dry run on the phone, 2026-12-11. Nothing to build for it: installing the release for the new OS version brings everything back; the release notes say so, and that the add-ons run against the new OS until then.
- No shared `sailfish-telepathy-rebuilt` capability (decided 2026-12-11): nothing can make an OS upgrade stop for it, and the meta-packages' removal already marks the set as gone.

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
- The shipped set also contains GPLv2+ (libpurple, tdlib-purple, telepathy-haze), LGPLv2 (libcommhistory, commhistory-daemon), LGPLv2+ (contactsd), GPLv2+ and LGPLv2+ (telepathy-accounts-signon), BSD (nemo-qml-plugin-messages, sailfish-components-accounts), BSL-1.0 (tdlib) and AGPL-3.0 (Presage, libsignal).
- **Rust crates are build-time inputs, but not only that.** The RPMs contain no crate sources, yet Rust links statically: Presage, libsignal and every crate in `vendor/` are compiled into `telepathy-signal` and `signal-register`. Shipping those binaries therefore means:
  - **copyleft crates** (AGPL Presage and libsignal): offer their corresponding source, the exact vendored crates (`Cargo.lock` pins them);
  - **permissive crates** (MIT, Apache-2.0, BSD): no source obligation, but their copyright and licence notices must come with the binary. Done in R1: `vendor.sh` writes `THIRD-PARTY-LICENSES` with cargo-about from the vendored crates (only those linked for aarch64; licences outside an AGPL-compatible list fail it), and the RPMs install it; the specs refuse to build without it. 16 crates ship no licence file and get the standard text; for the two MIT ones (`mac`, `oncemutex`) no copyright line exists to copy.
- **Offer the source next to the binaries.** GPLv2 §3 counts source offered "from the same place" as distributed; links to third-party tarballs are weaker. So each release has GitHub's tag archives of both repositories (our code, specs and patches) and attaches `sailfish-telepathy-<version>-sources.tar` with the upstream tarballs and the vendored crates. The tdlib-purple source documents how to supply a key and contains none.

### Privacy

Release files, manifests and notes contain no phone numbers, account IDs or device data. Release builds keep logging free of message content.

## Install, upgrade and revert

- **Install:** check `SHA256SUMS`, then `devel-su pkcon -y -p install-local *.rpm`. Later, from the repository: `ssu ar`, then `pkcon install sailfish-telepathy-telegram` (or `-signal`).
- **Restarts:**
  - Haze and telepathy-signal are started on demand over D-Bus, so the install scripts can stop the old processes.
  - commhistoryd and Messages are *user* services, and install scripts run as root. Restarting them from a script **[A]** needs checking; otherwise the release notes give `systemctl --user restart commhistoryd jolla-messages.service`, and a reboot always works.
- **Revert:** an `uninstall.sh` that removes our packages and reinstalls Jolla's exact versions of the replaced ones (`zypper in --oldpackage …`, or `version --dup` **[A]**), tested on the phone. Accounts are removed in Settings first.
- **OS upgrade:** it replaces our rebuilt Jolla packages, so their patches are lost (Messages integration; Settings asking to sign in again after a failed sign-in), and our other packages may break against the new libraries. The release notes say to install the matching set for the new OS release.
- **Other versions:** only 5.2.0.23 aarch64 is built (the Rust packages with the toolchain target on 5.2.0.22, which builds for 5.2.0.23 too). The account plugins are architecture-independent; nothing else is. armv7hl would need its own SDK target and Rust standard library.

## Release build

`packaging/release.sh <version>` on a clean checkout:

1. `packaging/preflight.sh`: refuse if any repo has uncommitted changes or unpushed commits, if `packaging/tdlib-purple/defines.local` is missing or holds tdlib-purple's sample key, or if the pins are stale.
2. It also checks that both SDK targets exist (`SailfishOS-5.2.0.23-aarch64` and `SailfishOS-5.2.0.22-aarch64-rust`). The toolchain is a prerequisite, not rebuilt.
3. Build in order:
   1. `build.sh` for libpurple, tdlib, tdlib-purple, telepathy-haze, libcommhistory-qt5, commhistory-daemon, nemo-qml-plugin-messages-internal-qt5, telepathy-accounts-signon, sailfish-components-accounts-qt5, contactsd;
   2. login-helper;
   3. signal-register;
   4. the account plugins;
   5. the share plugin;
   6. telepathy-signal;
   7. then the meta-packages, after `meta/pins.sh --check`.
4. Write the manifest, `SHA256SUMS` and the sources. The manifest generator is a pure function with unit tests.
5. Then `packaging/publish.sh <version>`, after writing `release/<version>/notes.md`: it checks the release folder (`SHA256SUMS` verifies and lists every RPM, the manifest is for that version, both manifest commits are pushed, no tag or release exists yet), shows the plan and asks, then tags both repositories at the manifest's commits, pushes the tags and makes the GitHub release with `gh`. `--dry-run` shows the plan only.

## Increments

Each one is tested, on the phone where it says so, and approved before the next.

Milestone A ([status.md](status.md)), the acceptance check, comes first.

1. **R1, licence files** — done 2026-12-10. A `LICENSE` per component, matching the spec tags (now SPDX); `THIRD-PARTY-LICENSES` for the Rust crates in the telepathy-signal and signal-register RPMs, checked against `cargo tree` (382 and 362 crates, none missing). The one crate without a declared licence, `sqlcipher-crypto-provider`, got it in our rusqlite fork (323b1bd).
2. **R2, the Telegram key** — decided 2026-12-11, nothing to build: the release ships the user's existing key, the app renamed "Sailfish Telepathy" on my.telegram.org (the user); a key at run time already exists through the account's `api-id` and `api-hash` parameters.
3. **R3, Telegram terms:** the account type in Settings stays "Telegram" (§2.3 restricts only the app's title; decided 2026-12-11), the API disclosure, and P5's auto-delete device check run alongside, not blocking. Also how the app presents itself to Telegram — **R3a done 2026-12-11**, tdlib-purple release 19 (patch 0014): sessions report the device (hw-release `NAME`, else DMI product name, else device-tree model), the system (os-release `NAME` and `VERSION_ID`) and the plugin version, keeping the old values when nothing can be read; checked on the device, Telegram's active-sessions list shows "Sailfish Telepathy 0.8.1", the phone's model and Sailfish OS 5.2.0.22, updated on the next connection without signing in again. **R3b done 2026-12-11**, sailfish-account-telegram release 7: the sign-in page says the app brings Telegram chats to Messages through the Telegram API and is not an official Telegram app (§2.2's in-app intro; checked on the device), and so do the provider description and the README.
4. **R4, meta-packages** with exact pins. **R4a done 2026-12-11:** `meta/` builds `sailfish-telepathy-messages`, `-telegram` and `-signal` (0.1.0-1, noarch, no files); 16 pins written by `meta/pins.sh` (7 tests, run by `run-host-tests.sh` with `--check`), matching the packages installed on the phone. **R4b done 2026-12-11:** installed on the phone with nothing to fetch; a `zypper dup --dry-run` reverts the rebuilt packages and removes the meta-packages, as above. It also showed that Jolla's `libcommhistory-qt5-tools` (required by jolla-messages and voicecall-ui-jolla) pins the library exactly, so ours is shipped and pinned too (meta release 2, 17 pins).
5. **R5, install scripts** that restart Haze and telepathy-signal safely, and commhistoryd and Messages if possible (else a notice). Phone check on a fresh install. **R5a done 2026-12-11:** libpurple 2, tdlib-purple 20 and telepathy-haze 14 stop Haze when installed (telepathy-haze restarts Mission Control on its first install instead), so Mission Control starts the new code; checked on the device: after an upgrade with no manual step Haze runs the new code, Telegram reconnects and messages arrive. While the meta-packages are installed, an upgrade must bring them along (pkcon refuses otherwise). **R5b done 2026-12-11:** the Messages packages restart their user services with Jolla's `systemctl-user try-restart` (libcommhistory-qt5: commhistoryd and Messages; commhistory-daemon: commhistoryd; libcommhistory-qt5-declarative and nemo-qml-plugin-messages-internal-qt5: Messages), and telepathy-accounts-signon restarts Mission Control, which loads its plugin; checked on the device: the services restart on upgrade and messages arrive. Settings is no service: after an accounts-components upgrade it is closed and opened by hand (README). The fresh-install check is R8's.
6. **R6, the uninstaller** — done 2026-12-11, meta release 6. `sailfish-telepathy-messages` installs `sailfish-telepathy-uninstall` (run with `devel-su`; 11 tests with stand-in rpm, zypper and id, run in `%check` and by `run-host-tests.sh`). It keeps no package list: one `zypper install --oldpackage --from jolla` transaction brings back Jolla's builds of what `-messages` requires, in this OS release's version, and removes the meta-packages and what `-telegram` and `-signal` require; zypper shows the plan and asks, and options such as `--dry-run` are passed on. It then asks for a reboot. Checked on the device: the dry run downgraded exactly the 8 rebuilt packages and removed exactly our 12; after the real run and a reboot, stock Messages showed every SMS, Telegram and Signal thread and Settings showed the accounts as obsolete (not to be deleted: that deletes their history); installing the release again brought both accounts back connected, with the history, the Signal store and the TDLib session unchanged. Without the meta-packages (after an OS upgrade) the script refuses and the release notes list the packages to remove by hand.
7. **R7, release script** `packaging/release.sh`: clean build, manifest, checksums, sources; dry run only. **R7a done 2026-12-11:** `packaging/manifest.py` writes `manifest.json` and `SHA256SUMS` from the facts `release.sh` gathers, parsed once at the boundary (a missing field, a malformed sha256 or an unknown group stops the release); 10 unit tests, run by `run-host-tests.sh`. **R7b done 2026-12-11:** `packaging/preflight.sh` reports every problem, then stops: uncommitted changes or unpushed commits in either repository, a missing Telegram key or tdlib-purple's sample (its CMake default, read from the pinned tarball; no key is printed), a missing SDK target (the plain and the `-rust` one), stale pins; 10 tests with fixture repositories, run by `run-host-tests.sh`. **R7c done 2026-12-11 (its first full run is R7e):** `packaging/release.sh <version>` runs the preflight, builds fresh worktrees of both repositories at HEAD (under the git-ignored `release/<version>/src/`, with the key copied privately and removed with them) in the order below, logging to `release/<version>/build.log`, and copies the shipped RPMs into `release/<version>/` with `manifest.json` and `SHA256SUMS`, then prints the tag commands. `packaging/release_facts.py` decides what ships (the pinned packages and the meta-packages, at their exact versions; a missing one stops the release), each package's licence from its spec (a subpackage's own `License:` wins) and the upstream source of each package built; 13 unit tests. Checked on the RPMs already built: 20 picked, 8 replacing Jolla's, `SHA256SUMS` verifies. The manifest names the upstream tarball commits: our changes to them are the patches in sailfish-telepathy's commit, so the forks' commits are not build inputs. **R7d done 2026-12-11 (first full run in R7e):** `release.sh` also writes `sailfish-telepathy-<version>-sources.tar`, added to `SHA256SUMS`: what the repositories' tag archives (which GitHub attaches to every release) lack, the upstream tarballs of the packages built (every `sources.txt` entry, chosen by `release_facts.py sources`; 2 more tests) and the vendored crates with `Cargo.lock` of signal-register and telepathy-signal, with a README naming both repositories' commits. **R7e done 2026-12-12:** the first full run of `release.sh 0.1.0` built every step (tdlib alone takes about 3 hours with its tests): 20 RPMs (8 replacing Jolla's), `manifest.json` naming 11 commits, `SHA256SUMS` verifying, the sources archive with 19 upstream tarballs and both crates' vendored sources, the worktrees removed. **R7f done 2026-12-13:** rebuilt with telepathy-signal 58, commhistory-daemon 1.17.4.7 and accounts components 1.4.3 (meta-packages 12): 20 RPMs, `SHA256SUMS` verifying. A flaky model test in the accounts components (it counted redraws) failed the first try's `%check`; it now checks what the row shows. tdlib is kept in `release/.cache/` by `packaging/cached-build.sh` (keyed on its spec, tarball, patches and target; 9 tests) and reused while those are unchanged. The SDK engine's 32-bit kernel sees about 3.5 GB whatever the VM is given, so more memory or jobs don't help.
8. **R8, install test from the release files alone:** remove our packages from the phone, install from the release, run [device-checks.md](device-checks.md). **R8a done 2026-12-12:** after `sailfish-telepathy-uninstall` and a reboot, the 20 RPMs copied from `release/0.1.0/` (checked on the phone with `grep '\.rpm$' SHA256SUMS | sha256sum -c -`: BusyBox's `sha256sum` has no `--ignore-missing`) installed with one `pkcon install-local`; with no reboot or manual restart, the Telegram, Signal and SMS accounts were valid and messages on both networks arrived in Messages. **R8b done 2026-12-12:** the share checks that need no friend pass (moved to [media.md](media.md)); several files in one share can't be tried from the stock apps, and Signal's disappearing-message checks all need a friend. **R8c done 2026-12-13:** the rebuilt release (R7f) installed the same way after `sailfish-telepathy-uninstall` and a reboot: all 20 packages at the release's versions, commhistoryd and Messages running, and Telegram and Signal messages arriving in their existing conversations with no manual step. The device checks left need a friend or a new sign-in.
9. **R9, first GitHub Release,** 0.1.0 for 5.2.0.22 aarch64: release notes covering scope, install, restarts, revert, the OS-upgrade warning, that removing a Signal account deletes its Messages history (set a PIN to get groups and contacts back after registering again), "Unofficial", licences and sources. The user publishes it. **R9 done 2026-12-13:** [v0.1.0](https://github.com/joonne/sailfish-telepathy/releases/tag/v0.1.0) published with `packaging/publish.sh` (31 tests): both repositories tagged at the release's commits (sailfish-telepathy fec8927, telepathy-signal 24f58dd), the 20 RPMs, the sources archive, `manifest.json` and `SHA256SUMS` uploaded (sizes checked against the local files), notes covering what works, Signal becoming the main device, the PIN, removing a Signal account, the replaced packages, install (one network or both), restarts, upgrades, the OS-upgrade warning, uninstall, licences and sources.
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
