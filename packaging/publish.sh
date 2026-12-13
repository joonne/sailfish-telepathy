#!/bin/sh

# Publishes a release that release.sh built: tags sailfish-telepathy and
# telepathy-signal at the commits manifest.json names, pushes the tags, and
# makes the GitHub release with gh, its notes from release/<version>/notes.md
# and its files those SHA256SUMS lists, with manifest.json and SHA256SUMS.
# Checks everything first and reports every problem, then shows the plan and
# asks before anything is made public. --dry-run shows the plan only.
#
# Usage: packaging/publish.sh [--dry-run] <version>

set -eu

dry_run=
if [ "${1:-}" = --dry-run ]; then
    dry_run=1
    shift
fi
[ "$#" -eq 1 ] || { printf 'usage: %s [--dry-run] <version>\n' "$0" >&2; exit 2; }
version=$1
tag=v$version
here=$(cd "$(dirname "$0")" && pwd)
root=${ROOT:-$(dirname "$here")}
signal_repo=${SIGNAL_REPO:-$root/../telepathy-signal}
out=$root/release/$version
problems=0

problem() {
    printf 'error: %s\n' "$1" >&2
    problems=$((problems + 1))
}

# commit_of <repository name>: its commit in manifest.json, or nothing
commit_of() {
    python3 -c 'import json, sys
commits = json.load(open(sys.argv[1])).get("commits", {})
print(commits.get(sys.argv[2], ""))' "$out/manifest.json" "$1" 2> /dev/null || :
}

st_commit=
ts_commit=
if [ ! -d "$out" ]; then
    problem "no release/$version (build it with release.sh)"
else
    [ -f "$out/notes.md" ] || problem "no notes.md in release/$version"
    if [ ! -f "$out/manifest.json" ] || [ ! -f "$out/SHA256SUMS" ]; then
        problem "no manifest.json or SHA256SUMS in release/$version"
    else
        (cd "$out" && sha256sum -c --quiet SHA256SUMS > /dev/null 2>&1) \
            || problem "SHA256SUMS does not verify"
        for rpm in "$out"/*.rpm; do
            [ -e "$rpm" ] || continue
            name=${rpm##*/}
            grep -q " \*\{0,1\}$name\$" "$out/SHA256SUMS" || problem "$name is not in SHA256SUMS"
        done
        built=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1])).get("version", ""))' \
            "$out/manifest.json" 2> /dev/null || :)
        [ "$built" = "$version" ] || problem "manifest.json is for ${built:-no version}"
        st_commit=$(commit_of sailfish-telepathy)
        ts_commit=$(commit_of telepathy-signal)
    fi
fi

# check_repo <repository> <commit>: the commit is pushed and the tag is free
check_repo() {
    name=$(basename "$(cd "$1" && pwd)")
    if [ -z "$2" ]; then
        problem "$name: no commit in manifest.json"
    elif [ -z "$(git -C "$1" for-each-ref --contains "$2" refs/remotes 2> /dev/null)" ]; then
        problem "$name: $2 is not pushed"
    fi
    if git -C "$1" rev-parse -q --verify "refs/tags/$tag" > /dev/null \
        || [ -n "$(git -C "$1" ls-remote --tags origin "refs/tags/$tag")" ]; then
        problem "$name: tag $tag exists"
    fi
}
check_repo "$root" "$st_commit"
check_repo "$signal_repo" "$ts_commit"

if (cd "$root" && gh release view "$tag" > /dev/null 2>&1); then
    problem "release $tag exists"
fi

[ "$problems" -eq 0 ] || exit 1

set --
while read -r _ file; do
    set -- "$@" "$out/${file#\*}"
done < "$out/SHA256SUMS"
set -- "$@" "$out/manifest.json" "$out/SHA256SUMS"

printf 'Publishing Sailfish Telepathy %s:\n' "$version"
printf '  sailfish-telepathy: tag %s at %s, pushed\n' "$tag" "$st_commit"
printf '  telepathy-signal:   tag %s at %s, pushed\n' "$tag" "$ts_commit"
printf '  GitHub release %s, notes from %s, with:\n' "$tag" "$out/notes.md"
for file in "$@"; do
    printf '    %s\n' "${file##*/}"
done
[ -z "$dry_run" ] || exit 0

printf 'Publish? This is public. [y/N] '
read -r answer || answer=
case $answer in
    y | yes) ;;
    *) printf 'Nothing published.\n'; exit 1 ;;
esac

git -C "$root" tag -a "$tag" "$st_commit" -m "Sailfish Telepathy $version"
git -C "$signal_repo" tag -a "$tag" "$ts_commit" -m "Sailfish Telepathy $version"
git -C "$root" push origin "refs/tags/$tag"
git -C "$signal_repo" push origin "refs/tags/$tag"
cd "$root"
gh release create "$tag" --verify-tag --title "Sailfish Telepathy $version" \
    --notes-file "$out/notes.md" "$@"
