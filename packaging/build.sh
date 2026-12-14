#!/bin/sh

# Build one package from packaging/<package>/ with the Sailfish SDK.
# The pinned tarball (sources.txt) is fetched, verified, and extracted fresh
# into packaging/<package>/upstream/ so %prep patches apply to clean sources.
# RPMs go to packaging/RPMS/, which later builds also use for BuildRequires.
#
# CHROOT=1 builds in a plain chroot of the target snapshot instead of sb2
# (see chroot-rpmbuild.sh).
#
# Usage: [CHROOT=1] packaging/build.sh <package> [sfdk-target]

set -eu

[ "$#" -ge 1 ] || { printf 'usage: %s <package> [sfdk-target]\n' "$0" >&2; exit 2; }
package=$1
target=${2:-SailfishOS-5.2.0.22-aarch64}
here=$(cd "$(dirname "$0")" && pwd)
dir="$here/$package"

[ -d "$dir/rpm" ] || { printf 'error: no such package: %s\n' "$package" >&2; exit 1; }

"$here/fetch-sources.sh"

# A package's first entry is its main source; any others are extra %{SOURCEn}.
url=$(awk -v p="$package" '$1 == p { print $3; exit }' "$here/sources.txt")
[ -n "$url" ] || { printf 'error: %s has no entry in sources.txt\n' "$package" >&2; exit 1; }

rm -rf "$dir/upstream"
mkdir "$dir/upstream"
# Binary RPM sources are unpacked by the spec itself.
case "$url" in
    *.rpm) ;;
    *) tar -xf "$dir/rpm/${url##*/}" -C "$dir/upstream" --strip-components=1 ;;
esac

# Local, untracked rpm macros: one "name value" per line.
set --
if [ -f "$dir/defines.local" ]; then
    while read -r name value; do
        if [ -n "$name" ]; then set -- "$@" --define "$name $value"; fi
    done < "$dir/defines.local"
fi

mkdir -p "$here/RPMS"
cd "$dir"
if [ "${CHROOT:-0}" = 1 ]; then
    exec sfdk engine exec "$here/chroot-rpmbuild.sh" "$package" "$target" "$@"
fi
# The spec names the upstream version: no-fix-version keeps sfdk from
# rewriting it from this repository's git state when the tree has changes.
sfdk -c target="$target" -c no-vcs-apply -c no-fix-version \
    -c output-dir="$here/RPMS" -c search-output-dir \
    build --prepare -- "$@"
