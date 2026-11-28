// Command helm-rs-release is the Release workflow's helper (see .github/workflows/release.yaml).
//
//	version [Cargo.toml]               print package.version
//	next-pre <stable> <pre> [tag...]   print the next <stable>-<pre>.<n> not among the tags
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
		return fmt.Errorf("usage: helm-rs-release version|next-pre ...")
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
	case cmd == "next-pre" && len(rest) >= 2:
		version, err := nextPre(rest[0], rest[1], rest[2:])
		if err != nil {
			return err
		}
		fmt.Println(version)
		return nil
	default:
		return fmt.Errorf("unknown command or wrong arguments: %q", args)
	}
}
