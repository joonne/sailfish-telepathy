#!/bin/sh

# Pins the meta-packages to the exact version-release of every package they
# stand for, read from the component specs listed in pins.txt.
#
# Usage: meta/pins.sh --print | --write | --check

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=${ROOT:-$(dirname "$here")}
pins=${PINS:-$here/pins.txt}
spec=${SPEC:-$here/rpm/sailfish-telepathy.spec}

# version-release of a spec, from its Version: and Release: tags; fails when
# either is missing or would be expanded by rpm.
evr() {
    awk '$1 == "Version:" { v = $2 } $1 == "Release:" { r = $2 }
        END {
            if (v == "" || r == "" || index(v r, "%")) {
                printf "error: %s: no literal Version and Release\n", FILENAME > "/dev/stderr"
                exit 1
            }
            print v "-" r
        }' "$1"
}

# "group package = version-release" for every package in pins.txt.
print_pins() {
    grep -v '^#' "$pins" | while read -r group source packages; do
        [ -n "$group" ] || continue
        version=$(evr "$root/$source")
        for package in $packages; do
            printf '%s %s = %s\n' "$group" "$package" "$version"
        done
    done
}

# The meta spec with each group's lines between "# pins <group>" and
# "# end pins" replaced by its Requires, given "group package = evr" lines.
pinned_spec() {
    awk -v pinsfile="$1" '
        BEGIN {
            while ((getline line < pinsfile) > 0) {
                split(line, f, " ")
                requires[f[1]] = requires[f[1]] sprintf("Requires:   %s = %s\n", f[2], f[4])
            }
        }
        $1 == "#" && $2 == "pins" { print; printf "%s", requires[$3]; skipping = 1; next }
        $1 == "#" && $2 == "end" && $3 == "pins" { skipping = 0 }
        !skipping { print }
    ' "$spec"
}

case "${1:-}" in
    --print) print_pins ;;
    --write | --check)
        current=$(mktemp)
        trap 'rm -f "$current" "$current.spec"' EXIT
        print_pins > "$current"
        pinned_spec "$current" > "$current.spec"
        if [ "$1" = --write ]; then
            cp "$current.spec" "$spec"
        elif ! diff -u "$spec" "$current.spec"; then
            printf 'error: stale pins in %s; run %s --write\n' "$spec" "$0" >&2
            exit 1
        fi
        ;;
    *) printf 'usage: %s --print | --write | --check\n' "$0" >&2; exit 2 ;;
esac
