# sailfish-telepathy

Telegram and Signal in the stock Sailfish OS Messages app, through Telepathy.
Tested on Sailfish OS 5.2, aarch64.

An unofficial project, not made or endorsed by Telegram or Signal. Telegram
support uses the Telegram API through [TDLib](https://github.com/tdlib/td) and
[tdlib-purple](https://github.com/ars3niy/tdlib-purple).

## Repositories

| What | Where |
| --- | --- |
| Signal connection manager | [joonne/telepathy-signal](https://github.com/joonne/telepathy-signal) |
| Everything else (accounts, login, sharing, packaging, docs) | this repository |
| Patched upstreams, branch `sailfish` | [libcommhistory](https://github.com/joonne/libcommhistory), [commhistory-daemon](https://github.com/joonne/commhistory-daemon), [nemo-qml-plugin-messages](https://github.com/joonne/nemo-qml-plugin-messages), [tdlib-purple](https://github.com/joonne/tdlib-purple), [presage](https://github.com/joonne/presage), [boring](https://github.com/joonne/boring), [rusqlite](https://github.com/joonne/rusqlite) |
| Patched Haze, branch `sailfish-maemo` | [telepathy-haze](https://github.com/joonne/telepathy-haze) |

`packaging/` builds the upstreams from pinned tarballs plus the patches in `packaging/*/rpm`.

## Build

Needs the Sailfish SDK (`sfdk`) with target `SailfishOS-5.2.0.23-aarch64` and tooling `SailfishOS-5.1.0.11`. RPMs go to `packaging/RPMS/`.

1. **Rust 1.95 in the SDK** (once, ~13 h (i7-6600U)): [docs/sdk-rust-toolchain.md](docs/sdk-rust-toolchain.md). It creates the target `SailfishOS-5.2.0.22-aarch64-rust` from the 5.2.0.22 target, so that one is needed too; the Rust packages built there run on 5.2.0.23.
2. **Telegram API key**: get one at https://my.telegram.org, then

   ```sh
   printf 'tg_api_id <id>\ntg_api_hash <hash>\n' > packaging/tdlib-purple/defines.local
   ```

3. **Patched packages**, in this order:

   ```sh
   for p in libpurple tdlib tdlib-purple telepathy-haze \
            libcommhistory-qt5 commhistory-daemon nemo-qml-plugin-messages-internal-qt5; do
       packaging/build.sh $p || break
   done
   ```

4. **Our components**:

   ```sh
   T="-c target=SailfishOS-5.2.0.22-aarch64-rust -c no-snapshot"
   R="-c target=SailfishOS-5.2.0.23-aarch64 -c no-vcs-apply -c output-dir=$PWD/packaging/RPMS -c search-output-dir"
   (cd login-helper && sfdk $R build)
   (cd signal-register && ./vendor.sh && sfdk $T build)   # vendor.sh needs cargo-about: cargo install --locked --features cli cargo-about
   (cd account-plugin && sfdk $T -c specfile=rpm/sailfish-account-telegram.spec build \
                      && sfdk $T -c specfile=rpm/sailfish-account-signal.spec build)
   (cd share-plugin && sfdk $T build)
   (cd messages-patch && sfdk $R -c specfile=rpm/sailfish-telepathy-messages-patch.spec build)
   ```

   The Messages patch is required by `sailfish-telepathy-messages`; on the phone it needs
   [Patchmanager](https://github.com/sailfishos-patches/patchmanager).

5. **telepathy-signal**: see [its README](https://github.com/joonne/telepathy-signal#build).

6. **Meta-packages** (`sailfish-telepathy-messages`, `-telegram`, `-signal`), pinned
   to the exact builds above; after changing a component's version or release,
   update the pins with `meta/pins.sh --write`:

   ```sh
   (cd meta && ./pins.sh --check && sfdk -c target=SailfishOS-5.2.0.23-aarch64 -c specfile=rpm/sailfish-telepathy.spec build)
   ```

### Another build target

The commands above name the plain target (`SailfishOS-5.2.0.23-aarch64`) and the Rust
target (`SailfishOS-5.2.0.22-aarch64-rust`) separately; to build against another plain
target, pass it to `packaging/build.sh <package> <target>` and to the `-c target=` of the
other commands. An RPM build installs the package's build requirements into the target's
snapshot itself, our own ones (`libpurple-devel`, `tdlib-devel`, …) from `packaging/RPMS`,
so build them in the order above.

A unit-test run in the target's build shell (`sfdk build-shell`) installs nothing: pull the
package's build requirements into the snapshot first, from its packaging directory, then
let the build tree's CMake configure again:

```sh
cd packaging/tdlib-purple
sfdk -c target=<target> -c no-vcs-apply -c no-fix-version \
     -c output-dir=$PWD/../RPMS -c search-output-dir build-requires pull
sfdk -c target=<target> build-shell sh -c 'cd <build tree> && cmake . && make <test>'
```

## Install on the phone

Copy the RPMs over, then:

```sh
devel-su pkcon -y -p install-local ~/<rpm> ...
```

Then add the account in Settings → Accounts → Telegram or Signal.

## Restarts after installing or upgrading

The packages restart what runs their old code, so nothing needs restarting by
hand; only Settings, if it is open while the accounts components change,
needs closing and opening again.

| Package | Restarted by the package |
| --- | --- |
| telepathy-signal, telepathy-haze | first install: Mission Control; upgrade: the connection manager |
| tdlib-purple, libpurple | Haze |
| libcommhistory-qt5 | commhistoryd and Messages |
| commhistory-daemon | commhistoryd |
| libcommhistory-qt5-declarative, nemo-qml-plugin-messages-internal-qt5 | Messages |
| telepathy-accounts-signon | Mission Control |
| sailfish-components-accounts-qt5 | – (close and open Settings) |
| sailfish-account-telegram, sailfish-account-signal, telegram-tdlib-login, signal-register, sailfish-share-signal | – (the helpers are started over D-Bus and exit when idle) |

While the meta-packages are installed, upgrade components together with
meta-packages pinned to them: pkcon refuses an upgrade that breaks a pin.

`tdlib`, `rust`, `llvm`, `rust-cross` and `cross-aarch64-glibc` are build-only and not installed on the phone.

```sh
pkill -f /usr/libexec/mission-control-5                   # Mission Control: rereads the connection managers
pkill -f /usr/libexec/telepathy-haze                      # Haze: Mission Control starts the new one
systemctl --user restart commhistoryd                     # commhistoryd
systemctl --user restart jolla-messages.service           # Messages: runs prestarted, closing the window is not enough
```

D-Bus starts Mission Control again when needed, and Mission Control starts the connection managers. After a telepathy-signal upgrade the account reconnects within about 20 s. If an account stays offline after a manager restart, see the device workflow in [docs/messages-integration.md](docs/messages-integration.md#device-workflow-xperia-10-iii-sailfish-os-52022).

## Docs

[docs/status.md](docs/status.md): where Signal and Telegram stand and the next increments. [docs/](docs/): architecture decisions, the Messages integration contract, media, rich messages, the calls plan, the release plan, and the device checks still to do.

## Licence

Each component carries its own licence, in its directory's `LICENSE`:

| Component | Licence |
|---|---|
| `account-plugin/` (Telegram and Signal accounts in Settings) | GPL-2.0-or-later |
| `login-helper/` (`telegram-tdlib-login`) | GPL-2.0-or-later |
| `meta/` (meta-packages) | GPL-2.0-or-later |
| `share-plugin/` (Share → Signal) | LGPL-2.1-or-later |
| `signal-register/` | AGPL-3.0-or-later |

The patches in `packaging/` are under the licence of the package they patch.
