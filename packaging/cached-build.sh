#!/bin/sh

# Build one package with build.sh, or bring back the RPMs a build of the same
# inputs left in <cache>: the files of packaging/<package>/rpm/ (the spec, the
# pinned tarball and the patches) and the target. Only for packages that
# build against nothing of ours, as RPMs in packaging/RPMS are not inputs.
#
# Usage: packaging/cached-build.sh <cache> <package> [sfdk-target]

set -eu

[ "$#" -ge 2 ] || { printf 'usage: %s <cache> <package> [sfdk-target]\n' "$0" >&2; exit 2; }
cache=$1
package=$2
target=${3:-SailfishOS-5.2.0.22-aarch64}
here=$(cd "$(dirname "$0")" && pwd)

key=$( (cd "$here/$package/rpm" && find . -type f | LC_ALL=C sort | xargs sha256sum
    printf '%s\n' "$target") | sha256sum | cut -c1-16)
kept=$cache/$package-$key

mkdir -p "$here/RPMS"
if [ -d "$kept" ]; then
    cp "$kept"/*.rpm "$here/RPMS/"
    printf 'reused %s from %s\n' "$package" "$kept"
    exit 0
fi

mkdir -p "$cache"
stamp=$(mktemp "$cache/.stamp.XXXXXX")
trap 'rm -rf "$stamp" "$kept.new"' EXIT
"$here/build.sh" "$package" "$target"
mkdir "$kept.new"
find "$here/RPMS" -name '*.rpm' -newer "$stamp" -exec cp {} "$kept.new/" \;
[ -n "$(ls "$kept.new")" ] || { printf 'error: building %s made no RPMs\n' "$package" >&2; exit 1; }
mv "$kept.new" "$kept"
