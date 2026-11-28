package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const (
	head = "# Changelog\n\n## [Unreleased]\n\n"
	rc2  = "## [0.2.0-rc.2](https://example.com/v0.2.0-rc.2) - 2026-12-02\n\n" +
		"### Fixed\n\n" +
		"- *(schema)* second fix ([#21](https://example.com/21))\n" +
		"- *(cli)* shared fix\n\n"
	rc1 = "## [0.2.0-rc.1](https://example.com/v0.2.0-rc.1) - 2026-12-01\n\n" +
		"### Added\n\n" +
		"- *(diff)* new feature ([#20](https://example.com/20))\n" +
		"  continued on a second line\n\n" +
		"### Fixed\n\n" +
		"- *(cli)* shared fix\n\n"
	old = "## [0.1.0](https://example.com/v0.1.0) - 2026-11-28\n\n### Added\n\n- older entry\n"
)

func TestFoldChangelog(t *testing.T) {
	for _, tc := range []struct {
		name, in, want string
	}{
		{
			name: "a graduation without new commits collects every rc",
			in:   head + "## [0.2.0] - 2026-12-03\n\n" + noChanges + "\n\n" + rc2 + rc1 + old,
			want: head + "## [0.2.0] - 2026-12-03\n\n" +
				"Includes the changes of 0.2.0-rc.1, 0.2.0-rc.2.\n\n" +
				"### Fixed\n\n" +
				"- *(schema)* second fix ([#21](https://example.com/21))\n" +
				"- *(cli)* shared fix\n\n" +
				"### Added\n\n" +
				"- *(diff)* new feature ([#20](https://example.com/20))\n" +
				"  continued on a second line\n\n" +
				rc2 + rc1 + old,
		},
		{
			name: "new commits come first and duplicates are dropped",
			in:   head + "## [0.2.0] - 2026-12-03\n\n### Fixed\n\n- last fix\n- *(cli)* shared fix\n\n" + rc2 + rc1 + old,
			want: head + "## [0.2.0] - 2026-12-03\n\n" +
				"Includes the changes of 0.2.0-rc.1, 0.2.0-rc.2.\n\n" +
				"### Fixed\n\n" +
				"- last fix\n" +
				"- *(cli)* shared fix\n" +
				"- *(schema)* second fix ([#21](https://example.com/21))\n\n" +
				"### Added\n\n" +
				"- *(diff)* new feature ([#20](https://example.com/20))\n" +
				"  continued on a second line\n\n" +
				rc2 + rc1 + old,
		},
		{
			name: "intro text of the stable section is kept",
			in:   head + "## [0.2.0] - 2026-12-03\n\nHighlights.\n\n" + rc1 + old,
			want: head + "## [0.2.0] - 2026-12-03\n\n" +
				"Highlights.\n\n" +
				"Includes the changes of 0.2.0-rc.1.\n\n" +
				"### Added\n\n" +
				"- *(diff)* new feature ([#20](https://example.com/20))\n" +
				"  continued on a second line\n\n" +
				"### Fixed\n\n" +
				"- *(cli)* shared fix\n\n" +
				rc1 + old,
		},
		{
			name: "a version without pre-releases is unchanged",
			in:   head + "## [0.2.0] - 2026-12-03\n\n### Added\n\n- entry\n\n" + old,
			want: head + "## [0.2.0] - 2026-12-03\n\n### Added\n\n- entry\n\n" + old,
		},
	} {
		t.Run(tc.name, func(t *testing.T) {
			got, err := foldChangelog(tc.in, "0.2.0")
			if err != nil {
				t.Fatal(err)
			}
			if got != tc.want {
				t.Errorf("got:\n%s\nwant:\n%s", got, tc.want)
			}
		})
	}
}

func TestFoldChangelogWithoutTheSection(t *testing.T) {
	if _, err := foldChangelog(head+old, "0.2.0"); err == nil {
		t.Fatal("expected an error for a missing section")
	}
}

func TestIsNewer(t *testing.T) {
	for _, tc := range []struct {
		current, next string
		want          bool
	}{
		{"0.0.0", "0.1.0-rc.1", true},
		{"0.1.0-rc.1", "0.1.0-rc.2", true},
		{"0.1.0-rc.2", "0.1.0-rc.10", true},
		{"0.1.0-rc.1", "0.1.0", true},
		{"0.1.0", "0.1.0-rc.1", false},
		{"0.1.0", "0.1.0", false},
		{"0.1.0-rc.2", "0.1.0-rc.1", false},
		{"0.1.0", "0.1.1-alpha", true},
		{"0.1.0-alpha", "0.1.0-beta", true},
		{"0.1.0-rc.1", "0.1.0-alpha", false},
	} {
		got, err := isNewer(tc.current, tc.next)
		if err != nil {
			t.Fatalf("%s -> %s: %v", tc.current, tc.next, err)
		}
		if got != tc.want {
			t.Errorf("%s -> %s: got %v, want %v", tc.current, tc.next, got, tc.want)
		}
	}
}

func TestIsNewerRejectsPartialVersions(t *testing.T) {
	for _, v := range []string{"0.1", "v0.1.0", "01.0.0", "0.1.0-", ""} {
		if _, err := isNewer("0.0.0", v); err == nil {
			t.Errorf("%q: expected an error", v)
		}
	}
}

func TestPackageVersion(t *testing.T) {
	for _, tc := range []struct {
		name, manifest, want string
		fails                bool
	}{
		{"plain", "[package]\nname = \"x\"\nversion = \"0.1.0\"\n", "0.1.0", false},
		{"inline comment", "[package]\nversion = \"0.1.0-rc.1\" # rc\n", "0.1.0-rc.1", false},
		{"other spacing", "[package]\nversion=\"0.2.0\"\n", "0.2.0", false},
		{"no package", "[workspace]\n", "", true},
		{"not toml", "[package\n", "", true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "Cargo.toml")
			if err := os.WriteFile(path, []byte(tc.manifest), 0o644); err != nil {
				t.Fatal(err)
			}
			got, err := packageVersion(path)
			if tc.fails {
				if err == nil {
					t.Fatalf("expected an error, got %q", got)
				}
				return
			}
			if err != nil || got != tc.want {
				t.Fatalf("got %q, %v; want %q", got, err, tc.want)
			}
		})
	}
}

func TestRunFoldsTheFileInPlace(t *testing.T) {
	path := filepath.Join(t.TempDir(), "CHANGELOG.md")
	if err := os.WriteFile(path, []byte(head+"## [0.2.0] - 2026-12-03\n\n"+noChanges+"\n\n"+rc1+old), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := run([]string{"fold-changelog", path, "0.2.0"}); err != nil {
		t.Fatal(err)
	}
	out, _ := os.ReadFile(path)
	if !strings.Contains(string(out), "Includes the changes of 0.2.0-rc.1.") {
		t.Errorf("not folded:\n%s", out)
	}
}
