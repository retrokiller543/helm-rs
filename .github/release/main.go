// Command helm-rs-release is the Release workflow's helper (see .github/workflows/release.yaml).
//
//	version [Cargo.toml]              print package.version
//	newer <current> <next>            exit 0 if next has higher semver precedence than current
//	fold-changelog <file> <version>   copy the version's pre-release sections into its own
package main

import (
	"fmt"
	"os"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, "helm-rs-release:", err)
		os.Exit(1)
	}
}

func run(args []string) error {
	if len(args) == 0 {
		return fmt.Errorf("usage: helm-rs-release version|newer|fold-changelog ...")
	}

	switch cmd, rest := args[0], args[1:]; {
	case cmd == "version" && len(rest) <= 1:
		path := "Cargo.toml"
		if len(rest) == 1 {
			path = rest[0]
		}
		version, err := packageVersion(path)
		if err != nil {
			return err
		}
		fmt.Println(version)
		return nil
	case cmd == "newer" && len(rest) == 2:
		newer, err := isNewer(rest[0], rest[1])
		if err != nil {
			return err
		}
		if !newer {
			return fmt.Errorf("%s is not newer than %s", rest[1], rest[0])
		}
		return nil
	case cmd == "fold-changelog" && len(rest) == 2:
		text, err := os.ReadFile(rest[0])
		if err != nil {
			return err
		}
		folded, err := foldChangelog(string(text), rest[1])
		if err != nil {
			return err
		}
		return os.WriteFile(rest[0], []byte(folded), 0o644)
	default:
		return fmt.Errorf("unknown command or wrong arguments: %q", args)
	}
}
