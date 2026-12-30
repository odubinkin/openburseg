"""Compare authored campaign observations directly against the pre-08 tree."""
from filecmp import cmp
import tempfile
from pathlib import Path

from run import CACHE, capture

REFERENCE = "afbce0639e93f81b203aacb69901cd2a5a38d365"


def compare(expected, actual):
    if expected.keys() != actual.keys():
        raise AssertionError(expected.keys() ^ actual.keys())
    for name in sorted(expected):
        if not cmp(expected[name], actual[name], shallow=False):
            raise AssertionError(name)
    print(len(expected), "identical campaign records", flush=True)


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as directory:
        root = Path(directory)
        first = root / "main"
        expected = capture(first, REFERENCE, None, False, False, platform=True)
        candidate = root / "candidate"
        actual = capture(candidate, None, first / "trace", False, False, platform=True)
        compare(expected, actual)
        for record in ("replay", "observer-visits"):
            compare({record: first / record}, {record: candidate / record})
