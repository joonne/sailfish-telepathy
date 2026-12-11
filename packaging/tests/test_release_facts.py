import json
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import manifest  # noqa: E402
import release_facts  # noqa: E402

PINS = """messages libcommhistory-qt5 = 1.13.1-1.22.2.2
messages libcommhistory-qt5-declarative = 1.13.1-1.22.2.2
telegram libpurple = 2.14.14-2
"""


class WantedTest(unittest.TestCase):
    def test_the_pinned_packages_and_the_meta_packages_ship(self):
        self.assertEqual(
            release_facts.wanted(PINS, meta_evr="0.1.0-6"),
            [
                {"group": "messages", "name": "libcommhistory-qt5", "evr": "1.13.1-1.22.2.2"},
                {"group": "messages", "name": "libcommhistory-qt5-declarative", "evr": "1.13.1-1.22.2.2"},
                {"group": "telegram", "name": "libpurple", "evr": "2.14.14-2"},
                {"group": "meta", "name": "sailfish-telepathy-messages", "evr": "0.1.0-6"},
                {"group": "meta", "name": "sailfish-telepathy-telegram", "evr": "0.1.0-6"},
                {"group": "meta", "name": "sailfish-telepathy-signal", "evr": "0.1.0-6"},
            ],
        )


class PickTest(unittest.TestCase):
    WANTED = [
        {"group": "telegram", "name": "libpurple", "evr": "2.14.14-2"},
        {"group": "meta", "name": "sailfish-telepathy-telegram", "evr": "0.1.0-6"},
    ]

    def test_picks_each_wanted_rpm_and_nothing_else(self):
        files = [
            "libpurple-2.14.14-2.aarch64.rpm",
            "libpurple-devel-2.14.14-2.aarch64.rpm",
            "libpurple-2.14.14-1.aarch64.rpm",
            "sailfish-telepathy-telegram-0.1.0-6.noarch.rpm",
            "telegram-tdlib-login-0.1.0-1.i486.rpm",
        ]
        self.assertEqual(
            release_facts.pick(files, self.WANTED),
            {
                "libpurple": ("libpurple-2.14.14-2.aarch64.rpm", "aarch64"),
                "sailfish-telepathy-telegram": ("sailfish-telepathy-telegram-0.1.0-6.noarch.rpm", "noarch"),
            },
        )

    def test_a_missing_rpm_stops_the_release(self):
        with self.assertRaisesRegex(ValueError, "sailfish-telepathy-telegram-0.1.0-6"):
            release_facts.pick(["libpurple-2.14.14-2.aarch64.rpm"], self.WANTED)

    def test_an_rpm_for_another_architecture_is_not_shipped(self):
        with self.assertRaisesRegex(ValueError, "libpurple-2.14.14-2"):
            release_facts.pick(
                ["libpurple-2.14.14-2.i486.rpm", "sailfish-telepathy-telegram-0.1.0-6.noarch.rpm"], self.WANTED
            )


SPEC = """Name:       libcommhistory-qt5
Version:    1.13.1
License:    LGPLv2

%package tools
Summary:    Tools

%package declarative
License: BSD and LGPLv2

%package -n other-name
License: MIT
"""


class LicenceTest(unittest.TestCase):
    def test_a_package_has_its_spec_licence(self):
        self.assertEqual(release_facts.licence(SPEC, "libcommhistory-qt5"), "LGPLv2")

    def test_a_subpackage_without_its_own_licence_has_the_spec_licence(self):
        self.assertEqual(release_facts.licence(SPEC, "libcommhistory-qt5-tools"), "LGPLv2")

    def test_a_subpackage_licence_wins(self):
        self.assertEqual(release_facts.licence(SPEC, "libcommhistory-qt5-declarative"), "BSD and LGPLv2")
        self.assertEqual(release_facts.licence(SPEC, "other-name"), "MIT")

    def test_a_package_the_spec_does_not_build_stops_the_release(self):
        with self.assertRaisesRegex(ValueError, "libcommhistory-qt5-devel"):
            release_facts.licence(SPEC, "libcommhistory-qt5-devel")


SOURCES = """# package sha256 url
tdlib-purple 1111111111111111111111111111111111111111111111111111111111111111 https://github.com/x/tdlib-purple/archive/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.tar.gz
libpurple 2222222222222222222222222222222222222222222222222222222222222222 https://downloads.example.invalid/pidgin-2.14.14.tar.bz2
sailfish-components-accounts-qt5 3333333333333333333333333333333333333333333333333333333333333333 https://github.com/x/y/archive/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.tar.gz
sailfish-components-accounts-qt5 4444444444444444444444444444444444444444444444444444444444444444 https://example.invalid/extra.patch
"""


class SourcesTest(unittest.TestCase):
    def test_each_package_is_named_by_its_main_source(self):
        self.assertEqual(
            release_facts.sources(SOURCES),
            {
                "tdlib-purple": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "libpurple": "sha256:2222222222222222222222222222222222222222222222222222222222222222",
                "sailfish-components-accounts-qt5": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            },
        )


class SourceFilesTest(unittest.TestCase):
    def test_every_source_of_each_package_built(self):
        self.assertEqual(
            release_facts.source_files(SOURCES, ["libpurple", "sailfish-components-accounts-qt5"]),
            [
                ("libpurple", "pidgin-2.14.14.tar.bz2"),
                ("sailfish-components-accounts-qt5", f"{'b' * 40}.tar.gz"),
                ("sailfish-components-accounts-qt5", "extra.patch"),
            ],
        )

    def test_a_package_built_without_sources_stops_the_release(self):
        with self.assertRaisesRegex(ValueError, "tdlib"):
            release_facts.source_files(SOURCES, ["libpurple", "tdlib"])


class FactsTest(unittest.TestCase):
    def setUp(self):
        wanted = [
            {"group": "telegram", "name": "libpurple", "evr": "2.14.14-2"},
            {"group": "meta", "name": "sailfish-telepathy-telegram", "evr": "0.1.0-6"},
        ]
        self.facts = release_facts.facts(
            version="0.1.0",
            os_release="5.2.0.22",
            arch="aarch64",
            repos={"sailfish-telepathy": "c" * 40, "telepathy-signal": "d" * 40},
            sources={"libpurple": "sha256:" + "2" * 64, "tdlib": "e" * 40, "llvm": "sha256:" + "9" * 64},
            built=["libpurple", "tdlib"],
            wanted=wanted,
            picked={
                "libpurple": ("libpurple-2.14.14-2.aarch64.rpm", "aarch64"),
                "sailfish-telepathy-telegram": ("sailfish-telepathy-telegram-0.1.0-6.noarch.rpm", "noarch"),
            },
            sha256={
                "libpurple-2.14.14-2.aarch64.rpm": "a" * 64,
                "sailfish-telepathy-telegram-0.1.0-6.noarch.rpm": "b" * 64,
            },
            licences={"libpurple": "GPLv2+", "sailfish-telepathy-telegram": "GPL-2.0-or-later"},
        )

    def test_names_the_repos_and_the_upstream_sources_built(self):
        self.assertEqual(
            self.facts["commits"],
            {
                "sailfish-telepathy": "c" * 40,
                "telepathy-signal": "d" * 40,
                "libpurple (upstream)": "sha256:" + "2" * 64,
                "tdlib (upstream)": "e" * 40,
            },
        )

    def test_describes_each_shipped_rpm(self):
        self.assertEqual(
            self.facts["rpms"][1],
            {
                "name": "sailfish-telepathy-telegram",
                "evr": "0.1.0-6",
                "arch": "noarch",
                "sha256": "b" * 64,
                "licence": "GPL-2.0-or-later",
                "group": "meta",
            },
        )

    def test_the_manifest_accepts_them(self):
        self.assertEqual(manifest.parse_facts(json.dumps(self.facts)), self.facts)


if __name__ == "__main__":
    unittest.main()
