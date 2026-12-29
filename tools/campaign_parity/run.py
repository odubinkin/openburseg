"""Compare test-only observers in disposable copies, leaving both inputs untouched."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MAIN = "624b6e8c4bd61e074b9f931b92686a12610956e1"
NETWORK = "5035cd41542e0185f25a0caf2d7725319dff4e3e"
CACHE = ROOT / "target" / "campaign-parity"


def snapshot(path, revision):
    source = path / "source"
    source.mkdir(parents=True)
    if revision:
        archive = path / "source.tar"
        subprocess.run(["git", "archive", revision, "-o", archive], cwd=ROOT, check=True)
        subprocess.run(["tar", "-xf", archive], cwd=source, check=True)
    else:
        tracked = subprocess.check_output(
            ["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=ROOT)
        for name in os.fsdecode(tracked).split("\0"):
            if name and (ROOT / name).is_file():
                (source / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, source / name)
    return source


def capture(path, revision, reference, stock, host):
    source = snapshot(path, revision)
    for dest, observer in [("control/tests.rs", "yard.rs"), ("starport/tests.rs", "market.rs"), ("scheduler/scenario.rs", "observe.rs")]:
        with (source / "src/world" / dest).open("a") as stream:
            stream.write("\n" + (HERE / observer).read_text().partition("\n")[2])
    if stock:
        with (source / "src/world/scheduler/scenario.rs").open("a") as stream:
            stream.write("\n" + (HERE / "stock.rs").read_text().partition("\n")[2])
            if reference:
                stream.write("\n#[cfg(test)] use crate::world::network_tests::parity_match as intermission;\n")
                with (source / "src/world/network_tests.rs").open("a") as tests:
                    tests.write("\n" + (HERE / "intermission.rs").read_text().partition("\n")[2])
            else:
                stream.write("\n#[cfg(test)] fn intermission(_: &mut GameAssets) {}\n")
    frame = source / "src/world/scheduler/frame.rs"
    hook = "            match &mut frame.work {"
    body = frame.read_text()
    assert body.count(hook) == 1
    body = body.replace(hook, "            #[cfg(test)] paired_boundary(self, frame);\n" + hook)
    boundary = (HERE / "boundary.rs").read_text().partition("\n")[2]
    if reference:
        boundary = boundary.replace("    use crate::save::Save;",
                                    "    if simulation.world.skirmish.is_some() { return; }\n    use crate::save::Save;")
    frame.write_text(body + "\n" + boundary)
    trace = path / "trace"
    trace.mkdir()
    env = dict(os.environ, STOCK=str(ROOT / "assets"), TRACE=str(trace), REFERENCE=str(reference or trace),
               CARGO_TARGET_DIR=str(CACHE / path.name), CARGO_NET_OFFLINE="true")
    subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--lib",
                    "--", "--test-threads=1", "::paired_", "gameplay_tests::resumption::",
                    "placing_a_finished_refinery_dispatches", "scheduler::replay_tests::"], cwd=source, env=env, check=True)
    assert len(list(trace.glob("synthetic-*-state"))) == 240
    if stock:
        assert len(list(trace.glob("stock-*"))) == 27 * 8 * 3
    assert len(list(trace.glob("market-*"))) == 8
    assert len(list(trace.glob("save-*"))) == 36
    assert len(list(trace.glob("panel-*"))) == len(list(trace.glob("yard-*"))) == 2
    for case in ["paired_campaign", "paired_panel",
                 "a_blocked_reinforcement_retries_the_same_delivery_without_aging_its_reserve"]:
        assert (trace / ("pass-" + case)).stat().st_size > 0
    if host:
        from host_probe import capture_host
        capture_host(source, env, ROOT)
    return {p.name: p for p in trace.iterdir()}


def browser(root, stock, wire):
    binaries = []
    env = dict(os.environ, CARGO_NET_OFFLINE="true",
               PLAYWRIGHT_BROWSERS_PATH=str(ROOT / "target/web-smoke/browsers"))
    if wire:
        env["CHECK_ORDERS"] = "1"
    for name in ("main", "candidate"):
        source = root / name / "source"
        with (source / "src/world/scheduler/scenario.rs").open("a") as stream:
            stream.write("\n" + (HERE / "entry.rs").read_text().partition("\n")[2])
        shutil.copyfile(HERE / "browser.rs", source / "examples/campaign_probe.rs")
        if wire and name == "candidate":
            shutil.copyfile(HERE / "wire.rs", source / "examples/wire.rs")
            with (source / "examples/campaign_probe.rs").open("a") as probe:
                probe.write("\nmod wire;\n")
        with (source / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[[example]]\nname="campaign_probe"\ncrate-type=["cdylib"]\n')
        target = CACHE / name
        env["CARGO_TARGET_DIR"] = str(target)
        subprocess.run(["cargo", "build", "--locked", "--features", "test-support",
                        "--target", "wasm32-unknown-unknown", "--example", "campaign_probe"],
                       cwd=source, env=env, check=True)
        binaries.append(target / "wasm32-unknown-unknown/debug/examples/campaign_probe.wasm")
    if stock:
        pack = root / "assets.pack"
        subprocess.run(["python3", "-B", "tools/pack_local.py", "--output", pack],
                       cwd=ROOT, check=True)
        binaries.append(pack)
    subprocess.run(["node", HERE / "browser.cjs", *binaries], cwd=ROOT, env=env, check=True)


def compare_passes(name, reference, candidate):
    with reference.open("rb") as left, candidate.open("rb") as right:
        observation = 0
        while True:
            field = left.readline()
            other = right.readline()
            assert field == other, (name, observation, field, other)
            if not field:
                break
            count = int(field.split(maxsplit=1)[0])
            a, b = left.read(count), right.read(count)
            if len(a) != count or a != b:
                index = next((i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), min(len(a), len(b)))
                raise AssertionError((name, observation, field, index, a[index:index+8], b[index:index+8]))
            observation += 1
        assert observation > 0


def compare_host(name, reference, candidate):
    with reference.open("rb") as left, candidate.open("rb") as right:
        poll = 0
        while True:
            field = left.readline()
            assert field == right.readline(), (name, poll, field)
            if not field:
                break
            kind, size = field.split()
            poll += int(kind == b"input")
            count = int(size)
            a, b = left.read(count), right.read(count)
            if len(a) != count or a != b:
                offset = next((i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), min(len(a), len(b)))
                raise AssertionError((name, poll, kind, offset, a[offset:offset+12], b[offset:offset+12]))
        assert poll > 0, name


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--reviewed", action="store_true", help="reproduce the original S2 failure")
    parser.add_argument("--stock", action="store_true", help="also run all local mission entries")
    parser.add_argument("--browser", action="store_true", help="compare WASM in local Chromium")
    parser.add_argument("--before-fix", action="store_true",
                        help="require exactly the known S2 difference on the working tree")
    parser.add_argument("--host", action="store_true", help="compare native campaign transitions with local assets")
    parser.add_argument("--wire", action="store_true", help="test v2 packets inside the candidate WASM build")
    args = parser.parse_args()
    if args.wire and (not args.browser or args.reviewed):
        parser.error("--wire requires --browser on the working tree")
    baseline = args.reviewed or args.before_fix
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as directory:
        root = Path(directory)
        expected = capture(root / "main", MAIN, None, args.stock, args.host)
        actual = capture(root / "candidate", NETWORK if args.reviewed else None, root / "main/trace", args.stock, args.host)
        assert actual.keys() == expected.keys()
        differences = []
        for name in sorted(expected):
            if name.startswith("pass-"):
                compare_passes(name, expected[name], actual[name])
                continue
            if name.startswith("host-"):
                compare_host(name, expected[name], actual[name])
                continue
            left, right = expected[name].read_bytes(), actual[name].read_bytes()
            if left != right:
                index = next((i for i, (a, b) in enumerate(zip(left, right)) if a != b),
                             min(len(left), len(right)))
                print(name, index, left[index:index+32], right[index:index+32])
                differences.append(name)
        if baseline:
            assert expected["cue-1"].read_bytes() == b"[]"
            assert actual["cue-1"].read_bytes() == b"[Effect(47)]"
        assert differences == (["cue-1"] if baseline else []), differences[:5]
        print(f"{len(expected)} comparisons, {len(differences)} differences", flush=True)
        if args.browser:
            browser(root, args.stock, args.wire)


if __name__ == "__main__":
    main()
