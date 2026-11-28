package main

import (
	"os"
	"path/filepath"
	"testing"
)

func TestNextPre(t *testing.T) {
	for _, tc := range []struct {
		name, stable, pre string
		tags              []string
		want              string
	}{
		{"first", "0.2.0", "rc", nil, "0.2.0-rc.1"},
		{"after existing", "0.2.0", "rc", []string{"v0.2.0-rc.1", "v0.2.0-rc.2"}, "0.2.0-rc.3"},
		{"numeric order", "0.2.0", "rc", []string{"v0.2.0-rc.9", "v0.2.0-rc.10"}, "0.2.0-rc.11"},
		{"other labels and versions ignored", "0.2.0", "rc", []string{"v0.2.0-beta.4", "v0.1.0-rc.7", "v0.2.0"}, "0.2.0-rc.1"},
		{"other label", "0.2.0", "beta", []string{"v0.2.0-rc.3", "v0.2.0-beta.1"}, "0.2.0-beta.2"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			got, err := nextPre(tc.stable, tc.pre, tc.tags)
			if err != nil || got != tc.want {
				t.Fatalf("got %q, %v; want %q", got, err, tc.want)
			}
		})
	}
}

func TestNextPreRejectsBadInput(t *testing.T) {
	for _, tc := range []struct{ stable, pre string }{
		{"0.2.0-rc.1", "rc"}, {"0.2", "rc"}, {"v0.2.0", "rc"}, {"0.2.0", "rc1"}, {"0.2.0", ""}, {"0.2.0", "RC"},
	} {
		if _, err := nextPre(tc.stable, tc.pre, nil); err == nil {
			t.Errorf("%q %q: expected an error", tc.stable, tc.pre)
		}
	}
}

func TestRunRejectsUnknownCommands(t *testing.T) {
	if err := run([]string{"newer", "0.1.0", "0.2.0"}); err == nil {
		t.Fatal("expected an error for a removed command")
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
