#!/bin/sh

# Tests for publish.sh against fixture repositories with bare remotes, a
# fixture release folder and a stand-in gh that records its calls.

set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid

fail() {
    printf 'FAIL: %s\n' "$1"
    failures=$((failures + 1))
}

# expect <name> <expected status> <text expected in the output, or "">
expect() {
    if [ "$status" -ne "$2" ]; then
        fail "$1 (status $status)"
        printf '%s\n' "$output" | sed 's/^/  | /'
    elif [ -n "$3" ] && ! printf '%s' "$output" | grep -q -- "$3"; then
        fail "$1 (no \"$3\" in output)"
        printf '%s\n' "$output" | sed 's/^/  | /'
    else
        printf 'ok: %s\n' "$1"
    fi
}

# check <name> <command...>
check() {
    name=$1
    shift
    if "$@"; then printf 'ok: %s\n' "$name"; else fail "$name"; fi
}

git_quiet() {
    git -c init.defaultBranch=main "$@" > /dev/null 2>&1
}

# repo <name>: a committed repository, pushed to a bare remote
repo() {
    git_quiet init --bare "$work/remotes/$1.git"
    git_quiet clone "$work/remotes/$1.git" "$work/$1"
    printf 'x\n' > "$work/$1/README"
    git_quiet -C "$work/$1" add README
    git_quiet -C "$work/$1" commit -m init
    git_quiet -C "$work/$1" push -u origin HEAD
}

repo sailfish-telepathy
repo telepathy-signal
root=$work/sailfish-telepathy
signal=$work/telepathy-signal
st_commit=$(git -C "$root" rev-parse HEAD)
ts_commit=$(git -C "$signal" rev-parse HEAD)

out=$root/release/1.0.0
mkdir -p "$out"
printf 'a\n' > "$out/a-1-1.aarch64.rpm"
printf 'b\n' > "$out/b-1-1.noarch.rpm"
printf 's\n' > "$out/sailfish-telepathy-1.0.0-sources.tar"
printf 'notes\n' > "$out/notes.md"
printf 'log\n' > "$out/build.log"
(cd "$out" && sha256sum a-1-1.aarch64.rpm b-1-1.noarch.rpm sailfish-telepathy-1.0.0-sources.tar > SHA256SUMS)

# manifest <sailfish-telepathy commit> <telepathy-signal commit> [version]
manifest() {
    printf '{"version": "%s", "commits": {"tdlib (upstream)": "abc", "sailfish-telepathy": "%s", "telepathy-signal": "%s"}, "rpms": []}\n' \
        "${3:-1.0.0}" "$1" "$2" > "$out/manifest.json"
}
manifest "$st_commit" "$ts_commit"

mkdir -p "$work/bin"
cat > "$work/bin/gh" << STUB
#!/bin/sh
printf '%s\n' "\$*" >> "$work/gh-calls"
case "\$1 \$2" in
    "release view") [ -n "\${FAKE_RELEASE_EXISTS:-}" ] ;;
    "release create") exit 0 ;;
    *) exit 2 ;;
esac
STUB
chmod +x "$work/bin/gh"

# publish <answer> <args...>: runs publish.sh, answering its question
publish() {
    answer=$1
    shift
    status=0
    output=$(printf '%s\n' "$answer" | ROOT="$root" SIGNAL_REPO="$signal" PATH="$work/bin:$PATH" \
        FAKE_RELEASE_EXISTS="${FAKE_RELEASE_EXISTS:-}" "$here/publish.sh" "$@" 2>&1) || status=$?
    unset FAKE_RELEASE_EXISTS
}

created() { if [ -f "$work/gh-calls" ]; then grep -c '^release create' "$work/gh-calls" || :; else echo 0; fi; }
remote_tag() { git -C "$1" ls-remote origin 'refs/tags/v1.0.0^{}' | cut -c1-40; }

publish '' --dry-run 1.0.0
expect "a dry run in order shows the plan" 0 "v1.0.0 at $st_commit"
expect "with the telepathy-signal tag" 0 "v1.0.0 at $ts_commit"
expect "and the files to upload" 0 "b-1-1.noarch.rpm"
check "a dry run makes no tag" [ -z "$(git -C "$root" tag)" ]
check "nor a release" [ "$(created)" -eq 0 ]

publish n 1.0.0
expect "answering no stops" 1 ""
check "with no tag" [ -z "$(git -C "$root" tag)" ]
check "and no release" [ "$(created)" -eq 0 ]

publish '' --dry-run 2.0.0
expect "a missing release folder stops it" 1 "no release/2.0.0"

mv "$out/notes.md" "$work/notes.saved"
publish '' --dry-run 1.0.0
expect "missing notes stop it" 1 "no notes.md"
mv "$work/notes.saved" "$out/notes.md"

printf 'changed\n' > "$out/b-1-1.noarch.rpm"
publish '' --dry-run 1.0.0
expect "a file not matching SHA256SUMS stops it" 1 "SHA256SUMS does not verify"
printf 'b\n' > "$out/b-1-1.noarch.rpm"

printf 'c\n' > "$out/c-1-1.noarch.rpm"
publish '' --dry-run 1.0.0
expect "an RPM not in SHA256SUMS stops it" 1 "c-1-1.noarch.rpm is not in SHA256SUMS"
rm "$out/c-1-1.noarch.rpm"

manifest "$st_commit" "$ts_commit" 0.9.0
publish '' --dry-run 1.0.0
expect "a manifest of another version stops it" 1 "manifest.json is for 0.9.0"
manifest "$st_commit" "$ts_commit"

printf 'y\n' >> "$signal/README"
git_quiet -C "$signal" commit -am more
manifest "$st_commit" "$(git -C "$signal" rev-parse HEAD)"
publish '' --dry-run 1.0.0
expect "a commit not pushed stops it" 1 "telepathy-signal: $(git -C "$signal" rev-parse HEAD) is not pushed"
git -C "$signal" reset -q --hard "$ts_commit"
manifest "$st_commit" "$ts_commit"

git -C "$root" tag v1.0.0
publish '' --dry-run 1.0.0
expect "an existing tag stops it" 1 "sailfish-telepathy: tag v1.0.0 exists"
git -C "$root" tag -d v1.0.0 > /dev/null

FAKE_RELEASE_EXISTS=1 publish '' --dry-run 1.0.0
expect "an existing release stops it" 1 "release v1.0.0 exists"

# Every problem is reported, not only the first.
mv "$out/notes.md" "$work/notes.saved"
FAKE_RELEASE_EXISTS=1 publish '' --dry-run 1.0.0
expect "every problem is reported" 1 "no notes.md"
expect "every problem is reported (the release too)" 1 "release v1.0.0 exists"
mv "$work/notes.saved" "$out/notes.md"

publish y 1.0.0
expect "answering yes publishes" 0 ""
check "the sailfish-telepathy tag is pushed at its manifest commit" [ "$(remote_tag "$root")" = "$st_commit" ]
check "the telepathy-signal tag is pushed at its manifest commit" [ "$(remote_tag "$signal")" = "$ts_commit" ]
check "the tags are annotated" [ "$(git -C "$root" cat-file -t v1.0.0)" = tag ]
check "one release is made" [ "$(created)" -eq 1 ]
call=$(grep '^release create' "$work/gh-calls")
for part in "v1.0.0 " "--verify-tag" "--notes-file $out/notes.md" "$out/a-1-1.aarch64.rpm" "$out/b-1-1.noarch.rpm" \
    "$out/sailfish-telepathy-1.0.0-sources.tar" "$out/manifest.json" "$out/SHA256SUMS"; do
    case "$call" in *"$part"*) printf 'ok: the release has %s\n' "$part" ;; *) fail "the release has $part" ;; esac
done
case "$call" in *build.log*) fail "the build log is not uploaded" ;; *) printf 'ok: the build log is not uploaded\n' ;; esac

[ "$failures" -eq 0 ] || { printf '%d failed\n' "$failures"; exit 1; }
