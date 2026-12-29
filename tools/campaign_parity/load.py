"""Run the same synthetic authority load on the reviewed host and working tree."""
import os
import subprocess
import tempfile
from pathlib import Path

from run import CACHE, HERE, NETWORK, snapshot


def measure(root, name, revision):
    source = snapshot(root / name, revision)
    host = source / "src/world/skirmish.rs"
    body = host.read_text()
    anchor = "        let simulation = MissionSimulation::new(world, random, 0, u64::MAX);"
    assert body.count(anchor) == 1
    host.write_text(body.replace(anchor, """
        #[cfg(test)]
        super::network_tests::fill_roster(&mut world, assets, &mut random);
""" + anchor))
    with (source / "src/world/network_tests.rs").open("a") as stream:
        stream.write("\n" + (HERE / "load.rs").read_text().partition("\n")[2])
    env = dict(os.environ, CARGO_TARGET_DIR=str(CACHE / ("load-" + name)),
               CARGO_NET_OFFLINE="true")
    print(name, revision or "working tree", flush=True)
    subprocess.run(["cargo", "test", "--locked", "--release", "-p", "openburseg",
                    "--lib", "full_roster_load", "--", "--nocapture"],
                   cwd=source, env=env, check=True)


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as path:
        measure(Path(path), "reviewed", NETWORK)
        measure(Path(path), "candidate", None)
