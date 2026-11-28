"""Folds the changelog sections of a stable version's pre-releases into its own section.

release-plz writes a stable version's section from the commits since the last published version,
which for a graduation is the last pre-release, so the section misses everything the pre-releases
carried. This copies the entries of every `## [<version>-<pre>]` section into the `## [<version>]`
section, per heading (Added, Fixed, ...) and without duplicates. The pre-release sections stay as
the history of each pre-release.

Usage: fold_rc_changelog.py CHANGELOG.md 0.2.0
"""

import re
import sys

NO_CHANGES = "No changes since the previous release."


def split_sections(lines):
    """The lines before the first `## ` header, then (header, body lines) per section."""
    head, sections = [], []
    for line in lines:
        if line.startswith("## "):
            sections.append((line, []))
        elif sections:
            sections[-1][1].append(line)
        else:
            head.append(line)
    return head, sections


def parse_body(body):
    """(text before the first `### ` heading, {heading: [entry, ...]}), keeping the order seen.

    An entry is a `- ` line together with the indented lines that continue it.
    """
    intro, groups, heading = [], {}, None
    for line in body:
        if line.startswith("### "):
            heading = line
            groups.setdefault(heading, [])
        elif heading is None:
            intro.append(line)
        elif line.startswith("- "):
            groups[heading].append(line)
        elif line.strip() and groups[heading]:
            groups[heading][-1] += "\n" + line
    return intro, groups


def fold(text, version):
    lines = text.split("\n")
    head, sections = split_sections(lines)
    stable = re.compile(rf"^## \[{re.escape(version)}\]")
    pre = re.compile(rf"^## \[({re.escape(version)}-[^\]]+)\]")

    target = next((i for i, (header, _) in enumerate(sections) if stable.match(header)), None)
    if target is None:
        sys.exit(f"no `## [{version}]` section in the changelog")

    pres = [(pre.match(header).group(1), body) for header, body in sections if pre.match(header)]
    if not pres:
        return text

    intro, groups = parse_body(sections[target][1])
    intro = [line for line in intro if line.strip() != NO_CHANGES]
    for _, body in pres:
        for heading, entries in parse_body(body)[1].items():
            merged = groups.setdefault(heading, [])
            merged.extend(entry for entry in entries if entry not in merged)

    names = [name for name, _ in reversed(pres)]
    summary = f"Includes the changes of {', '.join(names)}."
    body = [""]
    kept = [line for line in intro if line.strip()]
    if kept:
        body += kept + [""]
    body += [summary, ""]
    for heading, entries in groups.items():
        body += [heading, ""] + entries + [""]

    sections[target] = (sections[target][0], body)
    out = head + [line for header, body in sections for line in [header] + body]
    return "\n".join(out).rstrip("\n") + "\n"


if __name__ == "__main__":
    path, version = sys.argv[1], sys.argv[2]
    with open(path) as f:
        text = f.read()
    with open(path, "w") as f:
        f.write(fold(text, version))
