"""Which RPMs a release ships, and the facts for its manifest."""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys

META_PACKAGES = ("sailfish-telepathy-messages", "sailfish-telepathy-telegram", "sailfish-telepathy-signal")
ARCHES = ("aarch64", "noarch")


def wanted(pins, meta_evr):
    """The shipped packages: each "group package = evr" line meta/pins.sh
    --print writes, then the meta-packages at meta_evr."""
    pinned = [
        {"group": group, "name": name, "evr": evr}
        for group, name, _, evr in (line.split() for line in pins.splitlines() if line.strip())
    ]
    return pinned + [{"group": "meta", "name": name, "evr": meta_evr} for name in META_PACKAGES]


def pick(files, wanted_rpms):
    """Each wanted package's file among the RPM file names given, as
    {name: (file, arch)}; raises ValueError naming every one missing."""
    available = set(files)
    picked, missing = {}, []
    for rpm in wanted_rpms:
        stem = f"{rpm['name']}-{rpm['evr']}"
        found = [(f"{stem}.{arch}.rpm", arch) for arch in ARCHES if f"{stem}.{arch}.rpm" in available]
        if found:
            picked[rpm["name"]] = found[0]
        else:
            missing.append(stem)
    if missing:
        raise ValueError("not built: " + ", ".join(missing))
    return picked


def licence(spec, package):
    """A package's licence from its spec text: its own License: tag if its
    %package section has one, else the spec's main one."""
    main, current, licences = None, None, {}
    for line in spec.splitlines():
        words = line.split()
        if not words:
            continue
        if words[0] == "Name:" and main is None:
            main = current = words[1]
        elif words[0] == "%package":
            current = words[2] if words[1] == "-n" else f"{main}-{words[1]}"
            licences.setdefault(current, None)
        elif words[0] == "License:":
            licences[current] = line.split(":", 1)[1].strip()
    if package not in licences:
        raise ValueError(f"{package}: not built by this spec")
    return licences[package] or licences[main]


def sources(sources_txt):
    """Each package's main (first) source in packaging/sources.txt: the
    upstream commit its tarball URL names, else the tarball's sha256."""
    named = {}
    for line in sources_txt.splitlines():
        words = line.split()
        if len(words) != 3 or words[0].startswith("#") or words[0] in named:
            continue
        package, sha256, url = words
        commit = re.search(r"/([0-9a-f]{40})\.tar\.", url)
        named[package] = commit.group(1) if commit else f"sha256:{sha256}"
    return named


def source_files(sources_txt, built):
    """(package, file name) of every packaging/sources.txt entry of each
    package built, as fetch-sources.sh stores them in <package>/rpm/."""
    entries = [line.split() for line in sources_txt.splitlines()]
    entries = [words for words in entries if len(words) == 3 and not words[0].startswith("#")]
    without = [package for package in built if not any(words[0] == package for words in entries)]
    if without:
        raise ValueError("no sources in sources.txt: " + ", ".join(without))
    return [(package, url.rsplit("/", 1)[1]) for package in built for name, _, url in entries if name == package]


def facts(version, os_release, arch, repos, sources, built, wanted, picked, sha256, licences):
    """The facts manifest.py takes: the repositories' commits, the upstream
    source of each package built, and each shipped RPM."""
    commits = dict(repos)
    commits.update({f"{package} (upstream)": sources[package] for package in built})
    rpms = [
        {
            "name": rpm["name"],
            "evr": rpm["evr"],
            "arch": picked[rpm["name"]][1],
            "sha256": sha256[picked[rpm["name"]][0]],
            "licence": licences[rpm["name"]],
            "group": rpm["group"],
        }
        for rpm in wanted
    ]
    return {"version": version, "os_release": os_release, "arch": arch, "commits": commits, "rpms": rpms}


def _read(path):
    with open(path) as f:
        return f.read()


def _evr(spec):
    tags = dict(re.findall(r"^(Version|Release):\s*(\S+)", spec, re.MULTILINE))
    return f"{tags['Version']}-{tags['Release']}"


def main(root, signal_repo, version, os_release, arch, out_dir, built, rpm_dirs):
    """Copies the shipped RPMs from rpm_dirs into out_dir and writes
    out_dir/facts.json for manifest.py. Paths of specs in meta/pins.txt are
    relative to root."""

    def output(*command):
        return subprocess.run(command, check=True, capture_output=True, text=True).stdout

    def git_head(repo):
        return output("git", "-C", repo, "rev-parse", "HEAD").strip()

    meta_spec = _read(f"{root}/meta/rpm/sailfish-telepathy.spec")
    pins = output(f"{root}/meta/pins.sh", "--print")
    wanted_rpms = wanted(pins, _evr(meta_spec))

    spec_of = {name: f"{root}/meta/rpm/sailfish-telepathy.spec" for name in META_PACKAGES}
    for line in _read(f"{root}/meta/pins.txt").splitlines():
        if line.strip() and not line.startswith("#"):
            _, spec, *packages = line.split()
            spec_of.update({package: f"{root}/{spec}" for package in packages})

    found = {name: os.path.join(d, name) for d in rpm_dirs if os.path.isdir(d) for name in os.listdir(d)}
    picked = pick(found, wanted_rpms)
    sha256 = {}
    for file, _ in picked.values():
        shutil.copy2(found[file], out_dir)
        with open(found[file], "rb") as f:
            sha256[file] = hashlib.sha256(f.read()).hexdigest()

    result = facts(
        version=version,
        os_release=os_release,
        arch=arch,
        repos={"sailfish-telepathy": git_head(root), "telepathy-signal": git_head(signal_repo)},
        sources=sources(_read(f"{root}/packaging/sources.txt")),
        built=built,
        wanted=wanted_rpms,
        picked=picked,
        sha256=sha256,
        licences={rpm["name"]: licence(_read(spec_of[rpm["name"]]), rpm["name"]) for rpm in wanted_rpms},
    )
    with open(f"{out_dir}/facts.json", "w") as f:
        json.dump(result, f, indent=2)


USAGE = """usage:
  release_facts.py facts <root> <signal-repo> <version> <os-release> <arch> <out-dir> <built,packages> -- <rpm-dir>...
  release_facts.py sources <sources.txt> <built,packages>"""


if __name__ == "__main__":
    args = sys.argv[1:]
    try:
        if len(args) >= 10 and args[0] == "facts" and args[8] == "--":
            main(*args[1:7], built=args[7].split(","), rpm_dirs=args[9:])
        elif len(args) == 3 and args[0] == "sources":
            for package, file in source_files(_read(args[1]), args[2].split(",")):
                print(package, file)
        else:
            sys.exit(USAGE)
    except ValueError as error:
        sys.exit(f"error: {error}")
