"""The release manifest and checksums, from facts gathered by release.sh."""

import json
import re
import sys

# meta/pins.txt's groups, and the meta-packages themselves. Add-ons are
# pinned but no meta-package requires them.
GROUPS = ("messages", "telegram", "signal", "addons", "meta")
_RPM_FIELDS = ("name", "evr", "arch", "sha256", "licence", "group")


def _text(value, what):
    if not isinstance(value, str) or not value:
        raise ValueError(f"{what}: expected text, got {value!r}")
    return value


def _rpm(value, index):
    if not isinstance(value, dict):
        raise ValueError(f"rpms[{index}]: expected an object")
    rpm = {field: _text(value.get(field), f"rpms[{index}].{field}") for field in _RPM_FIELDS}
    if not re.fullmatch(r"[0-9a-f]{64}", rpm["sha256"]):
        raise ValueError(f"rpms[{index}].sha256: not a sha256: {rpm['sha256']!r}")
    if rpm["group"] not in GROUPS:
        raise ValueError(f"rpms[{index}].group: not one of {', '.join(GROUPS)}: {rpm['group']!r}")
    return rpm


def parse_facts(text):
    """The facts release.sh gathered, checked once here: version, os_release,
    arch, commits (repo: commit) and rpms (name, evr, arch, sha256, licence,
    group). Raises ValueError naming the first field that is wrong."""
    value = json.loads(text)
    if not isinstance(value, dict):
        raise ValueError("facts: expected an object")
    commits = value.get("commits")
    if not isinstance(commits, dict):
        raise ValueError("commits: expected an object")
    rpms = value.get("rpms")
    if not isinstance(rpms, list):
        raise ValueError("rpms: expected a list")
    return {
        "version": _text(value.get("version"), "version"),
        "os_release": _text(value.get("os_release"), "os_release"),
        "arch": _text(value.get("arch"), "arch"),
        "commits": {_text(k, "commits"): _text(v, f"commits.{k}") for k, v in commits.items()},
        "rpms": [_rpm(rpm, i) for i, rpm in enumerate(rpms)],
    }


def _file(rpm):
    return f"{rpm['name']}-{rpm['evr']}.{rpm['arch']}.rpm"


def _by_name(rpms):
    return sorted(rpms, key=lambda rpm: rpm["name"])


def _entry(rpm):
    return {
        "name": rpm["name"],
        "version": rpm["evr"],
        "file": _file(rpm),
        "sha256": rpm["sha256"],
        "licence": rpm["licence"],
        # The messages group is the set of Jolla's packages rebuilt.
        "replaces_jolla_package": rpm["group"] == "messages",
        "optional": rpm["group"] == "addons",
    }


def manifest(version, os_release, arch, commits, rpms):
    return json.dumps(
        {
            "version": version,
            "os_release": os_release,
            "arch": arch,
            "commits": dict(sorted(commits.items())),
            "rpms": [_entry(rpm) for rpm in _by_name(rpms)],
        },
        indent=2,
    )


def sha256sums(rpms):
    """SHA256SUMS, as sha256sum writes it, for checking with sha256sum -c."""
    return "".join(f"{rpm['sha256']}  {_file(rpm)}\n" for rpm in _by_name(rpms))


def main(facts_path, out_dir):
    """Writes manifest.json and SHA256SUMS into out_dir from a facts file."""
    with open(facts_path) as f:
        facts = parse_facts(f.read())
    with open(f"{out_dir}/manifest.json", "w") as f:
        f.write(manifest(**facts) + "\n")
    with open(f"{out_dir}/SHA256SUMS", "w") as f:
        f.write(sha256sums(facts["rpms"]))


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except (TypeError, ValueError) as error:
        sys.exit(f"error: {error}\nusage: manifest.py <facts.json> <out-dir>")
