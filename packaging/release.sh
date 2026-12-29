#!/bin/sh

# Builds a release from what is committed and pushed: after preflight.sh,
# fresh worktrees of sailfish-telepathy and telepathy-signal at HEAD are built
# in the documented order, and the shipped RPMs (the pinned packages and the
# meta-packages) are copied into release/<version>/ with manifest.json and
# SHA256SUMS. The build's output goes to release/<version>/build.log. Nothing
# is tagged or published: publish.sh does that.
#
# Usage: packaging/release.sh <version>

set -eu

[ "$#" -eq 1 ] || { printf 'usage: %s <version>\n' "$0" >&2; exit 2; }
version=$1
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
signal_repo=$(cd "${SIGNAL_REPO:-$root/../telepathy-signal}" && pwd)
os_release=5.2.0.23
arch=aarch64
plain=SailfishOS-$os_release-$arch
# The Rust toolchain target (docs/sdk-rust-toolchain.md) takes about 13 hours
# to build; the one on 5.2.0.22 builds for 5.2.0.23 too.
rust=SailfishOS-5.2.0.22-$arch-rust
# Built from tarballs and patches with build.sh; tdlib is linked into
# tdlib-purple, not shipped.
built="libpurple tdlib tdlib-purple telepathy-haze libcommhistory-qt5 commhistory-daemon"
built="$built nemo-qml-plugin-messages-internal-qt5 telepathy-accounts-signon sailfish-components-accounts-qt5"
built="$built contactsd"
built_list=$(printf '%s' "$built" | tr ' ' ',')

"$here/preflight.sh"

out=$root/release/$version
[ ! -e "$out" ] || { printf 'error: %s exists\n' "$out" >&2; exit 1; }
src=$out/src
st=$src/sailfish-telepathy
ts=$src/telepathy-signal
log=$out/build.log
mkdir -p "$src"

cleanup() {
    git -C "$root" worktree remove --force "$st" 2> /dev/null || :
    git -C "$signal_repo" worktree remove --force "$ts" 2> /dev/null || :
    rmdir "$src" 2> /dev/null || :
}
trap cleanup EXIT

git -C "$root" worktree add --quiet --detach "$st" HEAD
git -C "$signal_repo" worktree add --quiet --detach "$ts" HEAD

# The untracked inputs: the Telegram key (kept private, removed with the
# worktree) and the pinned tarballs, which fetch-sources.sh verifies.
(umask 077 && cp "$root/packaging/tdlib-purple/defines.local" "$st/packaging/tdlib-purple/")
(cd "$root/packaging" && find . -path './*/rpm/*' \( -name '*.tar.*' -o -name '*.rpm' \) \
    -exec cp --parents {} "$st/packaging/" \;)
"$st/packaging/fetch-sources.sh" > /dev/null

# step <description> <command...>: runs a build step into the log, showing
# the log's end if it fails.
step() {
    printf '== %s\n' "$1"
    shift
    printf '\n== %s\n' "$*" >> "$log"
    "$@" >> "$log" 2>&1 || {
        printf 'error: failed; the end of %s:\n' "$log" >&2
        tail -n 30 "$log" >&2
        exit 1
    }
}

for package in $built; do
    case $package in
        # Builds against nothing of ours and takes most of an hour.
        tdlib) step "$package" "$st/packaging/cached-build.sh" "$root/release/.cache" "$package" ;;
        *) step "$package" "$st/packaging/build.sh" "$package" ;;
    esac
done
cd "$st/login-helper"
step telegram-tdlib-login sfdk -c no-fix-version -c target="$plain" -c no-vcs-apply \
    -c output-dir="$st/packaging/RPMS" -c search-output-dir build
cd "$st/signal-register"
step "signal-register crates" ./vendor.sh
step signal-register sfdk -c no-fix-version -c target="$rust" -c no-snapshot build
cd "$st/account-plugin"
step sailfish-account-telegram sfdk -c no-fix-version -c target="$rust" -c no-snapshot -c specfile=rpm/sailfish-account-telegram.spec build
step sailfish-account-signal sfdk -c no-fix-version -c target="$rust" -c no-snapshot -c specfile=rpm/sailfish-account-signal.spec build
cd "$st/share-plugin"
step sailfish-share-signal sfdk -c no-fix-version -c target="$rust" -c no-snapshot build
cd "$st/messages-patch"
step sailfish-telepathy-messages-patch sfdk -c no-fix-version -c target="$rust" -c no-snapshot build
cd "$ts"
step "telepathy-signal crates" backend/vendor.sh
step telepathy-signal sfdk -c no-fix-version -c target="$rust" -c no-snapshot build
cd "$st/meta"
step "meta-package pins" ./pins.sh --check
step meta-packages sfdk -c no-fix-version -c target="$plain" -c specfile=rpm/sailfish-telepathy.spec build
cd "$root"

echo "== manifest"
python3 "$here/release_facts.py" facts "$st" "$ts" "$version" "$os_release" "$arch" "$out" \
    "$built_list" -- \
    "$st/packaging/RPMS" "$st/signal-register/RPMS" "$st/account-plugin/RPMS" \
    "$st/share-plugin/RPMS" "$st/messages-patch/RPMS" "$st/meta/RPMS" "$ts/RPMS"
python3 "$here/manifest.py" "$out/facts.json" "$out"
rm "$out/facts.json"

# The source archive holds what the two repositories' tag archives (which
# GitHub attaches to the release) do not: the upstream tarballs patched and
# the vendored Rust crates, which the GPL and AGPL binaries need offered.
echo "== sources"
archive=sailfish-telepathy-$version-sources
staging=$out/sources-staging
python3 "$here/release_facts.py" sources "$st/packaging/sources.txt" "$built_list" > "$out/sources.list"
while read -r package file; do
    mkdir -p "$staging/$archive/upstream/$package"
    cp "$st/packaging/$package/rpm/$file" "$staging/$archive/upstream/$package/"
done < "$out/sources.list"
rm "$out/sources.list"
for pair in "signal-register:$st/signal-register" "telepathy-signal:$ts/backend"; do
    component=${pair%%:*}
    crates=${pair#*:}
    mkdir -p "$staging/$archive/crates/$component"
    cp -r "$crates/vendor" "$crates/vendor-config.toml" "$crates/Cargo.lock" "$staging/$archive/crates/$component/"
done
cat > "$staging/$archive/README" << README
Sources of Sailfish Telepathy $version, besides the two repositories:

  sailfish-telepathy $(git -C "$root" rev-parse HEAD)
  telepathy-signal   $(git -C "$signal_repo" rev-parse HEAD)

whose tag archives hold our code, the RPM specs and the patches.

upstream/<package>/  the upstream tarballs (and extra sources) each patched
                     package is built from, as packaging/sources.txt pins them
crates/<component>/  the Rust crates linked into signal-register and
                     telepathy-signal, as their vendor.sh vendors them

To rebuild, see the README of sailfish-telepathy.
README
tar -cf "$out/$archive.tar" -C "$staging" "$archive"
rm -rf "$staging"
(cd "$out" && sha256sum "$archive.tar" >> SHA256SUMS && sha256sum -c --quiet SHA256SUMS)

printf '\nBuilt %s in %s. To publish, write its notes.md there, then:\n' "$version" "$out"
printf '  packaging/publish.sh %s\n' "$version"
