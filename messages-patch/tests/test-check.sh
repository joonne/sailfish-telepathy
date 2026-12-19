#!/bin/sh
# check.sh accepts this patch and rejects broken copies of it.
set -u
here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failures=0

expect() {
    want=$1 name=$2 dir=$3
    if sh "$here/check.sh" "$dir" > /dev/null 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$want" ]; then echo "ok $name"; else echo "FAIL $name: $got"; failures=$((failures + 1)); fi
}

copy() {
    rm -rf "${tmp:?}/${1:?}"
    mkdir "$tmp/$1"
    cp -r "$here/patch.json" "$here/unified_diff.patch" "$here/series" "$tmp/$1/"
    echo "$tmp/$1"
}

expect pass "this patch" "$here"

d=$(copy version); sed -i 's/"version": "[^"]*"/"version": "1.0"/' "$d/patch.json"
expect fail "version not X.Y.Z" "$d"

d=$(copy compatible); sed -i 's/"5\.2\.0\.22"/"5.2"/' "$d/patch.json"
expect fail "OS release not in full" "$d"

d=$(copy name); sed -i 's/"name": "[^"]*"/"name": "has space"/' "$d/patch.json"
expect fail "name not a folder name" "$d"

d=$(copy json); echo '{' > "$d/patch.json"
expect fail "patch.json not JSON" "$d"

d=$(copy outside); sed -i '0,/usr\/share\/jolla-messages\//s//usr\/share\/lipstick\//' "$d/unified_diff.patch"
expect fail "a file outside Messages" "$d"

d=$(copy mismatch); rm "$d"/series/0006-*
expect fail "series not matching unified_diff.patch" "$d"

[ "$failures" -eq 0 ]
