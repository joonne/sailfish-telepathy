#!/bin/sh

# Download pinned upstream tarballs into packaging/<package>/rpm/ and verify
# their SHA-256 checksums. Existing files are re-verified, not re-downloaded.

set -eu

here=$(cd "$(dirname "$0")" && pwd)

grep -v '^#' "$here/sources.txt" | while read -r package sha256 url; do
    [ -n "$package" ] || continue
    target="$here/$package/rpm/${url##*/}"
    if [ ! -f "$target" ]; then
        printf 'fetching %s\n' "${url##*/}"
        curl -sSfL -o "$target.part" "$url"
        mv "$target.part" "$target"
    fi
    printf '%s  %s\n' "$sha256" "$target" | sha256sum -c -
done
