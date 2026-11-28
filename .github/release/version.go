package main

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"

	"github.com/BurntSushi/toml"
)

// A full semver version without the leading v; semver.IsValid also accepts shorthands like v1.2.
var fullVersion = regexp.MustCompile(`^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$`)

// A pre-release label: letters only, so the counter after it is unambiguous.
var preLabel = regexp.MustCompile(`^[a-z]+$`)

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

// nextPre returns the next pre-release of stable with the given label: <stable>-<pre>.<n>, n one
// higher than the highest among tags (v<stable>-<pre>.<n>), or 1. Other tags are ignored.
func nextPre(stable, pre string, tags []string) (string, error) {
	if !fullVersion.MatchString(stable) || strings.Contains(stable, "-") {
		return "", fmt.Errorf("%q is not a stable version like 0.1.0", stable)
	}
	if !preLabel.MatchString(pre) {
		return "", fmt.Errorf("%q is not a pre-release label like rc or beta", pre)
	}

	prefix := "v" + stable + "-" + pre + "."
	highest := 0
	for _, tag := range tags {
		n, err := strconv.Atoi(strings.TrimPrefix(tag, prefix))
		if strings.HasPrefix(tag, prefix) && err == nil && n > highest {
			highest = n
		}
	}

	return fmt.Sprintf("%s-%s.%d", stable, pre, highest+1), nil
}
