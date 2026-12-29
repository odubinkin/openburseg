"""Run the same synthetic authority load on the reviewed host and working tree."""
import argparse
import os
import subprocess
import tempfile
from pathlib import Path

from run import CACHE, HERE, NETWORK, snapshot


def prepare(root, name, revision):
    source = snapshot(root / name, revision)
    host = source / "src/world/skirmish.rs"
    body = host.read_text()
    anchor = "        let simulation = MissionSimulation::new(world, random, 0, u64::MAX);"
    assert body.count(anchor) == 1
    host.write_text(body.replace(anchor, """
        #[cfg(test)]
        super::network_tests::fill_roster(&mut world, assets, &mut random);
""" + anchor))
    # Count actual adapter constructions in the disposable test build only.
    scene = source / "src/world/control/seat/display.rs"
    if not scene.exists():
        scene = source / "src/world/control/seat.rs"
    body = scene.read_text()
    anchor = "pub fn new(assets: &GameAssets, v: &PlayerWorldView, clock: u64) -> Result<Self> {"
    assert body.count(anchor) == 1
    scene.write_text(body.replace(anchor, anchor + """
        #[cfg(test)]
        crate::world::network_tests::REBUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
"""))
    with (source / "src/world/network_tests.rs").open("a") as stream:
        stream.write("\n" + (HERE / "load.rs").read_text().partition("\n")[2])
    env = dict(os.environ, CARGO_TARGET_DIR=str(CACHE / ("load-" + name)),
               CARGO_NET_OFFLINE="true")
    print(name, revision or "working tree", flush=True)
    command = ["cargo", "test", "--locked", "--release", "-p", "openburseg",
               "--lib", "full_roster_load"]
    subprocess.run([*command, "--no-run"], cwd=source, env=env, check=True)
    return source, env, command


def measure(build, speed, display=False):
    source, env, command = build
    print(source.parent.name, speed, flush=True)
    result = subprocess.run([*command, "--", "--nocapture"], cwd=source,
                            env=dict(env, LOAD_SPEED=speed, LOAD_DISPLAY=str(int(display))), text=True, stdout=subprocess.PIPE)
    print(result.stdout, flush=True)
    result.check_returncode()
    if display and "display updates=1980 " not in result.stdout:
        raise RuntimeError("Incomplete display workload")
    if "1 passed;" not in result.stdout or " ticks=660 " not in result.stdout:
        raise RuntimeError("Missing full roster measurement")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--network-reference", default=NETWORK)
    args = parser.parse_args()
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as path:
        root = Path(path)
        builds = [prepare(root, "reviewed", args.network_reference),
                  prepare(root, "candidate", None)]
        for speed in ("fast", "normal"):
            for _ in range(3):
                for build in builds:
                    measure(build, speed)
        for speed in ("fast", "normal"):
            for build in builds:
                measure(build, speed, display=True)
