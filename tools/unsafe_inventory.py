"""Review explicit Rust boundary sites across all cfgs, including new source files."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

MANIFEST = Path(__file__).with_name("unsafe-sites.txt")
SITE = re.compile(r"\b(?:unsafe|no_mangle|link_section|export_name)\b")


def inventory():
    paths = subprocess.check_output(
        ["git", "ls-files", "-co", "--exclude-standard", "-z", "--", "*.rs"]
    ).decode().split("\0")
    for path in sorted(set(paths)):
        if not path or not Path(path).is_file():
            continue
        source = Path(path).read_text()
        # Conservative source scan, including macro bodies and conditional attributes.
        # A signature includes the next statement for multiline blocks.
        for match in SITE.finditer(source):
            line = source[source.rfind("\n", 0, match.start()) + 1:match.start()]
            if line.lstrip().startswith("//"):
                continue
            tail = source[match.start():].splitlines()
            signature = tail[0].strip()
            if signature in ("unsafe", "unsafe {", "no_mangle]"):
                signature += " " + next((s.strip() for s in tail[1:] if s.strip()), "")
            yield f"{path} | {signature}"


if __name__ == "__main__":
    actual = sorted(inventory())
    if sys.argv[1:] == ["--report"]:
        print(*actual, sep="\n")
    else:
        expected = MANIFEST.read_text().splitlines()
        for kind, rows in [("unreviewed", Counter(actual) - Counter(expected)),
                           ("stale", Counter(expected) - Counter(actual))]:
            for row in rows.elements():
                print(kind, row)
        if actual != expected:
            sys.exit("Review boundary changes against docs/specs/refactoring-08.md")
        print(len(actual), "reviewed source markers")
