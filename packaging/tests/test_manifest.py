import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import manifest  # noqa: E402


def rpm(name, evr="1.0-1", arch="aarch64", sha256="ab" * 32, licence="MIT", group="telegram"):
    return {"name": name, "evr": evr, "arch": arch, "sha256": sha256, "licence": licence, "group": group}


class ManifestTest(unittest.TestCase):
    def test_lists_each_rpm_with_its_file_checksum_and_licence(self):
        text = manifest.manifest(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            commits={"sailfish-telepathy": "c0ffee"},
            rpms=[rpm("tdlib-purple", "0.8.1-20", sha256="01" * 32, licence="GPL-2.0-or-later")],
        )
        self.assertEqual(
            json.loads(text)["rpms"],
            [
                {
                    "name": "tdlib-purple",
                    "version": "0.8.1-20",
                    "file": "tdlib-purple-0.8.1-20.aarch64.rpm",
                    "sha256": "01" * 32,
                    "licence": "GPL-2.0-or-later",
                    "replaces_jolla_package": False,
                }
            ],
        )

    def test_names_the_set_and_the_commits_it_was_built_from(self):
        text = manifest.manifest(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            commits={"telepathy-signal": "beef", "sailfish-telepathy": "c0ffee"},
            rpms=[],
        )
        data = json.loads(text)
        self.assertEqual((data["version"], data["os_release"], data["arch"]), ("0.1.0", "5.2.0.22", "aarch64"))
        self.assertEqual(data["commits"], {"sailfish-telepathy": "c0ffee", "telepathy-signal": "beef"})

    def test_marks_the_rebuilt_jolla_packages(self):
        text = manifest.manifest(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            commits={},
            rpms=[rpm("libcommhistory-qt5", group="messages"), rpm("telepathy-haze", group="telegram")],
        )
        self.assertEqual([r["replaces_jolla_package"] for r in json.loads(text)["rpms"]], [True, False])

    def test_the_messages_patch_replaces_no_jolla_package(self):
        text = manifest.manifest(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            commits={},
            rpms=[rpm("sailfish-telepathy-messages-patch", group="patch")],
        )
        self.assertEqual(json.loads(text)["rpms"][0]["replaces_jolla_package"], False)

    def test_lists_rpms_by_name_whatever_order_they_came_in(self):
        text = manifest.manifest(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            commits={},
            rpms=[rpm("telepathy-haze"), rpm("libpurple"), rpm("sailfish-telepathy-telegram", arch="noarch")],
        )
        self.assertEqual(
            [r["name"] for r in json.loads(text)["rpms"]],
            ["libpurple", "sailfish-telepathy-telegram", "telepathy-haze"],
        )

    def test_checksums_name_each_file_as_sha256sum_does(self):
        self.assertEqual(
            manifest.sha256sums(
                [rpm("telepathy-haze", "0.8.1-14", sha256="02" * 32), rpm("libpurple", "2.14.14-2", sha256="03" * 32)]
            ),
            "{}  libpurple-2.14.14-2.aarch64.rpm\n{}  telepathy-haze-0.8.1-14.aarch64.rpm\n".format(
                "03" * 32, "02" * 32
            ),
        )


FACTS = {
    "version": "0.1.0",
    "os_release": "5.2.0.22",
    "arch": "aarch64",
    "commits": {"sailfish-telepathy": "c0ffee"},
    "rpms": [rpm("libpurple", "2.14.14-2")],
}


class FactsTest(unittest.TestCase):
    def test_well_formed_facts_parse(self):
        self.assertEqual(manifest.parse_facts(json.dumps(FACTS)), FACTS)

    def test_a_missing_field_stops_the_release(self):
        facts = dict(FACTS, rpms=[{k: v for k, v in rpm("libpurple").items() if k != "licence"}])
        with self.assertRaisesRegex(ValueError, "licence"):
            manifest.parse_facts(json.dumps(facts))

    def test_a_checksum_that_is_no_sha256_stops_the_release(self):
        with self.assertRaisesRegex(ValueError, "sha256"):
            manifest.parse_facts(json.dumps(dict(FACTS, rpms=[rpm("libpurple", sha256="abc")])))

    def test_the_messages_patch_parses(self):
        patch = rpm("sailfish-telepathy-messages-patch", group="patch")
        facts = manifest.parse_facts(json.dumps(dict(FACTS, rpms=[patch])))
        self.assertEqual(facts["rpms"][0]["group"], "patch")

    def test_add_ons_are_gone(self):
        with self.assertRaisesRegex(ValueError, "group"):
            manifest.parse_facts(json.dumps(dict(FACTS, rpms=[rpm("libpurple", group="addons")])))

    def test_an_unknown_group_stops_the_release(self):
        with self.assertRaisesRegex(ValueError, "group"):
            manifest.parse_facts(json.dumps(dict(FACTS, rpms=[rpm("libpurple", group="tools")])))


class MainTest(unittest.TestCase):
    def test_writes_the_manifest_and_the_checksums(self):
        with tempfile.TemporaryDirectory() as out:
            facts = os.path.join(out, "facts.json")
            with open(facts, "w") as f:
                json.dump(FACTS, f)
            manifest.main(facts, out)
            with open(os.path.join(out, "manifest.json")) as f:
                self.assertEqual(json.load(f)["rpms"][0]["file"], "libpurple-2.14.14-2.aarch64.rpm")
            with open(os.path.join(out, "SHA256SUMS")) as f:
                self.assertEqual(f.read(), "%s  libpurple-2.14.14-2.aarch64.rpm\n" % ("ab" * 32))


if __name__ == "__main__":
    unittest.main()
