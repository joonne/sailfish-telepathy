#!/bin/sh
# Checks a Patchmanager patch folder without Jolla's files (the real check,
# applying it to the stock QML, runs where the patch is exported):
# patch.json as Patchmanager wants it, only Messages' QML changed, and
# unified_diff.patch changing the files the series does.
# Usage: check.sh [patch folder]
exec python3 - "${1:-$(dirname "$0")}" << 'PY'
import glob, json, re, sys

folder = sys.argv[1]

def fail(message):
    sys.exit(f"check: {message}")

def files(path):
    with open(path) as f:
        return {m.group(1) for m in re.finditer(r"^diff --git a/(\S+) b/\S+$", f.read(), re.M)}

try:
    with open(f"{folder}/patch.json") as f:
        meta = json.load(f)
except ValueError as e:
    fail(f"patch.json: {e}")
for field in ("name", "display_name", "version", "author", "compatible"):
    if not meta.get(field):
        fail(f"patch.json: no {field}")
if not re.fullmatch(r"[A-Za-z0-9_-]+", meta["name"]):
    fail("patch.json: name must be a folder name")
if not re.fullmatch(r"\d+\.\d+\.\d+", meta["version"]):
    fail("patch.json: version must be X.Y.Z")
for release in meta["compatible"]:
    if not re.fullmatch(r"\d+\.\d+\.\d+\.\d+", release):
        fail(f"patch.json: OS release not in full: {release}")

unified = files(f"{folder}/unified_diff.patch")
if not unified:
    fail("unified_diff.patch changes nothing")
outside = sorted(p for p in unified if not p.startswith("usr/share/jolla-messages/"))
if outside:
    fail(f"changes files outside Messages: {', '.join(outside)}")
series = set().union(*(files(p) for p in glob.glob(f"{folder}/series/*.patch")))
if series != unified:
    fail(f"series and unified_diff.patch differ in: {', '.join(sorted(series ^ unified))}")
print(f"check: {meta['name']} {meta['version']}, {len(unified)} files")
PY
