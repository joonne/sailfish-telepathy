# sailfish-telepathy

Telegram and Signal in the stock Sailfish OS Messages app, through Telepathy.
Tested on Sailfish OS 5.2, aarch64.

## Repositories

| What | Where |
| --- | --- |
| Signal connection manager | [joonne/telepathy-signal](https://github.com/joonne/telepathy-signal) |
| Everything else (accounts, login, sharing, packaging, docs) | this repository |
| Patched upstreams, branch `sailfish` | [libcommhistory](https://github.com/joonne/libcommhistory), [commhistory-daemon](https://github.com/joonne/commhistory-daemon), [nemo-qml-plugin-messages](https://github.com/joonne/nemo-qml-plugin-messages), [tdlib-purple](https://github.com/joonne/tdlib-purple), [presage](https://github.com/joonne/presage), [boring](https://github.com/joonne/boring), [rusqlite](https://github.com/joonne/rusqlite) |
| Patched Haze, branch `sailfish-maemo` | [telepathy-haze](https://github.com/joonne/telepathy-haze) |

`packaging/` builds the upstreams from pinned tarballs plus the patches in `packaging/*/rpm`.

## Build

Needs the Sailfish SDK (`sfdk`) with target `SailfishOS-5.2.0.22-aarch64` and tooling `SailfishOS-5.1.0.11`. RPMs go to `packaging/RPMS/`.

1. **Rust 1.95 in the SDK** (once, ~13 h (i7-6600U)): [docs/sdk-rust-toolchain.md](docs/sdk-rust-toolchain.md). It creates the target `SailfishOS-5.2.0.22-aarch64-rust`.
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
   R="-c target=SailfishOS-5.2.0.22-aarch64 -c no-vcs-apply -c output-dir=$PWD/packaging/RPMS -c search-output-dir"
   (cd login-helper && sfdk $R build)
   (cd signal-register && ./vendor.sh && sfdk $T build)
   (cd account-plugin && sfdk $T -c specfile=rpm/sailfish-account-telegram.spec build \
                      && sfdk $T -c specfile=rpm/sailfish-account-signal.spec build)
   (cd share-plugin && sfdk $T build)
   ```

5. **telepathy-signal**: see [its README](https://github.com/joonne/telepathy-signal#build).

## Install on the phone

Copy the RPMs over, then:

```sh
devel-su pkcon -y -p install-local ~/<rpm> ...
pkill mission-control-5                            # after a first install of Haze or telepathy-signal
systemctl --user restart jolla-messages.service    # after commhistory or messages updates
```

Add the account in Settings → Accounts → Telegram or Signal.

## Docs

[docs/status.md](docs/status.md): where Signal and Telegram stand and the next increments. [docs/](docs/): architecture decisions, the Messages integration contract, media, rich messages, the calls plan, the release plan, and the device checks still to do.
