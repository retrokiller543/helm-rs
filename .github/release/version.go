package main

import (
	"fmt"
	"os"
	"regexp"

	"github.com/BurntSushi/toml"
	"golang.org/x/mod/semver"
)

// A full semver version without the leading v; semver.IsValid also accepts shorthands like v1.2.
var fullVersion = regexp.MustCompile(`^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$`)

// packageVersion reads package.version from a Cargo.toml.
func packageVersion(path string) (string, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}

	var manifest struct {
		Package struct {
			Version string `toml:"version"`
		} `toml:"package"`
	}
	if _, err := toml.Decode(string(text), &manifest); err != nil {
		return "", fmt.Errorf("%s: %w", path, err)
	}
	if manifest.Package.Version == "" {
		return "", fmt.Errorf("%s has no package.version", path)
	}

	return manifest.Package.Version, nil
}

// isNewer reports whether next has higher semver precedence than current: 0.1.0-rc.1 < 0.1.0-rc.2 <
// 0.1.0 < 0.1.1.
func isNewer(current, next string) (bool, error) {
	for _, v := range []string{current, next} {
		if !fullVersion.MatchString(v) {
			return false, fmt.Errorf("%q is not a version like 0.1.0 or 0.1.0-rc.1", v)
		}
	}

	return semver.Compare("v"+next, "v"+current) > 0, nil
}
