"""Compare independent authority and seat records in disposable offline builds."""
import argparse
import os
import subprocess
import tempfile
from pathlib import Path

from run import CACHE, HERE, snapshot

REFERENCE = "d899a386ed3d17a2146aa85b35b98a3da4f7bf1a"
ACCESS = """
#[cfg(test)]
impl Authority<'_> {
    pub(crate) fn fixture_simulation(&self) -> &crate::world::scheduler::MissionSimulation {
        &self.host.simulation
    }
    pub(crate) fn fixture_actor(&self, seat:u8, h:Handle) -> Option<Actor> {
        self.seat(seat).unwrap().projection.resolve(h)
    }
}
"""


def capture(path, revision, repeat=False, two=False):
    print(path.name, revision or "working tree", flush=True)
    source = snapshot(path, revision)
    with (source / "src/network/authority.rs").open("a") as file:
        file.write(ACCESS)
    with (source / "src/world/network_tests.rs").open("a") as file:
        file.write("\n" + (HERE / "seats.rs").read_text().partition("\n")[2])
    for index in range(1 + repeat):
        trace = path / str(index)
        trace.mkdir()
        env = dict(os.environ, TRACE=str(trace), CARGO_NET_OFFLINE="true",
                   CARGO_TARGET_DIR=str(CACHE / ("seats-" + path.name)))
        env.pop("PAIR_ONLY", None)
        if two:
            env["PAIR_ONLY"] = "1"
        subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--lib",
                        "world::network_tests::paired_seats", "--", "--exact"],
                       cwd=source, env=env, check=True)
        if len(list(trace.iterdir())) != 151 * (11 if two else 16) + (12 if two else 18) + 1:
            raise ValueError("Incomplete seat trace or empty test filter")
        if index:
            compare(path / "0", trace)
    return trace


def compare(expected, actual):
    for file in sorted(expected.iterdir()):
        a = file.read_bytes()
        b = (actual / file.name).read_bytes()
        if not a or a != b:
            i = next((i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]),
                     min(len(a), len(b)))
            raise AssertionError(file.name, i, a[i:i+16], b[i:i+16])
    print("151 host states and all seat observations, receipts and wire bytes identical", flush=True)


def controls(expected, actual):
    for name in ("001-0-accepted", "001-1-markers"):
        path = actual / name
        original = path.read_bytes()
        try:
            path.write_bytes(b"\x00" if name.endswith("accepted") else original + b"hidden-unit-400")
            compare(expected, actual)
        except AssertionError as error:
            if error.args[0] != name:
                raise
            print("Detected", error)
        else:
            raise AssertionError("Undetected change", name)
        finally:
            path.write_bytes(original)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--network-reference", default=REFERENCE)
    parser.add_argument("--repeat", action="store_true")
    parser.add_argument("--two", action="store_true")
    args = parser.parse_args()
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as directory:
        root = Path(directory)
        expected = capture(root / "reference", args.network_reference, args.repeat, args.two)
        actual = capture(root / "candidate", None, two=args.two)
        compare(expected, actual)
        controls(expected, actual)
