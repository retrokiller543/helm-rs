import unittest

from fold_rc_changelog import fold

HEAD = "# Changelog\n\n## [Unreleased]\n\n"

RC2 = """## [0.2.0-rc.2](https://example.com/v0.2.0-rc.2) - 2026-12-02

### Fixed

- *(schema)* second fix ([#21](https://example.com/21))
- *(cli)* shared fix

"""

RC1 = """## [0.2.0-rc.1](https://example.com/v0.2.0-rc.1) - 2026-12-01

### Added

- *(diff)* new feature ([#20](https://example.com/20))
  continued on a second line

### Fixed

- *(cli)* shared fix

"""

OLD = "## [0.1.0](https://example.com/v0.1.0) - 2026-11-28\n\n### Added\n\n- older entry\n"


class Fold(unittest.TestCase):
    def test_a_graduation_without_new_commits_collects_every_rc(self):
        stable = "## [0.2.0] - 2026-12-03\n\nNo changes since the previous release.\n\n"
        out = fold(HEAD + stable + RC2 + RC1 + OLD, "0.2.0")

        self.assertEqual(
            out,
            HEAD
            + "## [0.2.0] - 2026-12-03\n\n"
            "Includes the changes of 0.2.0-rc.1, 0.2.0-rc.2.\n\n"
            "### Fixed\n\n"
            "- *(schema)* second fix ([#21](https://example.com/21))\n"
            "- *(cli)* shared fix\n\n"
            "### Added\n\n"
            "- *(diff)* new feature ([#20](https://example.com/20))\n"
            "  continued on a second line\n\n"
            + RC2
            + RC1
            + OLD,
        )

    def test_new_commits_come_first_and_duplicates_are_dropped(self):
        stable = "## [0.2.0] - 2026-12-03\n\n### Fixed\n\n- last fix\n- *(cli)* shared fix\n\n"
        out = fold(HEAD + stable + RC2 + RC1 + OLD, "0.2.0")
        section = out.split("## [0.2.0-rc.2]")[0]

        self.assertIn("### Fixed\n\n- last fix\n- *(cli)* shared fix\n- *(schema)* second fix", section)
        self.assertEqual(section.count("shared fix"), 1)
        self.assertIn("- *(diff)* new feature", section)
        self.assertNotIn("older entry", section)

    def test_a_version_without_pre_releases_is_unchanged(self):
        text = HEAD + "## [0.2.0] - 2026-12-03\n\n### Added\n\n- entry\n\n" + OLD

        self.assertEqual(fold(text, "0.2.0"), text)

    def test_a_missing_section_is_an_error(self):
        with self.assertRaises(SystemExit):
            fold(HEAD + OLD, "0.2.0")


if __name__ == "__main__":
    unittest.main()
