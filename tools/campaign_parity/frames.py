"""Compare legacy and current seat rendering over the existing ten-tick replica test."""
import os
import subprocess
import tempfile
from pathlib import Path

from run import CACHE, snapshot
from seats import REFERENCE

TEST = "world::network_tests::two_renderers_blind_refresh_and_revoked_contacts"
ANCHOR = "        assert_eq!(render(&direct), render(&remote));"
OBSERVE = """
        let path = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
        let pixels = render(&remote);
        assert!(!pixels.is_empty());
        std::fs::write(path.join(format!("{tick:02}-pixels")), pixels).unwrap();
        let cards = assets.live.product_grid(&assets, remote.world(), BuildingId(0));
        let facts = format!("{:?} {:?} {:?} {:?}", cards, remote.control.selection,
                            cues, remote.world().sound_cues);
        std::fs::write(path.join(format!("{tick:02}-panel-and-cues")), facts).unwrap();
"""


def capture_frames(root, revision):
    source = snapshot(root, revision)
    test = source / "src/world/network_tests.rs"
    text = test.read_text()
    if text.count(ANCHOR) != 1:
        raise ValueError("Seat comparison anchor changed")
    test.write_text(text.replace(ANCHOR, ANCHOR + OBSERVE))
    trace = root / "frames"
    trace.mkdir()
    env = dict(os.environ, TRACE=str(trace), CARGO_NET_OFFLINE="true",
               CARGO_TARGET_DIR=str(CACHE / ("seats-" + root.name)))
    subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--lib",
                    TEST, "--", "--exact"], cwd=source, env=env, check=True)
    names = {f"{tick:02}-{part}" for tick in range(1, 11)
             for part in ("pixels", "panel-and-cues")}
    if {p.name for p in trace.iterdir()} != names:
        raise ValueError("Incomplete frame trace")
    return trace


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as temp:
        root = Path(temp)
        print("reference", REFERENCE, "candidate working tree", flush=True)
        reference = capture_frames(root / "reference", REFERENCE)
        candidate = capture_frames(root / "candidate", None)
        for path in sorted(reference.iterdir()):
            before = path.read_bytes()
            after = (candidate / path.name).read_bytes()
            if before != after:
                pos = next((i for i, pair in enumerate(zip(before, after))
                            if pair[0] != pair[1]), min(len(before), len(after)))
                raise ValueError((path.name, pos, before[pos:pos+4], after[pos:pos+4]))
        print("10 seat frames and 10 panel, focus and cue observations identical")
